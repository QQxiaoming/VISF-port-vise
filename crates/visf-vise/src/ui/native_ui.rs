//! Three-choice dialogs built purely on VISE's standard Game UI interaction group (`group_show` +
//! `group_close`) plus a TIP notice for the question line. The choices render as the game's own
//! native A/X/Y/B prompt rows (non-full-screen, keycaps/icons drawn by the game itself), while
//! answers are captured by VISF's per-frame keyboard/gamepad latch — independent of the prompt
//! manager's `_UI_PROMPT_IS_JUST_PRESSED` chain — so it works on native-M&K runners with external
//! input hooks (LARP/VODKA) and keeps gamepad/keyboard choices in one-to-one correspondence.
//! No private hook, full-screen art, or text override, so it cannot collide with other VISE plugins.
//! While a choice is queued or open, VISF hides its own prompts on the same `INPUT_CONTEXT_A/X/Y/B`
//! actions and the frame-level control lock freezes all gameplay inputs (jump, enter vehicle, ...)
//! except the four context actions and the pause keys, so the three keys belong to the dialog alone.
//! The frozen state is visible through the game's own `HUD_PauseMenu` AnimPostFX (world blur +
//! darken), driven from the VISE script tick; being a world post-effect, it never covers or blurs
//! the native A/X/Y/B prompt rows.
//!
//! The old Channel 7 `modal_dialogue_template` (`FeedsRoot.ModalDialogFeed`) path — with its
//! `UIEventBus::Dispatch` detour and native label hashes — has been removed for compatibility.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

