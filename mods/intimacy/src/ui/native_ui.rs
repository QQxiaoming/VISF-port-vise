//! 100% Native in-game In-Game Choice Dialog (`FeedsRoot.ModalDialogFeed`, Channel 7).
//!
//! Uses the game's own `modal_dialogue_template` (`11f05000_bin.dat`):
//! - `ModalItemCtor` (`0x14237F610`), `PostModalDialog` (`0x14225CCB0`), `DismissFeedItem` (`0x14225D290`).
//! - Labels served natively through `bbc_mods::pause_entries::set_label` (`0xBEBE_5000..0xBEBE_5004`).
//! - Input handled natively by the game's own `uiScreenHotkeyBehavior` (`AcceptButton`, `OptionButton`,
//!   `BackButton`), which automatically displays Keyboard key caps / Xbox glyphs / PlayStation glyphs
//!   via `larp-game::prompts` and works seamlessly on Keyboard+Mouse AND Controller.
//! - Button events observed cleanly via `UIEventBus::Dispatch` (`0x14224CD60`, channel `0` =
//!   `UI_EVENT_CHANNEL_FEED`, `FeedAccept` / `FeedOption` / `FeedBack`).

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicUsize, Ordering};

use crate::rva::{is_valid_ptr, rd};

pub static ORIG_UI_EVENT_DISPATCH: AtomicUsize = AtomicUsize::new(0);

// Disjoint custom label hashes (`native_screen` 0xBEBE_0xxx, `undress` 1xxx, `radio` 2xxx, `wardrobe` 3xxx-4xxx).
pub const TXT_KITCHEN_TITLE: u32 = 0xBEBE_5000;
pub const TXT_KITCHEN_BODY: u32 = 0xBEBE_5001;
pub const TXT_CHOICE_BIKINI: u32 = 0xBEBE_5002;
pub const TXT_CHOICE_NUDE: u32 = 0xBEBE_5003;
pub const TXT_CHOICE_DECLINE: u32 = 0xBEBE_5004;
pub const TXT_CRIB_BODY: u32 = 0xBEBE_5005;
pub const TXT_ESCORT_TITLE: u32 = 0xBEBE_5006;
pub const TXT_ESCORT_BODY: u32 = 0xBEBE_5007;
pub const TXT_CHOICE_KEEP_OUTFIT: u32 = 0xBEBE_5008;
pub const TXT_CHOICE_KEEP_OUTFITS_MALE: u32 = 0xBEBE_5009;
pub const TXT_STREET_TITLE: u32 = 0xBEBE_500A;
pub const TXT_STREET_BODY: u32 = 0xBEBE_500B;
pub const TXT_STREET_KEEP_OUTFIT: u32 = 0xBEBE_500C;
pub const TXT_STREET_NAKED: u32 = 0xBEBE_500D;
pub const TXT_STREET_DECLINE: u32 = 0xBEBE_500E;
pub const TXT_FLIRT_TITLE: u32 = 0xBEBE_5010;
pub const TXT_FLIRT_BODY: u32 = 0xBEBE_5011;
pub const TXT_FLIRT_SMOOTH: u32 = 0xBEBE_5012;
pub const TXT_FLIRT_BOLD: u32 = 0xBEBE_5013;
pub const TXT_FLIRT_BACK: u32 = 0xBEBE_5014;
pub const TXT_CLUB_CLOCKIN_TITLE: u32 = 0xBEBE_5020;
pub const TXT_CLUB_CLOCKIN_BODY: u32 = 0xBEBE_5021;
pub const TXT_CLUB_CLOCKIN_LINGERIE: u32 = 0xBEBE_5022;
pub const TXT_CLUB_CLOCKIN_KEEP: u32 = 0xBEBE_5023;
pub const TXT_CLUB_CLOCKIN_CANCEL: u32 = 0xBEBE_5024;
pub const TXT_CLUB_OFFER_TITLE: u32 = 0xBEBE_5025;
pub const TXT_CLUB_OFFER_BODY: u32 = 0xBEBE_5026;
pub const TXT_CLUB_OFFER_LAP: u32 = 0xBEBE_5027;
pub const TXT_CLUB_OFFER_VIP: u32 = 0xBEBE_5028;
pub const TXT_CLUB_OFFER_CANCEL: u32 = 0xBEBE_5029;
pub const TXT_CLUB_UPSELL_TITLE: u32 = 0xBEBE_502A;
pub const TXT_CLUB_UPSELL_BODY: u32 = 0xBEBE_502B;
pub const TXT_CLUB_UPSELL_HAPPY: u32 = 0xBEBE_502C;
pub const TXT_CLUB_UPSELL_STRIP: u32 = 0xBEBE_502D;
pub const TXT_CLUB_UPSELL_CANCEL: u32 = 0xBEBE_502E;
pub const TXT_LUCIA_LISTING_TITLE: u32 = 0xBEBE_5030;
pub const TXT_LUCIA_LISTING_BODY: u32 = 0xBEBE_5031;
pub const TXT_LUCIA_LISTING_STD: u32 = 0xBEBE_5032;
pub const TXT_LUCIA_LISTING_VIP: u32 = 0xBEBE_5033;
pub const TXT_LUCIA_LISTING_PAUSE: u32 = 0xBEBE_5034;
pub const TXT_INCALL_COUCH_TITLE: u32 = 0xBEBE_5035;
pub const TXT_INCALL_COUCH_BODY: u32 = 0xBEBE_5036;
pub const TXT_INCALL_COUCH_LAP: u32 = 0xBEBE_5037;
pub const TXT_INCALL_COUCH_VIP: u32 = 0xBEBE_5038;
pub const TXT_INCALL_COUCH_CANCEL: u32 = 0xBEBE_5039;
pub const TXT_INCALL_STAND_TITLE: u32 = 0xBEBE_5040;
pub const TXT_INCALL_STAND_BODY: u32 = 0xBEBE_5041;
pub const TXT_INCALL_STAND_DANCE: u32 = 0xBEBE_5042;
pub const TXT_INCALL_STAND_VIP: u32 = 0xBEBE_5043;
pub const TXT_INCALL_STAND_CANCEL: u32 = 0xBEBE_5044;