const CHOICE_NONE: u8 = 0;
const CHOICE_BIKINI: u8 = 1;
const CHOICE_NUDE: u8 = 2;
const CHOICE_DECLINE: u8 = 3;
const CHOICE_WAITING: u8 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KitchenChoice {
    Bikini,
    Nude,
    Decline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlirtApproach {
    Smooth,
    Bold,
    WalkAway,
}

const MODAL_KIND_CRIB: u8 = 0;
const MODAL_KIND_MISSION: u8 = 1;
const MODAL_KIND_STREET: u8 = 2;
const MODAL_KIND_FLIRT: u8 = 3;
const MODAL_KIND_CLUB_CLOCKIN: u8 = 4;
const MODAL_KIND_CLUB_OFFER: u8 = 5;
const MODAL_KIND_CLUB_UPSELL: u8 = 6;
const MODAL_KIND_LUCIA_LISTING: u8 = 7;
const MODAL_KIND_INCALL_COUCH: u8 = 8;
const MODAL_KIND_INCALL_STANDING: u8 = 9;
const MODAL_KIND_GUESTS: u8 = 12;
const MODAL_KIND_FAPPAGES_ACTION: u8 = 10;
const MODAL_KIND_PESTER_ACTION: u8 = 11;
const MODAL_KIND_CLUB_STAGE_MODE: u8 = 13;
const MODAL_KIND_CLUB_SHIFT_SWAP: u8 = 14;
const MODAL_KIND_NPC_ASKED: u8 = 15;
/// Companion crib dialog whose first button is "Keep Outfits" / "Her Outfit" rather than
/// Mandy's stage bikini. Uses its own kind so `take_choice()` never confuses the two.
const MODAL_KIND_COMPANION_KEEP: u8 = 16;
/// In-scene outfit/speed dialog opened by a short RB tap. It is a **second-level menu**:
/// its `group_show` slots 1..4 bind `INPUT_CONTEXT_A/X/Y/B` independently of the first-level
/// scene prompt bar (which owns A/X/B). Slot 3 (`Y` / keyboard F/E) is a harmless `Back` so
/// the vanilla `enter_vehicle = F, E` key cannot trigger an outfit change; `Cycle Outfit`
/// occupies slot 4 (`B` / keyboard Ctrl/Backspace). Blurred freeze, no key descriptions.
const MODAL_KIND_SCENE_OPTIONS: u8 = 17;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneOption {
    SpeedDown,
    SpeedUp,
    CycleOutfit,
}

#[derive(Clone, Copy)]
pub(crate) enum PhoneAction {
    Fappages,
    Pester,
}

pub(crate) enum PhoneActionOpen {
    Queued,
    Busy,
    Failed,
}

impl PhoneAction {
    fn kind(self) -> u8 {
        match self {
            Self::Fappages => MODAL_KIND_FAPPAGES_ACTION,
            Self::Pester => MODAL_KIND_PESTER_ACTION,
        }
    }
}

static MODAL_PENDING_OPEN: AtomicBool = AtomicBool::new(false);
static MODAL_FROM_MISSION: AtomicBool = AtomicBool::new(false);
// `group_show` binds slots 1..4 to `INPUT_CONTEXT_A/X/Y/B`, so the button array handed to
// `request_choice` is the display order of the native prompt rows. Every dialog uses the same
// slot semantics: [cancel, option, accept] — the cancel answer is always on pad A (SPACE),
// the secondary affirmative on pad X (keyboard B) and the main affirmative on pad Y (F).
static MODAL_KIND: AtomicU8 = AtomicU8::new(MODAL_KIND_CRIB);
static PENDING_CHOICE: AtomicU8 = AtomicU8::new(CHOICE_NONE);

pub(crate) fn set_localized_label(hash: u32, text: &str) {
    let text = crate::vise::i18n::translate_owned(text);
    let text = std::ffi::CString::new(text).expect("native prompt text must not contain NUL bytes");
    crate::vise::pause_entries::set_label(hash, Some(Box::leak(text.into_boxed_c_str())));
}

/// Returns true if our VISE choice prompt is currently open or queued to open.
/// Dialogs with exactly two buttons (`[back/option, accept]` on pad A and B).
fn two_button_kind(kind: u8) -> bool {
    matches!(
        kind,
        MODAL_KIND_FAPPAGES_ACTION | MODAL_KIND_PESTER_ACTION | MODAL_KIND_CLUB_STAGE_MODE
    )
}

pub fn is_modal_open() -> bool {
    // `pump_script_thread_locked` clears `MODAL_PENDING_OPEN` and closes the VISE group as soon as
    // the player picks a slot, while the owner may consume `PENDING_CHOICE` on a later frame. Any
    // unconsumed answer must keep the modal "open" for every other caller — otherwise a caller that
    // re-opens its modal when `!is_modal_open()` overwrites the choice and loops forever (both
    // "Dance Together" and "Swap Shift" got stuck this way).
    MODAL_PENDING_OPEN.load(Ordering::Acquire)
        || PENDING_CHOICE.load(Ordering::Acquire) != CHOICE_NONE
        || crate::ui::vise_bridge::choice_busy()
}

/// True when a modal is open but NOT this module's own stranger-invitation dialog.
/// `npc_sex` uses this in its busy check so its own choice does not cancel the encounter.
pub fn is_modal_open_except_npc_asked() -> bool {
    is_modal_open() && MODAL_KIND.load(Ordering::Acquire) != MODAL_KIND_NPC_ASKED
}

fn translated(text: &str) -> String {
    crate::vise::i18n::translate_owned(text)
}

/// Slot -> answer for every three-choice dialog. The displayed button array is
/// `[cancel, option, accept]`, so the cancel answer is always on the first native prompt row
/// (pad A / keyboard SPACE).
fn choice_code(slot: u8) -> u8 {
    match slot {
        1 => CHOICE_DECLINE,
        2 => CHOICE_NUDE,
        3 => CHOICE_BIKINI,
        _ => CHOICE_NONE,
    }
}

/// Two-button dialogs (`Back`/`With Colleagues` on SPACE/pad A, the affirmative on pad B):
/// slot 2 means "accept" (`KitchenChoice::Bikini`) for their consumers.
fn two_button_choice_code(slot: u8) -> u8 {
    match slot {
        1 => CHOICE_DECLINE,
        2 => CHOICE_BIKINI,
        _ => CHOICE_NONE,
    }
}

/// Scene Options is a four-button second-level menu: A = Speed Down, X = Speed Up,
/// Y = Back (no action, closes the menu), B = Cycle Outfit. The vanilla-conflicting
/// `Y` / F/E key therefore never changes outfits; outfit cycling lives on the free `B` slot.
fn scene_option_choice_code(slot: u8) -> u8 {
    match slot {
        1 => CHOICE_DECLINE,
        2 => CHOICE_NUDE,
        3 => CHOICE_NONE,
        4 => CHOICE_BIKINI,
        _ => CHOICE_NONE,
    }
}

/// `buttons` are in semantic order `[accept, option, cancel]`; convert to the display order.
fn queue_vise_page(kind: u8, heading: &str, body: &str, buttons: [&str; 3]) {
    let _ = queue_vise_page_buttons(kind, heading, body, &[buttons[2], buttons[1], buttons[0]]);
}

/// Sentinel stored in `PENDING_CHOICE` while a dialog is awaiting the player's input.
/// Every two-button dialog goes through `publish_page_choice`'s CAS from `CHOICE_WAITING`;
/// initializing it to `CHOICE_NONE` silently drops the player's choice and makes callers
/// that keep `stage_mode_prompt_pending` re-open the modal forever.
fn initial_pending_choice(kind: u8) -> u8 {
    if two_button_kind(kind) {
        CHOICE_WAITING
    } else {
        CHOICE_NONE
    }
}

fn queue_vise_page_buttons(kind: u8, heading: &str, body: &str, buttons: &[&str]) -> bool {
    PENDING_CHOICE.store(initial_pending_choice(kind), Ordering::Release);
    MODAL_FROM_MISSION.store(false, Ordering::Release);
    MODAL_KIND.store(kind, Ordering::Release);
    MODAL_PENDING_OPEN.store(true, Ordering::Release);
    let heading = translated(heading);
    let body = translated(body);
    let translated_buttons: Vec<String> = buttons.iter().map(|text| translated(text)).collect();
    let button_refs: Vec<&str> = translated_buttons.iter().map(String::as_str).collect();
    let result = crate::ui::vise_bridge::request_choice(&heading, &body, &button_refs);
    if let Err(reason) = result {
        PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
        MODAL_PENDING_OPEN.store(false, Ordering::Release);
        tracing::error!("intimacy[VISE]: failed to queue choice prompt: {reason}");
        return false;
    }
    true
}

pub(crate) fn open_phone_action(
    action: PhoneAction,
    heading: &str,
    body: &str,
    accept: &str,
) -> PhoneActionOpen {
    if is_modal_open() {
        return PhoneActionOpen::Busy;
    }
    if queue_vise_page_buttons(action.kind(), heading, body, &["Back", accept]) {
        PhoneActionOpen::Queued
    } else {
        PhoneActionOpen::Failed
    }
}

pub(crate) fn phone_action_active(action: PhoneAction) -> bool {
    MODAL_KIND.load(Ordering::Acquire) == action.kind()
        && (MODAL_PENDING_OPEN.load(Ordering::Acquire)
            || PENDING_CHOICE.load(Ordering::Acquire) != CHOICE_NONE
            || crate::ui::vise_bridge::choice_busy())
}

pub(crate) fn cancel_phone_action(action: PhoneAction) {
    if MODAL_KIND.load(Ordering::Acquire) != action.kind() {
        return;
    }
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    MODAL_PENDING_OPEN.store(false, Ordering::Release);
    if crate::ui::vise_bridge::choice_busy() {
        crate::ui::vise_bridge::request_close_choice();
    }
}

fn queue_vise_group(kind: u8, heading: &str, choices: [&str; 3]) {
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    MODAL_FROM_MISSION.store(false, Ordering::Release);
    MODAL_KIND.store(kind, Ordering::Release);
    MODAL_PENDING_OPEN.store(true, Ordering::Release);
    let heading = translated(heading);
    let translated_choices = choices.map(|text| translated(text));
    let result = crate::ui::vise_bridge::request_choice(
        "FLIRT",
        &heading,
        &[
            &translated_choices[2],
            &translated_choices[1],
            &translated_choices[0],
        ],
    );
    if let Err(reason) = result {
        MODAL_PENDING_OPEN.store(false, Ordering::Release);
        tracing::error!("intimacy[VISE]: failed to queue choice prompt: {reason}");
    }
}

fn publish_page_choice(choice: u8) {
    let kind = MODAL_KIND.load(Ordering::Acquire);
    if two_button_kind(kind) {
        let _ = PENDING_CHOICE.compare_exchange(
            CHOICE_WAITING,
            choice,
            Ordering::AcqRel,
            Ordering::Acquire,
        );
    } else {
        PENDING_CHOICE.store(choice, Ordering::Release);
    }
}

pub(crate) fn pump_script_thread_locked() {
    let kind = MODAL_KIND.load(Ordering::Acquire);
    let two_button = two_button_kind(kind);
    let choice = crate::ui::vise_bridge::pump_choice().map(|slot| {
        if kind == MODAL_KIND_SCENE_OPTIONS {
            scene_option_choice_code(slot)
        } else if two_button {
            two_button_choice_code(slot)
        } else {
            choice_code(slot)
        }
    });
    if let Some(choice) = choice {
        publish_page_choice(choice);
        MODAL_PENDING_OPEN.store(false, Ordering::Release);
    } else if MODAL_PENDING_OPEN.load(Ordering::Acquire) && !crate::ui::vise_bridge::choice_busy() {
        let _ = PENDING_CHOICE.compare_exchange(
            CHOICE_WAITING,
            CHOICE_NONE,
            Ordering::AcqRel,
            Ordering::Acquire,
        );
        MODAL_PENDING_OPEN.store(false, Ordering::Release);
        tracing::error!("intimacy[VISE]: choice prompt failed before opening");
    }
}

pub(crate) fn has_page_work() -> bool {
    crate::ui::vise_bridge::has_choice_work()
}

pub fn has_unconsumed_choice() -> bool {
    PENDING_CHOICE.load(Ordering::Acquire) != CHOICE_NONE
}

pub fn open_guest_choice(first: &'static str, second: &'static str) -> bool {
    if is_modal_open() {
        return false;
    }
    let body =
        crate::vise::i18n::translate("Spend time with {first} alone or invite {second} to join?")
            .replace("{first}", &translated(first))
            .replace("{second}", &translated(second));
    queue_vise_page_buttons(
        MODAL_KIND_GUESTS,
        "INVITED GUESTS",
        &body,
        &["Cancel", "Trio", "Pair"],
    )
}

pub fn take_guest_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_GUESTS)
}