// Verified `UI_EVENT_CHANNEL_FEED` (`channel == 0`) button event hashes (`0x1427E6650`, `0x1428B9857`).
const UI_CHANNEL_FEED: u32 = 0;
const HASH_FEED_ACCEPT: u32 = 0x9840_1679; // joaat("feedaccept") -> AcceptButton (A / Cross / Enter)
const HASH_FEED_OPTION: u32 = 0x13AC_F073; // joaat("feedoption") -> OptionButton (X / Square / X)
const HASH_FEED_BACK: u32 = 0xE925_4527;   // joaat("feedback")   -> BackButton   (B / Circle / Backspace)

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

static MODAL_HANDLE: AtomicU32 = AtomicU32::new(0);
static MODAL_PENDING_OPEN: AtomicBool = AtomicBool::new(false);
static MODAL_NATIVE_PENDING: AtomicBool = AtomicBool::new(false);
static MODAL_FROM_MISSION: AtomicBool = AtomicBool::new(false);
static MODAL_USES_VISE_GROUP: AtomicBool = AtomicBool::new(false);
static MODAL_KIND: AtomicU8 = AtomicU8::new(MODAL_KIND_CRIB);
static PENDING_CHOICE: AtomicU8 = AtomicU8::new(CHOICE_NONE);

/// Registers all native text labels for the Mandy kitchen choice modal via `bbc-mods`'s text lookup hook.
pub fn register_labels() {
    bbc_mods::pause_entries::set_label(TXT_KITCHEN_TITLE, Some(c"MANDY"));
    bbc_mods::pause_entries::set_label(
        TXT_KITCHEN_BODY,
        Some(c"Mandy opens the cigar box in the kitchen and leans in close. How do you want to spend time with her?"),
    );
    bbc_mods::pause_entries::set_label(
        TXT_CRIB_BODY,
        Some(c"Mandy leans in close. How do you want to spend time with her?"),
    );
    bbc_mods::pause_entries::set_label(TXT_CHOICE_BIKINI, Some(c"Have Sex (Her Bikini)"));
    bbc_mods::pause_entries::set_label(TXT_CHOICE_KEEP_OUTFIT, Some(c"Have Sex (Her Outfit)"));
    bbc_mods::pause_entries::set_label(TXT_CHOICE_KEEP_OUTFITS_MALE, Some(c"Have Sex (Keep Outfits)"));
    bbc_mods::pause_entries::set_label(TXT_CHOICE_NUDE, Some(c"Have Sex (Completely Nude)"));
    bbc_mods::pause_entries::set_label(TXT_CHOICE_DECLINE, Some(c"Not Now"));
    bbc_mods::pause_entries::set_label(TXT_ESCORT_TITLE, Some(c"FAPPAGES"));
    bbc_mods::pause_entries::set_label(
        TXT_ESCORT_BODY,
        Some(c"She leans in close. How do you want to spend time with her?"),
    );
    bbc_mods::pause_entries::set_label(TXT_STREET_TITLE, Some(c"STREET CLIENT"));
    bbc_mods::pause_entries::set_label(
        TXT_STREET_BODY,
        Some(c"The driver rolls down his window and asks what you're offering. Set your rate:"),
    );
    bbc_mods::pause_entries::set_label(TXT_STREET_KEEP_OUTFIT, Some(c"Car Session (Keep Outfit) - $200"));
    bbc_mods::pause_entries::set_label(TXT_STREET_NAKED, Some(c"Car Session (Naked) - $350"));
    bbc_mods::pause_entries::set_label(TXT_STREET_DECLINE, Some(c"Wave Him Off"));
    bbc_mods::pause_entries::set_label(TXT_FLIRT_TITLE, Some(c"FLIRT"));
    bbc_mods::pause_entries::set_label(TXT_FLIRT_BODY, Some(c"She catches your eye. How do you play it?"));
    bbc_mods::pause_entries::set_label(TXT_FLIRT_SMOOTH, Some(c"Smooth Flirt (Safer)"));
    bbc_mods::pause_entries::set_label(TXT_FLIRT_BOLD, Some(c"Bold Invite Home (Riskier)"));
    bbc_mods::pause_entries::set_label(TXT_FLIRT_BACK, Some(c"Walk Away"));
    bbc_mods::pause_entries::set_label(TXT_CLUB_CLOCKIN_TITLE, Some(c"THE JACK OF HEARTS"));
    bbc_mods::pause_entries::set_label(
        TXT_CLUB_CLOCKIN_BODY,
        Some(c"Ready to clock in for your stripper shift? Choose your stage outfit:"),
    );
    bbc_mods::pause_entries::set_label(TXT_CLUB_CLOCKIN_LINGERIE, Some(c"Clock In (Stage Lingerie)"));
    bbc_mods::pause_entries::set_label(TXT_CLUB_CLOCKIN_KEEP, Some(c"Clock In (Keep Current Outfit)"));
    bbc_mods::pause_entries::set_label(TXT_CLUB_CLOCKIN_CANCEL, Some(c"Not Now"));
    bbc_mods::pause_entries::set_label(TXT_CLUB_OFFER_TITLE, Some(c"PRIVATE DANCE"));
    bbc_mods::pause_entries::set_label(
        TXT_CLUB_OFFER_BODY,
        Some(c"Invite this patron to a VIP booth? Set your offer:"),
    );
    bbc_mods::pause_entries::set_label(TXT_CLUB_OFFER_LAP, Some(c"Standard Lap Dance - $150"));
    bbc_mods::pause_entries::set_label(TXT_CLUB_OFFER_VIP, Some(c"VIP Happy Ending - $400"));
    bbc_mods::pause_entries::set_label(TXT_CLUB_OFFER_CANCEL, Some(c"Never Mind"));
    bbc_mods::pause_entries::set_label(TXT_CLUB_UPSELL_TITLE, Some(c"VIP BOOTH"));
    bbc_mods::pause_entries::set_label(
        TXT_CLUB_UPSELL_BODY,
        Some(c"He's hooked on your dance. Take it further right here in the VIP booth?"),
    );
    bbc_mods::pause_entries::set_label(TXT_CLUB_UPSELL_HAPPY, Some(c"Offer Happy Ending (+$250)"));
    bbc_mods::pause_entries::set_label(TXT_CLUB_UPSELL_STRIP, Some(c"Strip / Tease Layer"));
    bbc_mods::pause_entries::set_label(TXT_CLUB_UPSELL_CANCEL, Some(c"Keep Dancing"));
    bbc_mods::pause_entries::set_label(TXT_LUCIA_LISTING_TITLE, Some(c"FAPPAGES — MY ESCORT LISTING"));
    bbc_mods::pause_entries::set_label(
        TXT_LUCIA_LISTING_BODY,
        Some(c"Manage your Lucia incall listing on Fappages. Clients will message you for private apartment pole shows, couch lap dances, and full VIP sessions."),
    );
    bbc_mods::pause_entries::set_label(TXT_LUCIA_LISTING_STD, Some(c"Go Online — Standard Rates ($250-$450)"));
    bbc_mods::pause_entries::set_label(TXT_LUCIA_LISTING_VIP, Some(c"Go Online — VIP Rates ($400-$750)"));
    bbc_mods::pause_entries::set_label(TXT_LUCIA_LISTING_PAUSE, Some(c"Pause My Listing (Offline)"));
    bbc_mods::pause_entries::set_label(TXT_INCALL_COUCH_TITLE, Some(c"APARTMENT CLIENT"));
    bbc_mods::pause_entries::set_label(TXT_INCALL_COUCH_CANCEL, Some(c"Not Now"));
    bbc_mods::pause_entries::set_label(TXT_INCALL_STAND_TITLE, Some(c"APARTMENT CLIENT"));
    bbc_mods::pause_entries::set_label(TXT_INCALL_STAND_CANCEL, Some(c"Not Now"));
}

pub(crate) fn set_localized_label(hash: u32, text: &str) {
    let text = bbc_mods::i18n::translate_owned(text);
    let text = std::ffi::CString::new(text).expect("native prompt text must not contain NUL bytes");
    bbc_mods::pause_entries::set_label(hash, Some(Box::leak(text.into_boxed_c_str())));
}

/// Maps a `UI_EVENT_CHANNEL_FEED` hash payload to a `KitchenChoice`.
#[inline]
pub(crate) fn map_feed_event_hash(hash: u32) -> Option<KitchenChoice> {
    match hash {
        HASH_FEED_ACCEPT => Some(KitchenChoice::Bikini),
        HASH_FEED_OPTION => Some(KitchenChoice::Nude),
        HASH_FEED_BACK => Some(KitchenChoice::Decline),
        _ => None,
    }
}

/// Returns true if our native kitchen choice modal is currently open or queued to open.
pub fn is_modal_open() -> bool {
    let kind = MODAL_KIND.load(Ordering::Acquire);
    MODAL_HANDLE.load(Ordering::Acquire) != 0
        || MODAL_PENDING_OPEN.load(Ordering::Acquire)
        || (matches!(kind, MODAL_KIND_FAPPAGES_ACTION | MODAL_KIND_PESTER_ACTION)
            && PENDING_CHOICE.load(Ordering::Acquire) != CHOICE_NONE)
        || crate::vise_bridge::page_busy()
        || crate::vise_bridge::group_busy()
}

fn translated(text: &str) -> String {
    bbc_mods::i18n::translate_owned(text)
}

fn page_choice_code(slot: u8) -> u8 {
    match slot {
        1 => CHOICE_BIKINI,
        2 => CHOICE_DECLINE,
        3 => CHOICE_NUDE,
        _ => CHOICE_NONE,
    }
}

fn group_choice_code(slot: u8) -> u8 {
    match slot {
        1 => CHOICE_BIKINI,
        2 => CHOICE_NUDE,
        3 => CHOICE_DECLINE,
        _ => CHOICE_NONE,
    }
}

fn queue_vise_page(kind: u8, heading: &str, body: &str, buttons: [&str; 3]) {
    let _ = queue_vise_page_buttons(kind, heading, body, &[buttons[0], buttons[2], buttons[1]]);
}