/// Queues opening a VISE choice prompt on the next script-thread pump.
pub fn open_kitchen_choice_modal(from_mission: bool) {
    if is_modal_open() {
        return;
    }
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    MODAL_FROM_MISSION.store(false, Ordering::Release);
    let kind = if from_mission {
        MODAL_KIND_MISSION
    } else {
        MODAL_KIND_CRIB
    };
    let body = if from_mission {
        "Mandy opens the cigar box in the kitchen and leans in close. How do you want to spend time with her?"
    } else {
        "Mandy leans in close at your place. How do you want to spend time with her?"
    };
    queue_vise_page(
        kind,
        "MANDY",
        body,
        [
            "Have Sex (Her Bikini)",
            "Have Sex (Completely Nude)",
            "Not Now",
        ],
    );
    // `queue_vise_page_buttons` clears this; restore the mission flag so `take_choice()` reports it.
    MODAL_FROM_MISSION.store(from_mission, Ordering::Release);
    tracing::info!("intimacy[VISE]: queued Mandy choice prompt (from_mission={from_mission})");
}

/// Queues opening a VISE choice prompt for any companion safehouse hangout (`from_mission = false`).
pub fn open_companion_crib_choice_modal(display_name: &str, is_mandy: bool, is_male_partner: bool) {
    open_companion_choice(display_name, is_mandy, is_male_partner, None);
}