fn queue_vise_page_buttons(kind: u8, heading: &str, body: &str, buttons: &[&str]) -> bool {
    let phone_action = matches!(kind, MODAL_KIND_FAPPAGES_ACTION | MODAL_KIND_PESTER_ACTION);
    PENDING_CHOICE.store(
        if phone_action { CHOICE_WAITING } else { CHOICE_NONE },
        Ordering::Release,
    );
    MODAL_FROM_MISSION.store(false, Ordering::Release);
    MODAL_KIND.store(kind, Ordering::Release);
    MODAL_USES_VISE_GROUP.store(false, Ordering::Release);
    MODAL_PENDING_OPEN.store(true, Ordering::Release);
    let heading = translated(heading);
    let body = translated(body);
    let translated_buttons: Vec<String> = buttons.iter().map(|text| translated(text)).collect();
    let button_refs: Vec<&str> = translated_buttons.iter().map(String::as_str).collect();
    let result = crate::vise_bridge::request_page(
        &heading,
        &body,
        &button_refs,
    );
    if let Err(reason) = result {
        PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
        MODAL_PENDING_OPEN.store(false, Ordering::Release);
        tracing::error!("intimacy[VISE]: failed to queue choice page: {reason}");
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
    if queue_vise_page_buttons(action.kind(), heading, body, &[accept, "Back"]) {
        PhoneActionOpen::Queued
    } else {
        PhoneActionOpen::Failed
    }
}

pub(crate) fn phone_action_active(action: PhoneAction) -> bool {
    MODAL_KIND.load(Ordering::Acquire) == action.kind()
        && (MODAL_PENDING_OPEN.load(Ordering::Acquire)
            || PENDING_CHOICE.load(Ordering::Acquire) != CHOICE_NONE
            || crate::vise_bridge::page_busy())
}

pub(crate) fn cancel_phone_action(action: PhoneAction) {
    if MODAL_KIND.load(Ordering::Acquire) != action.kind() {
        return;
    }
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    MODAL_PENDING_OPEN.store(false, Ordering::Release);
    if crate::vise_bridge::page_busy() {
        crate::vise_bridge::request_close_page();
    }
}

fn queue_vise_group(kind: u8, heading: &str, choices: [&str; 3]) {
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    MODAL_FROM_MISSION.store(false, Ordering::Release);
    MODAL_KIND.store(kind, Ordering::Release);
    MODAL_USES_VISE_GROUP.store(true, Ordering::Release);
    MODAL_PENDING_OPEN.store(true, Ordering::Release);
    let heading = translated(heading);
    let translated_choices = choices.map(|text| translated(text));
    let result = crate::vise_bridge::request_group(
        &heading,
        &[
            &translated_choices[0],
            &translated_choices[1],
            &translated_choices[2],
        ],
    );
    if let Err(reason) = result {
        MODAL_PENDING_OPEN.store(false, Ordering::Release);
        MODAL_USES_VISE_GROUP.store(false, Ordering::Release);
        tracing::error!("intimacy[VISE]: failed to queue interaction group: {reason}");
    }
}

fn publish_page_choice(choice: u8) {
    let kind = MODAL_KIND.load(Ordering::Acquire);
    if matches!(kind, MODAL_KIND_FAPPAGES_ACTION | MODAL_KIND_PESTER_ACTION) {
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
    let uses_group = MODAL_USES_VISE_GROUP.load(Ordering::Acquire);
    let choice = if uses_group {
        crate::vise_bridge::pump_group().map(group_choice_code)
    } else {
        crate::vise_bridge::pump_page().map(page_choice_code)
    };
    if let Some(choice) = choice {
        publish_page_choice(choice);
        MODAL_PENDING_OPEN.store(false, Ordering::Release);
        MODAL_USES_VISE_GROUP.store(false, Ordering::Release);
    } else if uses_group && !crate::vise_bridge::group_busy() {
        if MODAL_PENDING_OPEN.swap(false, Ordering::AcqRel) {
            tracing::error!("intimacy[VISE]: interaction group failed before opening");
        }
        MODAL_USES_VISE_GROUP.store(false, Ordering::Release);
    } else if !uses_group
        && MODAL_PENDING_OPEN.load(Ordering::Acquire)
        && !MODAL_NATIVE_PENDING.load(Ordering::Acquire)
        && !crate::vise_bridge::page_busy()
    {
        let _ = PENDING_CHOICE.compare_exchange(
            CHOICE_WAITING,
            CHOICE_NONE,
            Ordering::AcqRel,
            Ordering::Acquire,
        );
        MODAL_PENDING_OPEN.store(false, Ordering::Release);
        tracing::error!("intimacy[VISE]: choice UI failed before opening");
    }
}

pub(crate) fn has_page_work() -> bool {
    crate::vise_bridge::has_page_work() || crate::vise_bridge::has_group_work()
}

pub fn has_unconsumed_choice() -> bool {
    PENDING_CHOICE.load(Ordering::Acquire) != CHOICE_NONE
}

pub fn open_guest_choice(first: &'static str, second: &'static str) -> bool {
    if is_modal_open() { return false; }
    let body = bbc_mods::i18n::translate("Spend time with {first} alone or invite {second} to join?")
        .replace("{first}", &translated(first))
        .replace("{second}", &translated(second));
    queue_vise_page_buttons(MODAL_KIND_GUESTS, "INVITED GUESTS", &body, &["Pair", "Cancel", "Trio"])
}

pub fn take_guest_choice() -> Option<KitchenChoice> {
    take_choice_for_kind(MODAL_KIND_GUESTS)
}

/// Queues opening the game's native Modal Choice Dialog on the next script-thread pump.
pub fn open_kitchen_choice_modal(from_mission: bool) {
    if is_modal_open() {
        return;
    }
    PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    MODAL_FROM_MISSION.store(from_mission, Ordering::Release);
    MODAL_USES_VISE_GROUP.store(false, Ordering::Release);
    MODAL_KIND.store(
        if from_mission {
            MODAL_KIND_MISSION
        } else {
            MODAL_KIND_CRIB
        },
        Ordering::Release,
    );
    if !from_mission {
        queue_vise_page(
            MODAL_KIND_CRIB,
            "MANDY",
            "Mandy leans in close at your place. How do you want to spend time with her?",
            ["Have Sex (Her Bikini)", "Have Sex (Completely Nude)", "Not Now"],
        );
        tracing::info!("intimacy[VISE]: queued companion crib page");
        return;
    }
    MODAL_PENDING_OPEN.store(true, Ordering::Release);
    MODAL_NATIVE_PENDING.store(true, Ordering::Release);
    crate::undress::request_open_modal(
        TXT_KITCHEN_TITLE,
        TXT_KITCHEN_BODY,
        TXT_CHOICE_BIKINI,
        TXT_CHOICE_NUDE,
        TXT_CHOICE_DECLINE,
    );
    tracing::info!("intimacy: queued native in-game modal choice dialog (from_mission={from_mission})");
}

/// Queues opening the game's native Modal Choice Dialog for any companion safehouse hangout (`from_mission = false`).
pub fn open_companion_crib_choice_modal(display_name: &str, is_mandy: bool, is_male_partner: bool) {
    open_companion_choice(display_name, is_mandy, is_male_partner, None);
}

static PAIR_SELECTION: std::sync::Mutex<Option<crate::bootycall::GuestSelection>> = std::sync::Mutex::new(None);

pub fn open_companion_choice(
    display_name: &str, is_mandy: bool, is_male_partner: bool, selection: Option<crate::bootycall::GuestSelection>,
) {
    if is_modal_open() { return; }
    let Ok(mut pair) = PAIR_SELECTION.lock() else { return };
    *pair = selection;
    drop(pair);
    if is_mandy {
        open_crib_choice_modal();
        return;
    }
    if is_modal_open() {
        return;
    }
    let title = bbc_mods::i18n::translate_owned(display_name).to_uppercase();
    let title = std::ffi::CString::new(title).expect("native prompt title must not contain NUL bytes");
    bbc_mods::pause_entries::set_label(TXT_ESCORT_TITLE, Some(Box::leak(title.into_boxed_c_str())));
    let pronoun = if is_male_partner { "him" } else { "her" };
    let body = format!(
        "{display_name} leans in close. How do you want to spend time with {pronoun}?"
    );
    let body = bbc_mods::i18n::translate_owned(&body);
    let body_cstr =
        std::ffi::CString::new(body.clone()).expect("native prompt body must not contain NUL bytes");
    bbc_mods::pause_entries::set_label(
        TXT_ESCORT_BODY,
        Some(Box::leak(body_cstr.into_boxed_c_str())),
    );
    let accept = if is_male_partner {
        "Have Sex (Keep Outfits)"
    } else {
        "Have Sex (Her Outfit)"
    };
    queue_vise_page(
        MODAL_KIND_CRIB,
        display_name,
        &body,
        [accept, "Have Sex (Completely Nude)", "Not Now"],
    );
    tracing::info!("intimacy[VISE]: queued companion crib page ({display_name}, male={is_male_partner})");
}

/// Queues opening the game's native Modal Choice Dialog for Street Escort client negotiation.
pub fn open_street_escort_modal(keep_outfit_usd: u32, naked_usd: u32, walk_up: bool) {
    if is_modal_open() {
        return;
    }
    let body = if walk_up {
        c"He walks up to you with an offer. Set your rate."
    } else {
        c"The driver rolls down his window and asks what you're offering. Set your rate:"
    };
    bbc_mods::pause_entries::set_label(TXT_STREET_BODY, Some(body));
    let session = if walk_up { "Session" } else { "Car Session" };
    let keep_label = bbc_mods::i18n::translate("Car Session (Keep Outfit) - ${amount}")
        .replace("{amount}", &keep_outfit_usd.to_string())
        .replace("Car Session", session);
    if let Ok(a) = std::ffi::CString::new(keep_label) {
        bbc_mods::pause_entries::set_label(TXT_STREET_KEEP_OUTFIT, Some(Box::leak(a.into_boxed_c_str())));
    }
    let naked_label = bbc_mods::i18n::translate("Car Session (Naked) - ${amount}")
        .replace("{amount}", &naked_usd.to_string())
        .replace("Car Session", session);
    if let Ok(o) = std::ffi::CString::new(naked_label) {
        bbc_mods::pause_entries::set_label(TXT_STREET_NAKED, Some(Box::leak(o.into_boxed_c_str())));
    }
    queue_vise_page(
        MODAL_KIND_STREET,
        "STREET CLIENT",
        "The driver rolls down his window and asks what you're offering. Set your rate:",
        [
            &format!("Car Session (Keep Outfit) - ${keep_outfit_usd}"),
            &format!("Car Session (Naked) - ${naked_usd}"),
            "Wave Him Off",
        ],
    );
    tracing::info!(
        "intimacy: queued native in-game street escort negotiation modal (${keep_outfit_usd} / ${naked_usd})"
    );
}

/// Queues opening the game's native Modal Choice Dialog for Jason's Club or Street Flirt interaction.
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
    bbc_mods::pause_entries::set_label(TXT_FLIRT_SMOOTH, Some(smooth_cstr));
    bbc_mods::pause_entries::set_label(TXT_FLIRT_BOLD, Some(bold_cstr));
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
        "intimacy: queued native in-game flirt modal choice dialog (is_club={is_club}, club={club_name:?})"
    );
}