static PAIR_SELECTION: std::sync::Mutex<Option<crate::interaction::companion::GuestSelection>> =
    std::sync::Mutex::new(None);

pub fn open_companion_choice(
    display_name: &str,
    is_mandy: bool,
    is_male_partner: bool,
    selection: Option<crate::interaction::companion::GuestSelection>,
) {
    if is_modal_open() {
        return;
    }
    let Ok(mut pair) = PAIR_SELECTION.lock() else {
        return;
    };
    *pair = selection;
    drop(pair);
    if is_mandy {
        open_crib_choice_modal();
        return;
    }
    if is_modal_open() {
        return;
    }
    let pronoun = if is_male_partner { "him" } else { "her" };
    let body =
        format!("{display_name} leans in close. How do you want to spend time with {pronoun}?");
    let body = crate::vise::i18n::translate_owned(&body);
    let accept = if is_male_partner {
        "Have Sex (Keep Outfits)"
    } else {
        "Have Sex (Her Outfit)"
    };
    let kind = if is_mandy {
        MODAL_KIND_CRIB
    } else {
        MODAL_KIND_COMPANION_KEEP
    };
    queue_vise_page(
        kind,
        display_name,
        &body,
        [accept, "Have Sex (Completely Nude)", "Not Now"],
    );
    tracing::info!(
        "intimacy[VISE]: queued companion crib page ({display_name}, male={is_male_partner}, keep_outfits={})",
        !is_mandy
    );
}

/// True when the current choice dialog uses "Keep Outfits" semantics for its first button.
pub fn is_companion_keep_modal() -> bool {
    MODAL_KIND.load(Ordering::Acquire) == MODAL_KIND_COMPANION_KEEP
}

/// Queues opening a VISE choice prompt for Street Escort client negotiation.
pub fn open_street_escort_modal(keep_outfit_usd: u32, naked_usd: u32, walk_up: bool) {
    if is_modal_open() {
        return;
    }
    let body = if walk_up {
        "He walks up to you with an offer. Set your rate."
    } else {
        "The driver rolls down his window and asks what you're offering. Set your rate:"
    };
    let session = if walk_up { "Session" } else { "Car Session" };
    queue_vise_page(
        MODAL_KIND_STREET,
        "STREET CLIENT",
        body,
        [
            &format!("{session} (Keep Outfit) - ${keep_outfit_usd}"),
            &format!("{session} (Naked) - ${naked_usd}"),
            "Wave Him Off",
        ],
    );
    tracing::info!(
        "intimacy: queued VISE street escort negotiation choice prompt (${keep_outfit_usd} / ${naked_usd}, walk_up={walk_up})"
    );
}

/// Queues opening a VISE choice prompt for Jason's Club or Street Flirt interaction.
pub fn open_flirt_choice_modal(is_club: bool, club_name: Option<&str>, approached: bool) {
    if is_modal_open() {
        return;
    }
    let body = if approached {
        "She walks up to you with a smile. How do you respond?"
    } else if is_club {
        "She catches your eye across the club floor. How do you make your move?"
    } else {
        "You catch her eye on the street. Shoot your shot:"
    };
    let smooth_cstr: &'static std::ffi::CStr = if approached {
        c"Play It Smooth — Offer Her a Drink"
    } else if is_club {
        c"Smooth Line — Offer a Drink & Invite Her Out"
    } else {
        c"Smooth Compliment — Spit Game & Invite Her"
    };
    let bold_cstr: &'static std::ffi::CStr = if approached {
        c"Be Bold — Invite Her Back to Yours"
    } else if is_club {
        c"Bold Move — Ask to Take Her Straight Home"
    } else {
        c"Bold Move — Invite Her Straight Back to Yours"
    };
    queue_vise_group(
        MODAL_KIND_FLIRT,
        body,
        [
            smooth_cstr.to_str().unwrap_or("Smooth Flirt (Safer)"),
            bold_cstr.to_str().unwrap_or("Bold Invite Home (Riskier)"),
            "Walk Away",
        ],
    );
    tracing::info!(
        "intimacy: queued VISE flirt choice prompt (is_club={is_club}, club={club_name:?})"
    );
}

/// Queues one round of the "work for it" chat after she turned Jason down: her line and two replies.
pub fn open_flirt_chat_modal(
    _title: &'static std::ffi::CStr,
    her_line: &'static std::ffi::CStr,
    accept: &'static std::ffi::CStr,
    option: &'static std::ffi::CStr,
) {
    if is_modal_open() {
        return;
    }
    queue_vise_group(
        MODAL_KIND_FLIRT,
        her_line.to_str().unwrap_or(""),
        [
            accept.to_str().unwrap_or(""),
            option.to_str().unwrap_or(""),
            "Walk Away",
        ],
    );
}

/// Queues opening a VISE choice prompt for clocking in at a strip club.
/// Buttons are in display order `[cancel, option, accept]`: `Not Now` = SPACE (pad A),
/// `Clock In (Keep Current Outfit)` = B (`INPUT_CONTEXT_X`), `Clock In (Stage Lingerie)` = F
/// (pad Y); see `choice_code`.
pub fn open_club_clockin_modal(club_name: &str) {
    if is_modal_open() {
        return;
    }
    queue_vise_page_buttons(
        MODAL_KIND_CLUB_CLOCKIN,
        club_name,
        "Ready to clock in for your stripper shift? Choose your stage outfit:",
        &[
            "Not Now",
            "Clock In (Keep Current Outfit)",
            "Clock In (Stage Lingerie)",
        ],
    );
    tracing::info!("intimacy[club]: queued native clock-in modal for '{club_name}'");
}

/// Queues the two-option stage-mode choice after clocking in at Jack of Hearts / Delights Cabaret.
/// Slot 1 (pad A) = `With Colleagues` (keep the club's other stage dancers), slot 2 (pad B) =
/// `My Stage (Clear Stage)` (clear the stage as before).
///
/// `recommend_solo` marks the recommended option: Lucia working on her own recommends the solo
/// stage, while Jason sending her to work recommends keeping colleagues for shift swaps.
pub fn open_club_stage_mode_modal(recommend_solo: bool) {
    if is_modal_open() {
        return;
    }
    let [with_colleagues, my_stage] = stage_mode_buttons(recommend_solo);
    if queue_vise_page_buttons(
        MODAL_KIND_CLUB_STAGE_MODE,
        "STAGE MODE",
        "How do you want to work the stage tonight?",
        &[with_colleagues, my_stage],
    ) {
        tracing::info!(
            "intimacy[club]: queued stage mode choice modal (recommend_solo={recommend_solo})"
        );
    }
}

/// Button labels for the two-button stage-mode modal; only the recommended option gets the suffix.
fn stage_mode_buttons(recommend_solo: bool) -> [&'static str; 2] {
    if recommend_solo {
        ["With Colleagues", "My Stage (Clear Stage) (Recommended)"]
    } else {
        ["With Colleagues (Recommended)", "My Stage (Clear Stage)"]
    }
}

/// Queues the "perform with this dancer / swap shift" dialog, only for stage slots with an
/// authored paired routine. Slots without a paired routine swap shift directly on the targeted Y
/// prompt, so no secondary menu is shown there.
///
/// Button order follows `choice_code`: `Decline` = Never Mind, `Nude` = Dance Together,
/// `Bikini` = Swap Shift.
pub fn open_club_shift_swap_modal() {
    if is_modal_open() {
        return;
    }
    if queue_vise_page_buttons(
        MODAL_KIND_CLUB_SHIFT_SWAP,
        "STAGE WITH HER",
        "What should Lucia do with this dancer?",
        &["Never Mind", "Dance Together", "Swap Shift"],
    ) {
        tracing::info!("intimacy[club]: queued dancer choice modal (duet=true)");
    }
}

/// Queues the three-choice stranger invitation dialog when a random man asks nude Lucia for sex.
/// Uses the same native group + `HUD_PauseMenu` blur/freeze as the stage outfit modal; the line
/// deliberately contains no key descriptions. Button order follows `choice_code`:
/// `Bikini` = Accept Invitation (Keep Outfit), `Nude` = Accept Invitation (Completely Nude),
/// `Decline` = Decline Invitation.
pub fn open_npc_asked_modal(name: &str) -> bool {
    if is_modal_open() {
        return false;
    }
    let body = crate::vise::i18n::translate_owned(&format!("A man asks {name} for sex."));
    if queue_vise_page_buttons(
        MODAL_KIND_NPC_ASKED,
        "STRANGER'S OFFER",
        &body,
        &[
            "Decline Invitation",
            "Accept Invitation (Completely Nude)",
            "Accept Invitation (Keep Outfit)",
        ],
    ) {
        tracing::info!("intimacy[npc_sex]: queued stranger invitation choice modal");
        true
    } else {
        false
    }
}

/// Queues the four-button second-level scene controls dialog (opened by a short RB tap
/// during a scene). Uses the same native group + `HUD_PauseMenu` blur/freeze as other
/// dialogs; the body deliberately contains no key descriptions. Slot order is fixed by
/// VISE `group_show` to A/X/Y/B: Speed Down, Speed Up, Back, Cycle Outfit. `Cycle Outfit`
/// deliberately uses the free `B` slot rather than the vanilla-conflicting `Y` (F/E) slot.
pub fn open_scene_options_modal() -> bool {
    if is_modal_open() {
        return false;
    }
    if queue_vise_page_buttons(
        MODAL_KIND_SCENE_OPTIONS,
        "SCENE OPTIONS",
        "Adjust playback speed or change outfits.",
        &["Speed Down", "Speed Up", "Back", "Cycle Outfit"],
    ) {
        tracing::info!("intimacy[VISE]: queued scene options choice modal");
        true
    } else {
        false
    }
}

/// Dismisses the scene-options dialog only, including any undelivered choice.
pub(crate) fn dismiss_scene_options_modal() {
    if MODAL_KIND.load(Ordering::Acquire) == MODAL_KIND_SCENE_OPTIONS {
        dismiss_kitchen_choice_modal();
        PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    }
}

fn scene_option_from_raw(raw: u8) -> Option<SceneOption> {
    match raw {
        CHOICE_DECLINE => Some(SceneOption::SpeedDown),
        CHOICE_NUDE => Some(SceneOption::SpeedUp),
        CHOICE_BIKINI => Some(SceneOption::CycleOutfit),
        _ => None,
    }
}