/// Queues one round of the "work for it" chat after she turned Jason down: her line and two replies.
pub fn open_flirt_chat_modal(
    title: &'static std::ffi::CStr,
    her_line: &'static std::ffi::CStr,
    accept: &'static std::ffi::CStr,
    option: &'static std::ffi::CStr,
) {
    if is_modal_open() {
        return;
    }
    bbc_mods::pause_entries::set_label(TXT_FLIRT_TITLE, Some(title));
    bbc_mods::pause_entries::set_label(TXT_FLIRT_BODY, Some(her_line));
    bbc_mods::pause_entries::set_label(TXT_FLIRT_SMOOTH, Some(accept));
    bbc_mods::pause_entries::set_label(TXT_FLIRT_BOLD, Some(option));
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

/// Queues opening the game's native Modal Choice Dialog for clocking in at a strip club.
pub fn open_club_clockin_modal(club_name: &str) {
    if is_modal_open() {
        return;
    }
    let title = bbc_mods::i18n::translate_owned(club_name).to_uppercase();
    let title = std::ffi::CString::new(title).expect("native prompt title must not contain NUL bytes");
    bbc_mods::pause_entries::set_label(TXT_CLUB_CLOCKIN_TITLE, Some(Box::leak(title.into_boxed_c_str())));
    queue_vise_page(
        MODAL_KIND_CLUB_CLOCKIN,
        club_name,
        "Ready to clock in for your stripper shift? Choose your stage outfit:",
        [
            "Clock In (Stage Lingerie)",
            "Clock In (Keep Current Outfit)",
            "Not Now",
        ],
    );
    tracing::info!("intimacy[club]: queued native clock-in modal for '{club_name}'");
}

/// Queues opening the game's native Modal Choice Dialog for inviting a club patron to a VIP booth.
pub fn open_club_offer_modal(lap_usd: u32, vip_usd: u32) {
    if is_modal_open() {
        return;
    }
    if let Ok(a) = std::ffi::CString::new(bbc_mods::i18n::translate("Standard Lap Dance - ${amount}").replace("{amount}", &lap_usd.to_string())) {
        bbc_mods::pause_entries::set_label(TXT_CLUB_OFFER_LAP, Some(Box::leak(a.into_boxed_c_str())));
    }
    if let Ok(o) = std::ffi::CString::new(bbc_mods::i18n::translate("VIP Happy Ending - ${amount}").replace("{amount}", &vip_usd.to_string())) {
        bbc_mods::pause_entries::set_label(TXT_CLUB_OFFER_VIP, Some(Box::leak(o.into_boxed_c_str())));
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
    tracing::info!("intimacy[club]: queued native private dance offer modal (${lap_usd} / ${vip_usd})");
}

/// Queues opening the game's native Modal Choice Dialog for mid-dance VIP Happy Ending upsell or strip.
pub fn open_club_upsell_modal(bonus_usd: u32, strip_label: &str) {
    if is_modal_open() {
        return;
    }
    if let Ok(a) = std::ffi::CString::new(bbc_mods::i18n::translate("Offer Happy Ending (+${amount})").replace("{amount}", &bonus_usd.to_string())) {
        bbc_mods::pause_entries::set_label(TXT_CLUB_UPSELL_HAPPY, Some(Box::leak(a.into_boxed_c_str())));
    }
    set_localized_label(TXT_CLUB_UPSELL_STRIP, strip_label);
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
    tracing::info!("intimacy[club]: queued native VIP booth upsell modal (+${bonus_usd}, strip='{strip_label}')");
}

/// Queues opening the native 3-choice modal to manage Lucia's own Fappages escort listing tier.
pub fn open_lucia_listing_modal(status_summary: &str) {
    if is_modal_open() {
        return;
    }
    let body = format!(
        "Current status: {status_summary}. Choose your Fappages incall rates or pause incoming requests:"
    );
    set_localized_label(TXT_LUCIA_LISTING_BODY, &body);
    queue_vise_page(
        MODAL_KIND_LUCIA_LISTING,
        "FAPPAGES — MY ESCORT LISTING",
        &body,
        [
            "Go Online — Standard Rates ($250-$450)",
            "Go Online — VIP Rates ($400-$750)",
            "Pause My Listing (Offline)",
        ],
    );
    tracing::info!("intimacy/fappages: queued native Lucia listing modal ({status_summary})");
}

/// Queues opening the native 3-choice modal when Lucia interacts with an apartment Couch/Chair
/// alongside a paying incall client (Private Lap Dance vs Full VIP Session).
pub fn open_incall_couch_modal(client_name: &str, rate_usd: u32, already_paid_base: bool, upsell_usd: u32) {
    if is_modal_open() {
        return;
    }
    let title = bbc_mods::i18n::translate_owned(client_name).to_uppercase();
    let title = std::ffi::CString::new(title).expect("native prompt title must not contain NUL bytes");
    bbc_mods::pause_entries::set_label(TXT_INCALL_COUCH_TITLE, Some(Box::leak(title.into_boxed_c_str())));
    let body = format!(
        "{client_name} is ready on your couch. Give him a private lap dance or jump straight into a full VIP session:"
    );
    set_localized_label(TXT_INCALL_COUCH_BODY, &body);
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
    set_localized_label(TXT_INCALL_COUCH_LAP, &lap_str);
    set_localized_label(TXT_INCALL_COUCH_VIP, &vip_str);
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

/// Queues opening the native 3-choice modal when Lucia interacts with a paying incall client on
/// foot in any apartment/house (Private Twerk & Strip Show vs Full VIP VISF Session — works with
/// or without a stripper pole!).
pub fn open_incall_standing_modal(client_name: &str, rate_usd: u32, already_paid_base: bool, upsell_usd: u32) {
    if is_modal_open() {
        return;
    }
    let title = bbc_mods::i18n::translate_owned(client_name).to_uppercase();
    let title = std::ffi::CString::new(title).expect("native prompt title must not contain NUL bytes");
    bbc_mods::pause_entries::set_label(TXT_INCALL_STAND_TITLE, Some(Box::leak(title.into_boxed_c_str())));
    let body = format!(
        "{client_name} is ready for a private show at your place. Twerk & strip for cash tips, or start a full VIP session:"
    );
    set_localized_label(TXT_INCALL_STAND_BODY, &body);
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
    set_localized_label(TXT_INCALL_STAND_DANCE, &dance_str);
    set_localized_label(TXT_INCALL_STAND_VIP, &vip_str);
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

/// Queues opening the game's native Modal Choice Dialog for Mandy's safehouse hangout (`from_mission = false`).
pub fn open_crib_choice_modal() {
    if is_modal_open() {
        return;
    }
    queue_vise_page(
        MODAL_KIND_CRIB,
        "MANDY",
        "Mandy leans in close at your place. How do you want to spend time with her?",
        ["Have Sex (Her Bikini)", "Have Sex (Completely Nude)", "Not Now"],
    );
    tracing::info!("intimacy: queued native in-game crib hangout modal choice dialog");
}

/// Called by `undress.rs` on the script thread right after `post_modal_dialog_locked` returns.
pub(crate) fn on_modal_posted(handle: u32) {
    MODAL_PENDING_OPEN.store(false, Ordering::Release);
    MODAL_NATIVE_PENDING.store(false, Ordering::Release);
    if handle != 0 {
        MODAL_HANDLE.store(handle, Ordering::Release);
        tracing::info!("intimacy: native in-game modal choice dialog opened (handle={handle})");
        if MODAL_FROM_MISSION.load(Ordering::Acquire) {
            crate::mandy_sink::acquire_modal_pause_token();
        }
    } else {
        // Unwind an armed bed/companion choice through the regular cancel path.
        if matches!(MODAL_KIND.load(Ordering::Acquire), MODAL_KIND_GUESTS | MODAL_KIND_CRIB) {
            PENDING_CHOICE.store(CHOICE_DECLINE, Ordering::Release);
        }
        tracing::warn!("intimacy: post_modal_dialog_locked returned 0 (feed manager not ready)");
    }
    MODAL_PENDING_OPEN.store(false, Ordering::Release);
}

/// Queues dismissing our native modal dialog cleanly if it is open and releases any Phase A pause token.
pub fn dismiss_kitchen_choice_modal() {
    MODAL_PENDING_OPEN.store(false, Ordering::Release);
    MODAL_NATIVE_PENDING.store(false, Ordering::Release);
    crate::mandy_sink::release_modal_pause_token();
    if crate::vise_bridge::group_busy() {
        crate::vise_bridge::request_close_group();
        return;
    }
    if crate::vise_bridge::page_busy() {
        crate::vise_bridge::request_close_page();
        return;
    }
    let handle = MODAL_HANDLE.swap(0, Ordering::AcqRel);
    if handle != 0 {
        crate::undress::request_dismiss_modal(handle);
        tracing::info!("intimacy: queued dismiss for native modal (handle={handle})");
    }
}

/// Takes any completed player choice from the native modal dialog: `(choice, from_mission)`.
/// Only consumes Mission/Crib choices (leaves StreetEscort, Flirt & StripClub choices for their own consumers).
pub fn take_choice() -> Option<(KitchenChoice, bool, Option<crate::bootycall::GuestSelection>)> {
    let kind = MODAL_KIND.load(Ordering::Acquire);
    if kind != MODAL_KIND_CRIB && kind != MODAL_KIND_MISSION {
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
    let raw = PENDING_CHOICE.swap(CHOICE_NONE, Ordering::AcqRel);
    match raw {
        CHOICE_BIKINI => Some(KitchenChoice::Bikini),
        CHOICE_NUDE => Some(KitchenChoice::Nude),
        CHOICE_DECLINE => Some(KitchenChoice::Decline),
        _ => None,
    }
}

/// Cancel only the dialog this interaction owns, including any undelivered choice.
pub(super) fn cancel_offer_modal(street: bool) {
    let expected = if street { MODAL_KIND_STREET } else { MODAL_KIND_FLIRT };
    if MODAL_KIND.load(Ordering::Acquire) == expected {
        dismiss_kitchen_choice_modal();
        PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
    }
}

pub(crate) fn take_phone_action(action: PhoneAction) -> Option<KitchenChoice> {
    if PENDING_CHOICE.load(Ordering::Acquire) == CHOICE_WAITING {
        return None;
    }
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

/// Detour of `UIEventBus::Dispatch(bus, uiEvent*)` (`0x14224CD60`).
/// Intercepts `UI_EVENT_CHANNEL_FEED` (`channel == 0`) button events ONLY while our native kitchen
/// choice modal is open, records the chosen option, dismisses the modal cleanly, and swallows the
/// event so no vanilla feed handler reacts to our custom modal.
pub extern "system" fn hook_ui_event_dispatch(bus: usize, event: usize) {
    if MODAL_KIND.load(Ordering::Acquire) == MODAL_KIND_MISSION
        && is_modal_open()
        && is_valid_ptr(event)
    {
        let channel = unsafe { rd::<u32>(event + 0x08) }.unwrap_or(u32::MAX);
        if channel == UI_CHANNEL_FEED {
            let data = unsafe { rd::<usize>(event + 0x18) }.unwrap_or(0);
            if is_valid_ptr(data) {
                let hash = unsafe { rd::<u32>(data + 0x08) }.unwrap_or(0);
                if let Some(choice) = map_feed_event_hash(hash) {
                    let code = match choice {
                        KitchenChoice::Bikini => CHOICE_BIKINI,
                        KitchenChoice::Nude => CHOICE_NUDE,
                        KitchenChoice::Decline => CHOICE_DECLINE,
                    };
                    PENDING_CHOICE.store(code, Ordering::Release);
                    dismiss_kitchen_choice_modal();
                    tracing::info!("intimacy: native modal choice received -> {choice:?} (hash={hash:#010x})");
                    return;
                }
            }
        }
    }

    let orig_addr = ORIG_UI_EVENT_DISPATCH.load(Ordering::Acquire);
    if orig_addr != 0 {
        let orig: extern "system" fn(usize, usize) = unsafe { std::mem::transmute(orig_addr) };
        orig(bus, event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_native_feed_event_hashes() {
        assert_eq!(map_feed_event_hash(HASH_FEED_ACCEPT), Some(KitchenChoice::Bikini));
        assert_eq!(map_feed_event_hash(HASH_FEED_OPTION), Some(KitchenChoice::Nude));
        assert_eq!(map_feed_event_hash(HASH_FEED_BACK), Some(KitchenChoice::Decline));
        assert_eq!(map_feed_event_hash(0xDEAD_BEEF), None);
    }

    #[test]
    fn maps_vise_page_slots_to_accept_cancel_option() {
        assert_eq!(page_choice_code(1), CHOICE_BIKINI);
        assert_eq!(page_choice_code(2), CHOICE_DECLINE);
        assert_eq!(page_choice_code(3), CHOICE_NUDE);
    }

    #[test]
    fn phone_action_choices_are_delivered_only_to_their_owner() {
        MODAL_KIND.store(PhoneAction::Fappages.kind(), Ordering::Release);
        PENDING_CHOICE.store(CHOICE_WAITING, Ordering::Release);
        assert_eq!(take_phone_action(PhoneAction::Fappages), None);
        publish_page_choice(page_choice_code(1));
        assert!(is_modal_open());
        assert_eq!(take_phone_action(PhoneAction::Pester), None);
        assert_eq!(
            take_phone_action(PhoneAction::Fappages),
            Some(KitchenChoice::Bikini)
        );
        assert_eq!(take_phone_action(PhoneAction::Fappages), None);
        MODAL_KIND.store(PhoneAction::Pester.kind(), Ordering::Release);
        PENDING_CHOICE.store(page_choice_code(2), Ordering::Release);
        assert_eq!(
            take_phone_action(PhoneAction::Pester),
            Some(KitchenChoice::Decline)
        );
        PENDING_CHOICE.store(CHOICE_NONE, Ordering::Release);
        publish_page_choice(page_choice_code(1));
        assert_eq!(take_phone_action(PhoneAction::Pester), None);
        MODAL_KIND.store(MODAL_KIND_CRIB, Ordering::Release);
    }

    #[test]
    fn maps_vise_group_slots_in_action_order() {
        assert_eq!(group_choice_code(1), CHOICE_BIKINI);
        assert_eq!(group_choice_code(2), CHOICE_NUDE);
        assert_eq!(group_choice_code(3), CHOICE_DECLINE);
        assert_eq!(group_choice_code(4), CHOICE_NONE);
    }

    #[test]
    fn incall_modal_labels_and_dynamic_prompts_are_translated() {
        for source in [
            "FAPPAGES",
            "FAPPAGES — MY ESCORT LISTING",
            "Manage your Lucia incall listing on Fappages. Clients will message you for private apartment pole shows, couch lap dances, and full VIP sessions.",
            "Go Online — Standard Rates ($250-$450)",
            "Go Online — VIP Rates ($400-$750)",
            "Pause My Listing (Offline)",
            "APARTMENT CLIENT",
        ] {
            assert_ne!(
                bbc_mods::i18n::translate_for("zh-CN", source),
                source,
                "untranslated modal label: {source}"
            );
        }

        for source in [
            "Current status: ONLINE — Standard Rates ($250-$450). Choose your Fappages incall rates or pause incoming requests:",
            "Mateo is ready on your couch. Give him a private lap dance or jump straight into a full VIP session:",
            "Give Private Lap Dance (+$300)",
            "Full VIP Session — VISF (+$250 Upsell)",
            "Mateo is ready for a private show at your place. Twerk & strip for cash tips, or start a full VIP session:",
            "Private Twerk & Strip Show (+$300 + Tips)",
        ] {
            assert_ne!(
                bbc_mods::i18n::translate_owned_for("zh-CN", source),
                source,
                "untranslated dynamic prompt: {source}"
            );
        }
    }
}