/// Takes a completed player choice from the native Scene Options dialog.
pub fn take_scene_option() -> Option<SceneOption> {
    if MODAL_KIND.load(Ordering::Acquire) != MODAL_KIND_SCENE_OPTIONS {
        return None;
    }
    scene_option_from_raw(PENDING_CHOICE.swap(CHOICE_NONE, Ordering::AcqRel))
}

/// Dismisses our stranger-invitation dialog only, including any undelivered choice.
pub(crate) fn dismiss_npc_asked_modal() {
    if MODAL_KIND.load(Ordering::Acquire) == MODAL_KIND_NPC_ASKED {
        dismiss_kitchen_choice_modal();
        PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    }
}

/// Queues opening a VISE choice prompt for inviting a club patron to a VIP booth.
pub fn open_club_offer_modal(lap_usd: u32, vip_usd: u32) {
    if is_modal_open() {
        return;
    }
    queue_vise_page(
        MODAL_KIND_CLUB_OFFER,
        "PRIVATE DANCE",
        "Invite this patron to a VIP booth? Set your offer:",
        [
            &format!("Standard Lap Dance - ${lap_usd}"),
            &format!("VIP Happy Ending - ${vip_usd}"),
            "Never Mind",
        ],
    );
    tracing::info!(
        "intimacy[club]: queued native private dance offer modal (${lap_usd} / ${vip_usd})"
    );
}

/// Queues opening a VISE choice prompt for mid-dance VIP Happy Ending upsell or strip.
pub fn open_club_upsell_modal(bonus_usd: u32, strip_label: &str) {
    if is_modal_open() {
        return;
    }
    queue_vise_page(
        MODAL_KIND_CLUB_UPSELL,
        "VIP BOOTH",
        "He's hooked on your dance. Take it further right here in the VIP booth?",
        [
            &format!("Offer Happy Ending (+${bonus_usd})"),
            strip_label,
            "Keep Dancing",
        ],
    );
    tracing::info!(
        "intimacy[club]: queued native VIP booth upsell modal (+${bonus_usd}, strip='{strip_label}')"
    );
}

/// Queues opening the VISE 3-choice prompt when Lucia interacts with an apartment Couch/Chair
/// alongside a paying incall client (Private Lap Dance vs Full VIP Session).
pub fn open_incall_couch_modal(
    client_name: &str,
    rate_usd: u32,
    already_paid_base: bool,
    upsell_usd: u32,
) {
    if is_modal_open() {
        return;
    }
    let body = format!(
        "{client_name} is ready on your couch. Give him a private lap dance or jump straight into a full VIP session:"
    );
    let lap_str = if already_paid_base {
        "Give Private Lap Dance (Bonus Show)".to_owned()
    } else {
        format!("Give Private Lap Dance (+${rate_usd})")
    };
    let vip_str = if already_paid_base {
        format!("Full VIP Session — VISF (+${upsell_usd} Upsell)")
    } else {
        format!("Full VIP Session — VISF (+${rate_usd})")
    };
    queue_vise_page(
        MODAL_KIND_INCALL_COUCH,
        client_name,
        &body,
        [&lap_str, &vip_str, "Not Now"],
    );
    tracing::info!(
        "intimacy[incall]: queued apartment couch modal for '{client_name}' (rate=${rate_usd}, paid_base={already_paid_base})"
    );
}

/// Queues opening the VISE 3-choice prompt when Lucia interacts with a paying incall client on
/// foot in any apartment/house (Private Twerk & Strip Show vs Full VIP VISF Session — works with
/// or without a stripper pole!).
pub fn open_incall_standing_modal(
    client_name: &str,
    rate_usd: u32,
    already_paid_base: bool,
    upsell_usd: u32,
) {
    if is_modal_open() {
        return;
    }
    let body = format!(
        "{client_name} is ready for a private show at your place. Twerk & strip for cash tips, or start a full VIP session:"
    );
    let dance_str = if already_paid_base {
        "Private Twerk & Strip Show (+3D Tips)".to_owned()
    } else {
        format!("Private Twerk & Strip Show (+${rate_usd} + Tips)")
    };
    let vip_str = if already_paid_base {
        format!("Full VIP Session — VISF (+${upsell_usd} Upsell)")
    } else {
        format!("Full VIP Session — VISF (+${rate_usd})")
    };
    queue_vise_page(
        MODAL_KIND_INCALL_STANDING,
        client_name,
        &body,
        [&dance_str, &vip_str, "Not Now"],
    );
    tracing::info!(
        "intimacy[incall]: queued apartment standing show modal for '{client_name}' (rate=${rate_usd}, paid_base={already_paid_base})"
    );
}

/// Queues opening a VISE choice prompt for Mandy's safehouse hangout (`from_mission = false`).
pub fn open_crib_choice_modal() {
    if is_modal_open() {
        return;
    }
    queue_vise_page(
        MODAL_KIND_CRIB,
        "MANDY",
        "Mandy leans in close at your place. How do you want to spend time with her?",
        [
            "Have Sex (Her Bikini)",
            "Have Sex (Completely Nude)",
            "Not Now",
        ],
    );
    tracing::info!("intimacy: queued VISE crib hangout choice prompt");
}

/// Queues dismissing our VISE choice prompt cleanly if it is open.
pub fn dismiss_kitchen_choice_modal() {
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    MODAL_PENDING_OPEN.store(false, Ordering::Release);
    if crate::ui::vise_bridge::choice_busy() {
        crate::ui::vise_bridge::request_close_choice();
    }
}

/// Cancel only the dialog this interaction owns, including any undelivered choice.
pub(crate) fn cancel_offer_modal(street: bool) {
    let expected = if street {
        MODAL_KIND_STREET
    } else {
        MODAL_KIND_FLIRT
    };
    if MODAL_KIND.load(Ordering::Acquire) == expected {
        dismiss_kitchen_choice_modal();
        PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    }
}

/// Takes any completed player choice from the VISE choice prompt: `(choice, from_mission)`.
/// Only consumes Mission/Crib choices (leaves StreetEscort, Flirt & StripClub choices for their own consumers).
pub fn take_choice() -> Option<(
    KitchenChoice,
    bool,
    Option<crate::interaction::companion::GuestSelection>,
)> {
    take_choice_for_kinds(&[MODAL_KIND_CRIB, MODAL_KIND_MISSION])
}

/// Takes a completed choice from a non-Mandy companion crib dialog ("Keep Outfits" semantics).
pub fn take_companion_keep_choice() -> Option<(
    KitchenChoice,
    bool,
    Option<crate::interaction::companion::GuestSelection>,
)> {
    take_choice_for_kinds(&[MODAL_KIND_COMPANION_KEEP])
}

fn take_choice_for_kinds(
    kinds: &[u8],
) -> Option<(
    KitchenChoice,
    bool,
    Option<crate::interaction::companion::GuestSelection>,
)> {
    let kind = MODAL_KIND.load(Ordering::Acquire);
    if !kinds.contains(&kind) {
        return None;
    }
    let raw = PENDING_CHOICE.swap(CHOICE_NONE, Ordering::AcqRel);
    let choice = match raw {
        CHOICE_BIKINI => KitchenChoice::Bikini,
        CHOICE_NUDE => KitchenChoice::Nude,
        CHOICE_DECLINE => KitchenChoice::Decline,
        _ => return None,
    };
    let mission = MODAL_FROM_MISSION.load(Ordering::Acquire);
    let selection = PAIR_SELECTION.lock().ok()?.take().filter(|_| !mission);
    Some((choice, mission, selection))
}

/// Takes any completed player choice from the native Club / Street Flirt modal dialog.
pub fn take_flirt_choice() -> Option<FlirtApproach> {
    if MODAL_KIND.load(Ordering::Acquire) != MODAL_KIND_FLIRT {
        return None;
    }
    let raw = PENDING_CHOICE.swap(CHOICE_NONE, Ordering::AcqRel);
    match raw {
        CHOICE_BIKINI => Some(FlirtApproach::Smooth),
        CHOICE_NUDE => Some(FlirtApproach::Bold),
        CHOICE_DECLINE => Some(FlirtApproach::WalkAway),
        _ => None,
    }
}

fn take_choice_for_kind(expected_kind: u8) -> Option<KitchenChoice> {
    if MODAL_KIND.load(Ordering::Acquire) != expected_kind {
        return None;
    }
    // Two-button dialogs keep `CHOICE_WAITING` until the player actually picks a slot;
    // never consume that sentinel here or the modal would be re-opened before the choice lands.
    if two_button_kind(expected_kind) && PENDING_CHOICE.load(Ordering::Acquire) == CHOICE_WAITING {
        return None;
    }
    let raw = PENDING_CHOICE.swap(CHOICE_NONE, Ordering::AcqRel);
    match raw {
        CHOICE_BIKINI => Some(KitchenChoice::Bikini),
        CHOICE_NUDE => Some(KitchenChoice::Nude),
        CHOICE_DECLINE => Some(KitchenChoice::Decline),
        _ => None,
    }
}

pub(crate) fn take_phone_action(action: PhoneAction) -> Option<KitchenChoice> {
    take_choice_for_kind(action.kind())
}

/// Takes any completed player choice from the native Street Escort negotiation modal.
pub fn take_street_escort_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_STREET)
}

/// Takes any completed player choice from the native Strip Club clock-in modal.
pub fn take_club_clockin_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_CLUB_CLOCKIN)
}

/// Takes the completed stage-mode choice: `Bikini` = solo / clear stage, `Decline` = with colleagues.
pub fn take_club_stage_mode_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_CLUB_STAGE_MODE)
}

/// Takes the completed dancer choice: `Bikini` = swap shift, `Nude` = dance together,
/// `Decline` = never mind.
pub fn take_club_shift_swap_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_CLUB_SHIFT_SWAP)
}

/// Takes the completed stranger-invitation choice: `Bikini` = accept keeping outfit,
/// `Nude` = accept completely nude, `Decline` = decline.
pub fn take_npc_asked_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_NPC_ASKED)
}

/// Takes any completed player choice from the native Strip Club private-dance offer modal.
pub fn take_club_offer_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_CLUB_OFFER)
}

/// Takes any completed player choice from the native Strip Club mid-dance VIP upsell modal.
pub fn take_club_upsell_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_CLUB_UPSELL)
}

/// Takes any completed player choice from Lucia's native Fappages listing tier modal.
pub fn take_lucia_listing_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_LUCIA_LISTING)
}

/// Takes any completed player choice from Lucia's apartment couch/chair paying-client modal.
pub fn take_incall_couch_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_INCALL_COUCH)
}

/// Takes any completed player choice from Lucia's apartment standing paying-client modal.
pub fn take_incall_standing_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_INCALL_STANDING)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_options_maps_four_slots_with_outfit_on_b() {
        // Second-level group_show slots 1..4 = A/X/Y/B, independent of first-level scene prompts.
        assert_eq!(
            scene_option_from_raw(scene_option_choice_code(1)),
            Some(SceneOption::SpeedDown)
        );
        assert_eq!(
            scene_option_from_raw(scene_option_choice_code(2)),
            Some(SceneOption::SpeedUp)
        );
        // Slot 3 is Y / keyboard F/E (vanilla enter_vehicle): Back, no action.
        assert_eq!(scene_option_choice_code(3), CHOICE_NONE);
        assert_eq!(
            scene_option_from_raw(scene_option_choice_code(4)),
            Some(SceneOption::CycleOutfit)
        );
        assert_eq!(scene_option_from_raw(CHOICE_NONE), None);
        assert_eq!(scene_option_from_raw(CHOICE_WAITING), None);
        for label in [
            "Scene Options",
            "Adjust playback speed or change outfits.",
            "Speed Down",
            "Speed Up",
            "Back",
            "Cycle Outfit",
        ] {
            assert_ne!(
                crate::vise::i18n::translate_for("zh-CN", label),
                label,
                "missing zh-CN translation: {label}"
            );
            assert_eq!(crate::vise::i18n::translate_for("en", label), label);
        }
    }

    #[test]
    fn phone_action_choices_are_delivered_only_to_their_owner() {
        MODAL_KIND.store(PhoneAction::Fappages.kind(), Ordering::Release);
        PENDING_CHOICE.store(CHOICE_WAITING, Ordering::Release);
        assert_eq!(take_phone_action(PhoneAction::Fappages), None);
        publish_page_choice(two_button_choice_code(2));
        assert!(is_modal_open());
        assert_eq!(take_phone_action(PhoneAction::Pester), None);
        assert_eq!(
            take_phone_action(PhoneAction::Fappages),
            Some(KitchenChoice::Bikini)
        );
        assert_eq!(take_phone_action(PhoneAction::Fappages), None);
        MODAL_KIND.store(PhoneAction::Pester.kind(), Ordering::Release);
        PENDING_CHOICE.store(two_button_choice_code(1), Ordering::Release);
        assert_eq!(
            take_phone_action(PhoneAction::Pester),
            Some(KitchenChoice::Decline)
        );
        PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
        publish_page_choice(two_button_choice_code(2));
        assert_eq!(take_phone_action(PhoneAction::Pester), None);
        MODAL_KIND.store(MODAL_KIND_CRIB, Ordering::Release);
    }

    #[test]
    fn three_button_choice_stays_open_until_owner_consumes_it() {
        MODAL_KIND.store(MODAL_KIND_CLUB_SHIFT_SWAP, Ordering::Release);
        PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
        MODAL_PENDING_OPEN.store(false, Ordering::Release);
        // The script-thread pump closes the native VISE group and publishes the answer before the
        // owner's frame calls `take_club_shift_swap_choice` — every caller must still see an open
        // modal so it does not re-queue and overwrite the player's selection.
        publish_page_choice(choice_code(3));
        assert!(is_modal_open());
        assert_eq!(take_club_shift_swap_choice(), Some(KitchenChoice::Bikini));
        assert!(!is_modal_open());
        MODAL_KIND.store(MODAL_KIND_CRIB, Ordering::Release);
    }

    #[test]
    fn two_button_dialogs_wait_for_choice_before_publishing() {
        for kind in [
            MODAL_KIND_CLUB_STAGE_MODE,
            PhoneAction::Fappages.kind(),
            PhoneAction::Pester.kind(),
        ] {
            assert_eq!(initial_pending_choice(kind), CHOICE_WAITING);
        }
        assert_eq!(initial_pending_choice(MODAL_KIND_CLUB_CLOCKIN), CHOICE_NONE);
        assert_eq!(initial_pending_choice(MODAL_KIND_CLUB_OFFER), CHOICE_NONE);
        assert_eq!(
            initial_pending_choice(MODAL_KIND_CLUB_SHIFT_SWAP),
            CHOICE_NONE
        );

        // Reproduce the stage-mode modal lifetime: queue -> take (before input) -> publish -> take.
        MODAL_KIND.store(MODAL_KIND_CLUB_STAGE_MODE, Ordering::Release);
        PENDING_CHOICE.store(
            initial_pending_choice(MODAL_KIND_CLUB_STAGE_MODE),
            Ordering::Release,
        );
        MODAL_PENDING_OPEN.store(true, Ordering::Release);
        assert!(is_modal_open());
        assert_eq!(take_club_stage_mode_choice(), None);
        assert!(
            is_modal_open(),
            "WAITING sentinel must not be consumed by take"
        );

        publish_page_choice(two_button_choice_code(2));
        MODAL_PENDING_OPEN.store(false, Ordering::Release);
        assert!(is_modal_open());
        assert_eq!(
            take_club_stage_mode_choice(),
            Some(KitchenChoice::Bikini),
            "slot 2 must be delivered to the stage-mode owner"
        );
        assert_eq!(take_club_stage_mode_choice(), None);
        assert!(!is_modal_open());
        MODAL_KIND.store(MODAL_KIND_CRIB, Ordering::Release);
    }
}
