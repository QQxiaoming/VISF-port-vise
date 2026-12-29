//! VISE-required Game UI ABI bridge.
//!
//! VISF requires the VISE Game UI bridge and its required surfaces.

use std::ffi::{CStr, CString, c_void};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU16, AtomicU32, AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};

use crate::input::action_map::{SceneAction, SceneActionMap};

// Game UI is an append-only v1 table. New APIs are capability-gated by table `size`
// and field presence, while VISE_CORE_HOST ABI is versioned separately (VISF requires 1.11).
const VISE_GAMEUI_API_VERSION: u32 = 1;
const VISE_OK: i32 = 0;
const VISE_ERR_NOT_SUPPORTED: i32 = 3;
const VISE_NOTICE_TIP: i32 = 0;
const VISE_NOTICE_TOAST: i32 = 1;
// Three-choice dialogs use VISE's standard interaction group (`group_show` + `group_close`),
// which renders the title's own native A/X/Y/B prompt rows (non-full-screen, keycaps/icons drawn
// by the game itself — no white screen, no full-screen art, no self-drawn overlay). While the
// dialog owns the context keys, the VISE plugin plays the title's native `HUD_PauseMenu`
// AnimPostFX so the world behind those prompt rows is blurred and darkened; because that is a
// world post-effect, the game's UI (including the A/X/Y/B prompts) stays crisp and unobstructed.
// Answer capture is done by VISF's own per-frame keyboard/gamepad latch (`sample_choice_input`), bypassing
// `group_poll`'s `_UI_PROMPT_IS_JUST_PRESSED` chain that LARP/VODKA M&K hooks don't feed.
// VISE has no cross-plugin exclusivity for the shared `INPUT_CONTEXT_A/X/Y/B` actions, so VISF
// enforces its own: from the moment a choice is queued, all VISF `prompt_show_for` prompts on
// those actions are hidden, `group_show` waits until `vise_prompts_clear()`, and a short release
// grace keeps them hidden after close. `prompt_stack_snapshot` reports (read-only) any prompt
// from the game or another plugin that is still registered.
// ABI offsets mirror `core/include/vise/game_ui.hpp::vise_gameui_api_v1`.
const OFFSET_GROUP_SHOW: usize = 88;
const OFFSET_GROUP_CLOSE: usize = 104;
const MIN_GROUP_API_SIZE: u32 = 112;
const API_BUFFER_WORDS: usize = 512;
const OFFSET_PROMPT_PRESSED: usize = 72;
const OFFSET_PROMPT_HIDE: usize = 80;
const OFFSET_PROMPT_SHOW_FOR: usize = 688;
const MIN_PROMPT_API_SIZE: u32 = 704;
const OFFSET_PROMPT_SHOWN: usize = 696;
const OFFSET_PROMPT_STACK_SNAPSHOT: usize = 744;
const MIN_PROMPT_STACK_API_SIZE: u32 = 752;
const OFFSET_PHONE_APP_ADD: usize = 144;
const OFFSET_PHONE_APP_REMOVE: usize = 152;
const OFFSET_PHONE_APP_POLL: usize = 384;
const MIN_PHONE_APP_API_SIZE: u32 = 392;
const OFFSET_PHONE_APP_ADD_CLONE: usize = 400;
const OFFSET_PHONE_SELECT_WATCH: usize = 728;
const OFFSET_PHONE_SELECT_POLL: usize = 736;
const MIN_LISTING_SETTINGS_API_SIZE: u32 = 744;
const OFFSET_PHONE_CONTACT_CALLABLE_ADD: usize = 648;
const OFFSET_PHONE_CONTACT_CALLABLE_REMOVE: usize = 656;
const OFFSET_PHONE_CONTACT_CALLABLE_POLL: usize = 672;
const MIN_PHONE_CONTACT_API_SIZE: u32 = 680;
const OFFSET_PHONE_SCREEN_STATE: usize = 632;
const MIN_PHONE_SCREEN_STATE_API_SIZE: u32 = 640;
const OFFSET_PHONE_GRID_SNAPSHOT: usize = 600;
const MIN_PHONE_GRID_SNAPSHOT_API_SIZE: u32 = 608;
const OFFSET_PHONE_OPEN_APP: usize = 576;
const MIN_PHONE_OPEN_APP_API_SIZE: u32 = 584;
const OFFSET_PICTURE_RGBA: usize = 592;
const MIN_PICTURE_RGBA_API_SIZE: u32 = 600;
const OFFSET_TEXT_CLEAR: usize = 624;
const OFFSET_TEXT_OVERRIDE: usize = 720;
const MIN_TEXT_OVERRIDE_API_SIZE: u32 = 728;
// VISE v1.2.0 append-only additions (offsets mirror core/include/vise/game_ui.hpp::vise_gameui_api_v1).
const OFFSET_NEED_TEXT: usize = 776;
const OFFSET_SETTINGS_PAGE_CREATE: usize = 792;
const OFFSET_SETTINGS_PAGE_DESTROY: usize = 800;
const OFFSET_SETTINGS_PAGE_TAB_ADD: usize = 808;
const OFFSET_SETTINGS_PAGE_SECTION_ADD: usize = 816;
const OFFSET_SETTINGS_PAGE_ROW_ADD: usize = 824;
const OFFSET_SETTINGS_PAGE_ROW_POLL: usize = 856;
const OFFSET_SETTINGS_PAGE_OPEN: usize = 864;
const MIN_SETTINGS_PAGE_API_SIZE: u32 = 872; // through settings_page_open (864 + 8)
const CONTROL_CONTEXT_A: u32 = 0x5181_713D; // INPUT_CONTEXT_A
const CONTROL_CONTEXT_X: u32 = 0xE3BF_959B; // INPUT_CONTEXT_X
const CONTROL_CONTEXT_Y: u32 = 0xD51B_784F; // INPUT_CONTEXT_Y
const CONTROL_CONTEXT_B: u32 = 0x3B24_C470; // INPUT_CONTEXT_B
const CONTROL_CELLPHONE_SELECT: u32 = 0xDC26_4018;
const CONTROL_TARGETED_PERSON: u32 = CONTROL_CONTEXT_Y;
const CONTROL_OUTFIT_CYCLE: u32 = CONTROL_CONTEXT_A;
const VISE_ERR_UNAVAILABLE: i32 = 7;
const VISE_ERR_NOT_FOUND: i32 = 6;

/// `prompt_hide` / `group_close` only settle the handle on OK or NOT_FOUND.
/// Transient failures (UNAVAILABLE / INTERNAL) must keep the ID for a later retry,
/// otherwise the shared VISE pool leaks a live prompt and VISF loses track of it.
fn vise_hide_settled(status: i32) -> bool {
    status == VISE_OK || status == VISE_ERR_NOT_FOUND
}

type GetGameUiApi = unsafe extern "C" fn(*mut c_void, u32) -> i32;
type NoticeShow = unsafe extern "C" fn(
    *mut c_void,
    i32,
    *const i8,
    *const i8,
    u64,
    f32,
    *const *const i8,
    u32,
    *mut u32,
) -> i32;
type NoticeCancel = unsafe extern "C" fn(*mut c_void, u32) -> i32;
type GroupShow =
    unsafe extern "C" fn(*mut c_void, *const i8, *const *const i8, u32, *mut u32) -> i32;
type GroupClose = unsafe extern "C" fn(*mut c_void, u32) -> i32;
#[derive(Clone, Copy)]
struct GroupApi {
    ctx: *mut c_void,
    show: GroupShow,
    close: GroupClose,
    stack_snapshot: Option<PromptStackSnapshot>,
}
type PromptPressed = unsafe extern "C" fn(*mut c_void, u32, *mut i32) -> i32;
type PromptHide = unsafe extern "C" fn(*mut c_void, u32) -> i32;
type PromptShowFor = unsafe extern "C" fn(*mut c_void, *const i8, u32, *mut u32) -> i32;
type PromptShown = unsafe extern "C" fn(*mut c_void, u32, *mut i32) -> i32;
type PromptStackSnapshot = unsafe extern "C" fn(*mut c_void, u32, *mut PromptStack) -> i32;
type PhoneScreenStateFn = unsafe extern "C" fn(*mut c_void, *mut PhoneScreenState) -> i32;
type PhoneGridSnapshotFn = unsafe extern "C" fn(*mut c_void, *mut PhoneGrid) -> i32;
type PhoneOpenApp = unsafe extern "C" fn(*mut c_void, u32, *const i8) -> i32;
#[repr(C)]
#[derive(Clone, Copy)]
struct PromptStack {
    size: u32,
    count: u32,
    truncated: u32,
    reserved: u32,
    hashes: [u32; 16],
}
#[repr(C)]
struct PhoneScreenState {
    size: u32,
    home_active: u32,
    home_fill_active: u32,
    native_overlay_busy: u32,
    focused_app_id: u32,
    focused_app_kind: u32,
    focused_tile_id: u32,
    focused_slot: i32,
    home_fill_generation: u64,
    home_clear_generation: u64,
    home_change_generation: u64,
    overlay_token: u32,
    reserved: u32,
    overlay_label: [u8; 64],
}
impl PhoneScreenState {
    fn new() -> Self {
        Self {
            size: std::mem::size_of::<Self>() as u32,
            home_active: 0,
            home_fill_active: 0,
            native_overlay_busy: 0,
            focused_app_id: 0,
            focused_app_kind: 0,
            focused_tile_id: 0,
            focused_slot: -1,
            home_fill_generation: 0,
            home_clear_generation: 0,
            home_change_generation: 0,
            overlay_token: 0,
            reserved: 0,
            overlay_label: [0; 64],
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct PhoneTile {
    app_id: u32,
    label_hash: u32,
    icon_key: u64,
    enabled: u32,
    notification_visible: u32,
}
#[repr(C)]
struct PhoneGrid {
    size: u32,
    count: u32,
    list_changes: u32,
    focused_index: i32,
    inputs_enabled: u32,
    reserved: u32,
    tiles: [PhoneTile; 64],
}
type PhoneAppAdd = unsafe extern "C" fn(*mut c_void, *const i8, *const i8, u64, *mut u32) -> i32;
type PhoneAppRemove = unsafe extern "C" fn(*mut c_void, u32) -> i32;
type PhoneAppPoll = unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32;
type PhoneAppAddClone =
    unsafe extern "C" fn(*mut c_void, *const i8, *const i8, u64, u32, *mut u32) -> i32;
type PhoneSelectWatch = unsafe extern "C" fn(*mut c_void, u32, i32) -> i32;
type PhoneSelectPoll = unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32;
type PhoneContactCallableAdd =
    unsafe extern "C" fn(*mut c_void, u32, *const i8, *const PhoneContactOpts, *mut u32) -> i32;
type PhoneContactCallableRemove = unsafe extern "C" fn(*mut c_void, u32) -> i32;
type PhoneContactCallablePoll =
    unsafe extern "C" fn(*mut c_void, u32, *mut PhoneContactEvent) -> i32;
type PictureRgba =
    unsafe extern "C" fn(*mut c_void, *const i8, u32, u32, *const u8, usize, *mut u64) -> i32;
type TextOverride = unsafe extern "C" fn(*mut c_void, u32, *const i8) -> i32;
type TextClear = unsafe extern "C" fn(*mut c_void, u32) -> i32;
type NeedText = unsafe extern "C" fn(*mut c_void, *const i8, usize) -> i32;
type SettingsPageCreate = unsafe extern "C" fn(*mut c_void, *const i8, *mut u32) -> i32;
type SettingsPageDestroy = unsafe extern "C" fn(*mut c_void, u32) -> i32;
type SettingsPageTabAdd = unsafe extern "C" fn(*mut c_void, u32, *const i8, *mut u32) -> i32;
type SettingsPageSectionAdd = unsafe extern "C" fn(*mut c_void, u32, *const i8, *mut u32) -> i32;
type SettingsPageRowAdd =
    unsafe extern "C" fn(*mut c_void, u32, *const SettingsRowDesc, *mut u32) -> i32;
type SettingsPageRowPoll =
    unsafe extern "C" fn(*mut c_void, u32, *mut i32, *mut f32, *mut i32) -> i32;
type SettingsPageOpen = unsafe extern "C" fn(*mut c_void, u32) -> i32;

const VISE_SETTINGS_ROW_BOOL: u32 = 0;
const VISE_SETTINGS_ROW_INT: u32 = 1;
const VISE_SETTINGS_ROW_LIST: u32 = 3;

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct SettingsRowDesc {
    pub size: u32,
    pub kind: u32,
    pub label: *const i8,
    pub help: *const i8,
    pub int_value: i32,
    pub int_min: i32,
    pub int_max: i32,
    pub int_step: i32,
    pub int_default: i32,
    pub float_value: f32,
    pub float_min: f32,
    pub float_max: f32,
    pub float_step: f32,
    pub float_default: f32,
    pub options: *const *const i8,
    pub option_count: u32,
    pub flags: u32,
}

impl Default for SettingsRowDesc {
    fn default() -> Self {
        Self {
            size: std::mem::size_of::<Self>() as u32,
            kind: VISE_SETTINGS_ROW_BOOL,
            label: std::ptr::null(),
            help: std::ptr::null(),
            int_value: 0,
            int_min: 0,
            int_max: 0,
            int_step: 1,
            int_default: 0,
            float_value: 0.0,
            float_min: 0.0,
            float_max: 0.0,
            float_step: 0.1,
            float_default: 0.0,
            options: std::ptr::null(),
            option_count: 0,
            flags: 0,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct SettingsPagesApi {
    ctx: usize,
    create: SettingsPageCreate,
    destroy: SettingsPageDestroy,
    tab_add: SettingsPageTabAdd,
    section_add: SettingsPageSectionAdd,
    row_add: SettingsPageRowAdd,
    row_poll: SettingsPageRowPoll,
    open: SettingsPageOpen,
}

impl SettingsPagesApi {
    pub(crate) fn create(&self, title: &CStr) -> Option<u32> {
        let mut page_id = 0;
        let status =
            unsafe { (self.create)(self.ctx as *mut c_void, title.as_ptr(), &mut page_id) };
        (status == VISE_OK && page_id != 0).then_some(page_id)
    }
    pub(crate) fn destroy(&self, page_id: u32) -> i32 {
        unsafe { (self.destroy)(self.ctx as *mut c_void, page_id) }
    }
    pub(crate) fn tab_add(&self, page_id: u32, label: &CStr) -> Option<u32> {
        let mut tab_id = 0;
        let status = unsafe {
            (self.tab_add)(
                self.ctx as *mut c_void,
                page_id,
                label.as_ptr(),
                &mut tab_id,
            )
        };
        (status == VISE_OK && tab_id != 0).then_some(tab_id)
    }
    pub(crate) fn section_add(&self, tab_id: u32, label: &CStr) -> Option<u32> {
        let mut section_id = 0;
        let status = unsafe {
            (self.section_add)(
                self.ctx as *mut c_void,
                tab_id,
                label.as_ptr(),
                &mut section_id,
            )
        };
        (status == VISE_OK && section_id != 0).then_some(section_id)
    }
    pub(crate) fn row_add(&self, section_id: u32, desc: &SettingsRowDesc) -> Option<u32> {
        let mut row_id = 0;
        let status =
            unsafe { (self.row_add)(self.ctx as *mut c_void, section_id, desc, &mut row_id) };
        (status == VISE_OK && row_id != 0).then_some(row_id)
    }
    /// Returns `(int_value, changed)` when the row's value changed since the last poll.
    pub(crate) fn row_poll(&self, row_id: u32) -> Option<(i32, bool)> {
        let mut int_value = 0;
        let mut float_value = 0.0;
        let mut changed = 0;
        let status = unsafe {
            (self.row_poll)(
                self.ctx as *mut c_void,
                row_id,
                &mut int_value,
                &mut float_value,
                &mut changed,
            )
        };
        (status == VISE_OK).then_some((int_value, changed != 0))
    }
    /// Shows this page inside the game's own Settings screen. Must be called while
    /// the Pause Menu is open (typically from a `register_pause_entry` select callback).
    pub(crate) fn open(&self, page_id: u32) -> bool {
        let status = unsafe { (self.open)(self.ctx as *mut c_void, page_id) };
        status == VISE_OK
    }
}

pub(crate) fn bool_row(label: &CStr, help: &CStr, value: bool) -> SettingsRowDesc {
    SettingsRowDesc {
        kind: VISE_SETTINGS_ROW_BOOL,
        label: label.as_ptr(),
        help: help.as_ptr(),
        int_value: i32::from(value),
        int_default: i32::from(value),
        ..Default::default()
    }
}

pub(crate) fn int_row(
    label: &CStr,
    help: &CStr,
    value: i32,
    min: i32,
    max: i32,
    step: i32,
) -> SettingsRowDesc {
    SettingsRowDesc {
        kind: VISE_SETTINGS_ROW_INT,
        label: label.as_ptr(),
        help: help.as_ptr(),
        int_value: value,
        int_min: min,
        int_max: max,
        int_step: step.max(1),
        int_default: value,
        ..Default::default()
    }
}

pub(crate) fn list_row(
    label: &CStr,
    help: &CStr,
    value: usize,
    options: &[*const i8],
) -> SettingsRowDesc {
    SettingsRowDesc {
        kind: VISE_SETTINGS_ROW_LIST,
        label: label.as_ptr(),
        help: help.as_ptr(),
        int_value: value.min(options.len().saturating_sub(1)) as i32,
        int_default: value.min(options.len().saturating_sub(1)) as i32,
        options: options.as_ptr(),
        option_count: options.len() as u32,
        ..Default::default()
    }
}

#[derive(Clone, Copy)]
struct ListingSettingsApi {
    add_clone: PhoneAppAddClone,
    select_watch: PhoneSelectWatch,
    select_poll: PhoneSelectPoll,
}

#[derive(Clone, Copy)]
struct ListingSettingsControl {
    ctx: usize,
    native: ListingSettingsApi,
    text_override: TextOverride,
    text_clear: TextClear,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct GameUiPrefix {
    size: u32,
    version: u32,
    available: u32,
    reserved: u32,
    ctx: *mut c_void,
    status: usize,
    notice_show: Option<NoticeShow>,
    notice_cancel: Option<NoticeCancel>,
}

#[derive(Clone, Copy)]
struct GameUiBridge {
    ctx: usize,
    notice_show: NoticeShow,
    notice_cancel: Option<NoticeCancel>,
    group_show: GroupShow,
    group_close: GroupClose,
    prompt_show_for: PromptShowFor,
    prompt_pressed: PromptPressed,
    prompt_hide: PromptHide,
    prompt_shown: Option<PromptShown>,
    prompt_stack_snapshot: Option<PromptStackSnapshot>,
    phone_screen_state: Option<PhoneScreenStateFn>,
    phone_grid_snapshot: Option<PhoneGridSnapshotFn>,
    phone_open_app: Option<PhoneOpenApp>,
    listing_settings: Option<ListingSettingsApi>,
    phone_app_add: PhoneAppAdd,
    phone_app_remove: PhoneAppRemove,
    phone_app_poll: PhoneAppPoll,
    phone_contact_add: PhoneContactCallableAdd,
    phone_contact_remove: PhoneContactCallableRemove,
    phone_contact_poll: PhoneContactCallablePoll,
    picture_rgba: PictureRgba,
    text_override: TextOverride,
    text_clear: TextClear,
    need_text: Option<NeedText>,
    settings_pages: Option<SettingsPagesApi>,
}

static BRIDGE: OnceLock<Mutex<Option<GameUiBridge>>> = OnceLock::new();
static PHONE_PROMPT: Mutex<PhonePromptState> = Mutex::new(PhonePromptState {
    id: 0,
    label: String::new(),
    desired: String::new(),
    dirty: false,
});
static PHONE_PROMPT_TRIGGERED: AtomicBool = AtomicBool::new(false);
static PHONE_PROMPT_DIAG_AT: AtomicU64 = AtomicU64::new(0);
static PHONE_PROMPT_POLL_COUNT: AtomicU64 = AtomicU64::new(0);
static PHONE_PROMPT_FRAME_COUNT: AtomicU64 = AtomicU64::new(0);
static PHONE_PROMPT_ELIGIBLE_COUNT: AtomicU64 = AtomicU64::new(0);
static PHONE_PROMPT_FRAME_FLAGS: AtomicU32 = AtomicU32::new(0);
static LISTING_DIAG_UNTIL_MS: AtomicU64 = AtomicU64::new(0);
static LISTING_DIAG_NEXT_SAMPLE_MS: AtomicU64 = AtomicU64::new(0);
static LISTING_DIAG_LAST_LOG_MS: AtomicU64 = AtomicU64::new(0);
static LISTING_DIAG_LAST_GENERATION: AtomicU64 = AtomicU64::new(u64::MAX);
static LISTING_SETTINGS: Mutex<ListingSettingsState> = Mutex::new(ListingSettingsState::new());
static LISTING_SETTINGS_UNSUPPORTED_LOGGED: AtomicBool = AtomicBool::new(false);
static TARGETED_PROMPT: Mutex<PhonePromptState> = Mutex::new(PhonePromptState {
    id: 0,
    label: String::new(),
    desired: String::new(),
    dirty: false,
});
static TARGETED_PROMPT_TRIGGERED: AtomicBool = AtomicBool::new(false);
static TARGETED_PROMPT_ACTIVE: AtomicBool = AtomicBool::new(false);
static TARGETED_PROMPT_ACTION: AtomicU32 = AtomicU32::new(CONTROL_TARGETED_PERSON);
const MANAGED_PROMPT_COUNT: usize = 9;
static MANAGED_PROMPTS: LazyLock<Mutex<Vec<ManagedPromptState>>> = LazyLock::new(|| {
    Mutex::new(
        (0..MANAGED_PROMPT_COUNT)
            .map(|_| ManagedPromptState::empty())
            .collect(),
    )
});
static MANAGED_PROMPT_ACTIVE: AtomicU16 = AtomicU16::new(0);
static MANAGED_PROMPT_TRIGGERED: AtomicU16 = AtomicU16::new(0);
static MANAGED_PROMPT_DIRTY: AtomicU16 = AtomicU16::new(0);
// Scene actions use the same native prompt manager and standard A/X/Y/B context buttons as
// the title's own prompts. They are visible only while a scene is active and the game is not
// paused/modal, and are hidden whenever a choice dialog owns the context keys.
const SCENE_PROMPT_COUNT: usize = 3;
static SCENE_PROMPTS: LazyLock<Mutex<Vec<ScenePromptState>>> = LazyLock::new(|| {
    Mutex::new(
        (0..SCENE_PROMPT_COUNT)
            .map(|_| ScenePromptState::empty())
            .collect(),
    )
});
static SCENE_PROMPTS_DESIRED: AtomicBool = AtomicBool::new(false);
static SCENE_PROMPT_MODE: AtomicU8 = AtomicU8::new(ScenePromptMode::Normal as u8);
static SCENE_PROMPT_TRIGGERED: AtomicU8 = AtomicU8::new(0);
static SCENE_PROMPT_INPUT_ARMED: AtomicBool = AtomicBool::new(false);
static SCENE_PROMPT_PREV_HELD: AtomicU8 = AtomicU8::new(0);
static SCENE_PROMPT_BLOCKED: AtomicU8 = AtomicU8::new(0);
static SCENE_PROMPT_LOG_AT_MS: AtomicU64 = AtomicU64::new(0);
// Throttled diagnostics for scene prompt visibility arbitration: why the pump was inactive,
// a 5s heartbeat proving the VISE script pump is still running, and the last inactive reason.
static SCENE_PROMPT_DIAG_AT_MS: AtomicU64 = AtomicU64::new(0);
static SCENE_PROMPT_HEARTBEAT_AT_MS: AtomicU64 = AtomicU64::new(0);
static LAST_SCENE_PROMPT_INACTIVE_REASON: AtomicU32 = AtomicU32::new(0);

fn scene_prompt_diag_due(at: &AtomicU64, now: u64, interval_ms: u64) -> bool {
    let prev = at.load(Ordering::Relaxed);
    if now < prev {
        return false;
    }
    at.compare_exchange(
        prev,
        now.saturating_add(interval_ms),
        Ordering::AcqRel,
        Ordering::Relaxed,
    )
    .is_ok()
}

fn scene_prompt_shown_mask() -> u8 {
    SCENE_PROMPTS
        .lock()
        .map(|prompts| {
            let mut mask = 0u8;
            for (index, state) in prompts.iter().enumerate() {
                if state.id != 0 {
                    mask |= 1u8 << index;
                }
            }
            mask
        })
        .unwrap_or(0)
}

/// Asks the game prompt manager which of our registered scene prompt IDs are still valid, and
/// snapshots the native prompt stack. Distinguishes "our Y prompt was dropped/replaced" from
/// "the prompt is registered but its keycap is not drawn".
fn scene_prompt_game_observation(api: &GameUiBridge) -> (u8, PromptStack) {
    let mut valid_mask = 0u8;
    if let Ok(prompts) = SCENE_PROMPTS.lock() {
        for (index, state) in prompts.iter().enumerate() {
            if state.id == 0 {
                continue;
            }
            let mut valid = 0i32;
            let status = api
                .prompt_shown
                .map(|shown| unsafe { shown(api.ctx as *mut c_void, state.id, &mut valid) });
            if status == Some(VISE_OK) && valid != 0 {
                valid_mask |= 1u8 << index;
            }
        }
    }
    let mut stack = PromptStack {
        size: std::mem::size_of::<PromptStack>() as u32,
        count: 0,
        truncated: 0,
        reserved: 0,
        hashes: [0; 16],
    };
    if let Some(snapshot) = api.prompt_stack_snapshot {
        let _ = unsafe { snapshot(api.ctx as *mut c_void, 1000, &mut stack) };
    }
    (valid_mask, stack)
}

fn format_prompt_stack(stack: &PromptStack) -> String {
    let count = (stack.count as usize).min(stack.hashes.len());
    let mut out = String::new();
    for (i, hash) in stack.hashes[..count].iter().enumerate() {
        if i != 0 {
            out.push_str(", ");
        }
        out.push_str(&format!("{hash:08x}"));
    }
    out
}
static CHOICE_STATE: LazyLock<Mutex<ChoiceState>> =
    LazyLock::new(|| Mutex::new(ChoiceState::new()));
static CHOICE_CLOSE_PENDING: AtomicBool = AtomicBool::new(false);
static CHOICE_SELECTED_SLOT: AtomicU8 = AtomicU8::new(0);
// The group id whose "keys held at open" snapshot has been taken, and the bitmask
// of slots that must be released before they can confirm a choice.
static CHOICE_INPUT_ARM_GROUP: AtomicU32 = AtomicU32::new(0);
static CHOICE_INPUT_BLOCKED: AtomicU32 = AtomicU32::new(0);
// While a choice owns INPUT_CONTEXT_A/X/Y/B, every VISF prompt that uses those same context
// actions must be hidden. The hold extends a short grace period past close so the key that
// confirmed the choice cannot immediately re-trigger a freshly restored prompt.
const CHOICE_RELEASE_GRACE_MS: u64 = 350;
static CHOICE_RELEASE_UNTIL_MS: AtomicU64 = AtomicU64::new(0);
static CHOICE_CLEAR_LOG_AT: AtomicU64 = AtomicU64::new(0);
// VISE `group_show` binds choices 1..4 to INPUT_CONTEXT_A / X / Y / B, matching VISF's native
// `gamepad::BTN_*` slots and the `bindings.ini` keycaps for those buttons.
const CHOICE_PAD_BUTTONS: [u32; 4] = [
    crate::input::gamepad::BTN_A,
    crate::input::gamepad::BTN_X,
    crate::input::gamepad::BTN_Y,
    crate::input::gamepad::BTN_B,
];
static PHONE_APPS: LazyLock<Mutex<Vec<PhoneAppState>>> = LazyLock::new(|| {
    Mutex::new(
        (0..PHONE_APP_COUNT)
            .map(|_| PhoneAppState::empty())
            .collect(),
    )
});
const PHONE_PICTURE_RETRY_MS: u64 = 2_000;

#[derive(Clone, Copy, Default)]
struct PhoneAppPicture {
    key: u64,
    retry_at: u64,
}

impl PhoneAppPicture {
    fn begin_attempt(&mut self, now: u64) -> bool {
        if self.key != 0 || now < self.retry_at {
            return false;
        }
        self.retry_at = now.saturating_add(PHONE_PICTURE_RETRY_MS);
        true
    }
}

static PHONE_APP_PICTURES: LazyLock<Mutex<[PhoneAppPicture; PHONE_APP_COUNT]>> =
    LazyLock::new(|| Mutex::new([PhoneAppPicture::default(); PHONE_APP_COUNT]));
const PHONE_CONTACT_COUNT: usize = 6;
static PHONE_CONTACTS: LazyLock<Mutex<Vec<PhoneContactState>>> = LazyLock::new(|| {
    Mutex::new(
        (0..PHONE_CONTACT_COUNT)
            .map(|_| PhoneContactState::empty())
            .collect(),
    )
});

#[derive(Clone)]
struct ChoiceRequest {
    body: String,
    buttons: Vec<String>,
}

struct ChoiceState {
    group_id: u32,
    notice_id: u32,
    choice_count: usize,
    pending: Option<ChoiceRequest>,
}

impl ChoiceState {
    fn new() -> Self {
        Self {
            group_id: 0,
            notice_id: 0,
            choice_count: 0,
            pending: None,
        }
    }
}

const PHONE_APP_COUNT: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PhoneApp {
    Fappages = 0,
    Pester = 1,
    Strangers = 2,
    Rates = 3,
}

struct PhoneAppState {
    id: u32,
    label: String,
    icon_key: u64,
}

const SETTINGS_APP_ID: u32 = 0xA4FE_B6F7;
const SETTINGS_APP_ICON: u64 = 0x6FC7_906F_07CE_87BA;
const LISTING_ROW_LABEL: u32 = 0xBF03_BCA5;
const LISTING_ROW_SELECT: u32 = 0xE498_5CC2;
const LISTING_TEXT: &str = "Fappages: Standard / VIP / Pause";

#[derive(Clone, Copy, PartialEq, Eq)]
enum ListingSettingsPhase {
    Idle,
    Armed,
    Active,
    Blocked,
}

struct ListingSettingsState {
    id: u32,
    phase: ListingSettingsPhase,
    select_watched: bool,
    text_overridden: bool,
    started_ms: u64,
    retry_ms: u64,
    saw_home_blur: bool,
    tier: crate::ui::phone::fappages::LuciaListingTier,
}

impl ListingSettingsState {
    const fn new() -> Self {
        Self {
            id: 0,
            phase: ListingSettingsPhase::Idle,
            select_watched: false,
            text_overridden: false,
            started_ms: 0,
            retry_ms: 0,
            saw_home_blur: false,
            tier: crate::ui::phone::fappages::LuciaListingTier::Paused,
        }
    }
}

#[repr(C)]
struct PhoneContactOpts {
    size: u32,
    subtitle: *const i8,
    icon_key: u64,
    choices: *const *const i8,
    choice_count: u32,
    arm_call: i32,
}

#[repr(C)]
struct PhoneContactEvent {
    size: u32,
    kind: u32,
    contact_id: u32,
    choice: i32,
    call_id: u32,
}

impl Default for PhoneContactEvent {
    fn default() -> Self {
        Self {
            size: std::mem::size_of::<Self>() as u32,
            kind: 0,
            contact_id: 0,
            choice: -1,
            call_id: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PhoneContactEventKind {
    None,
    Select,
    Call,
    Choice(i32),
}

struct PhoneContactState {
    id: u32,
    name: String,
    subtitle: String,
    icon_key: u64,
}

impl PhoneContactState {
    fn empty() -> Self {
        Self {
            id: 0,
            name: String::new(),
            subtitle: String::new(),
            icon_key: 0,
        }
    }
}

impl PhoneAppState {
    fn empty() -> Self {
        Self {
            id: 0,
            label: String::new(),
            icon_key: 0,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum ManagedPrompt {
    SpendTime = 0,
    SendHome = 1,
    FurniturePrimary = 2,
    CarPrimary = 3,
    CarSecondary = 4,
    EscortPrimary = 5,
    EscortSecondary = 6,
    EscortCancel = 7,
    CapturePerson = 8,
}

impl ManagedPrompt {
    const fn action(self) -> u32 {
        match self {
            // "Send <Name> Home" is fixed on INPUT_CONTEXT_Y so it always shares the
            // target-lock HUD's reliable context key; crib prompts are not shown while
            // the target lock is held, so they keep their original keys.
            Self::SpendTime | Self::FurniturePrimary | Self::EscortPrimary | Self::SendHome => {
                0xD51B_784F // INPUT_CONTEXT_Y
            }
            Self::CarPrimary | Self::EscortSecondary => 0xE3BF_959B, // INPUT_CONTEXT_X
            Self::CarSecondary | Self::EscortCancel | Self::CapturePerson => 0x3B24_C470, // INPUT_CONTEXT_B
        }
    }

    const fn bit(self) -> u16 {
        1u16 << (self as usize)
    }

    const fn from_index(index: usize) -> Self {
        match index {
            0 => Self::SpendTime,
            1 => Self::SendHome,
            2 => Self::FurniturePrimary,
            3 => Self::CarPrimary,
            4 => Self::CarSecondary,
            5 => Self::EscortPrimary,
            6 => Self::EscortSecondary,
            7 => Self::EscortCancel,
            _ => Self::CapturePerson,
        }
    }
}

#[derive(Clone)]
struct ManagedPromptState {
    id: u32,
    action: u32,
    label: String,
    desired: String,
    allow_during_lock: bool,
}

impl ManagedPromptState {
    fn empty() -> Self {
        Self {
            id: 0,
            action: 0,
            label: String::new(),
            desired: String::new(),
            allow_during_lock: false,
        }
    }
}

fn managed_prompt_allows_lock(prompt: ManagedPrompt, label: Option<&str>) -> bool {
    match prompt {
        // SendHome only exists while the aim/target-lock input is held, and that input raises
        // FOLLOWUP_LOCK_BLOCKED. Exempt it like the other targeted entries so it can show/trigger.
        ManagedPrompt::SendHome => true,
        ManagedPrompt::CapturePerson => true,
        // Lucia's club clock-in / stage-show prompts can be shown while the aim/target-lock
        // input (LT/RMB) is held, so they must survive the FOLLOWUP_LOCK_BLOCKED gate just like
        // the street twerk prompt.
        ManagedPrompt::EscortPrimary => matches!(
            label,
            Some(
                "Start Street Twerk"
                    | "Ask Lucia to Clock In"
                    | "Clock In (Strip Club)"
                    | "Clock In at Jack of Hearts"
                    | "Clock In at Delights Cabaret"
                    | "Clock In at NINE1NINE"
                    | "Next Pole Move"
                    | "Next Cage Dance"
                    | "Next Dance"
                    | "Perform on Stage Pole"
                    | "Have Lucia Perform on Stage Pole"
                    | "Have Lucia Dance in Cage"
                    | "Have Lucia Dance on Stage"
            )
        ),
        ManagedPrompt::EscortSecondary => matches!(
            label,
            Some("Strip / Restore Outfit" | "Dance on Pole" | "Stop Dancing")
        ),
        ManagedPrompt::EscortCancel => matches!(
            label,
            Some(
                "Strip Top"
                    | "Strip Naked"
                    | "Put Outfit Back On"
                    | "Ask Lucia to Clock Out"
                    | "Clock Out"
                    | "Stop Dancing",
            )
        ),
        _ => false,
    }
}

fn effective_managed_label(
    state: &ManagedPromptState,
    scene_active: bool,
    lock_blocked: bool,
) -> &str {
    if scene_active || (lock_blocked && !state.allow_during_lock) {
        ""
    } else {
        &state.desired
    }
}

fn managed_prompt_needs_reconcile(state: &ManagedPromptState, desired: &str, dirty: bool) -> bool {
    dirty || state.label != desired || (state.id == 0 && !desired.is_empty())
}

#[derive(Clone)]
struct PhonePromptState {
    id: u32,
    label: String,
    desired: String,
    dirty: bool,
}

fn localized_prompt_label(label: &str) -> String {
    crate::vise::i18n::translate_owned(&label.replace('\0', ""))
}

/// Visible scene prompt layout. `Normal` shows all three stage controls; `Finisher` is
/// entered after End Scene starts the climax animation, hiding Next/Previous Stage and
/// relabeling the sole remaining button as "Skip Animation".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ScenePromptMode {
    Normal = 0,
    Finisher = 1,
}

impl ScenePromptMode {
    fn from_raw(raw: u8) -> Self {
        if raw == Self::Finisher as u8 {
            Self::Finisher
        } else {
            Self::Normal
        }
    }

    const fn slot_mask(self) -> u8 {
        match self {
            Self::Normal => 0b111,
            Self::Finisher => ScenePromptSlot::EndScene.bit(),
        }
    }

    const fn end_scene_label(self) -> &'static str {
        match self {
            Self::Normal => "End Scene",
            Self::Finisher => "Skip Animation",
        }
    }
}

fn scene_prompt_mode() -> ScenePromptMode {
    ScenePromptMode::from_raw(SCENE_PROMPT_MODE.load(Ordering::Acquire))
}

/// Switches the scene prompt layout between normal stage controls and the finisher's
/// single "Skip Animation" button. Called from the frame tick, safe on any thread.
pub(crate) fn set_scene_prompt_mode(mode: ScenePromptMode) {
    let previous = scene_prompt_mode();
    SCENE_PROMPT_MODE.store(mode as u8, Ordering::Release);
    if previous != mode {
        tracing::info!("intimacy[VISE]: scene prompt mode {previous:?} -> {mode:?}");
    }
}

/// Standard on-screen scene controls (native VISE prompt + A/X/Y/B context button).
/// Next Stage uses `INPUT_CONTEXT_X`, Previous Stage `INPUT_CONTEXT_A`, and End Scene
/// `INPUT_CONTEXT_B`. `INPUT_CONTEXT_Y` (F / Y) is deliberately left free: the title's
/// `enter_vehicle = F, E` native hold prompt shares that physical key and repeatedly
/// crowds out VISE's Y prompt in the native prompt manager, so stage controls use A/X/B.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ScenePromptSlot {
    NextStage = 0,
    PrevStage = 1,
    EndScene = 2,
}

impl ScenePromptSlot {
    const ALL: [Self; SCENE_PROMPT_COUNT] = [Self::NextStage, Self::PrevStage, Self::EndScene];

    const fn index(self) -> usize {
        self as usize
    }

    const fn bit(self) -> u8 {
        1u8 << (self as usize)
    }

    const fn action(self) -> u32 {
        match self {
            Self::NextStage => CONTROL_CONTEXT_X,
            Self::PrevStage => CONTROL_CONTEXT_A,
            Self::EndScene => CONTROL_CONTEXT_B,
        }
    }

    const fn pad_button(self) -> u32 {
        match self {
            Self::NextStage => crate::input::gamepad::BTN_X,
            Self::PrevStage => crate::input::gamepad::BTN_A,
            Self::EndScene => crate::input::gamepad::BTN_B,
        }
    }

    const fn source_label(self) -> &'static str {
        match self {
            Self::NextStage => "Next Stage",
            Self::PrevStage => "Previous Stage",
            Self::EndScene => "End Scene",
        }
    }

    const fn scene_action(self) -> SceneAction {
        match self {
            Self::NextStage => SceneAction::NextStage,
            Self::PrevStage => SceneAction::PrevStage,
            Self::EndScene => SceneAction::EndScene,
        }
    }

    fn prompt_label(self, mode: ScenePromptMode) -> String {
        let source = match self {
            Self::EndScene => mode.end_scene_label(),
            _ => self.source_label(),
        };
        localized_prompt_label(source)
    }
}

#[derive(Clone)]
struct ScenePromptState {
    id: u32,
    action: u32,
    label: String,
}

impl ScenePromptState {
    fn empty() -> Self {
        Self {
            id: 0,
            action: 0,
            label: String::new(),
        }
    }
}

/// Marks whether the scene prompts should be visible. Called every game frame; `false`
/// clears input edges so a key held across pause/modal/exit cannot fire when prompts return.
pub(crate) fn set_scene_prompts_desired(desired: bool) {
    let previous = SCENE_PROMPTS_DESIRED.swap(desired, Ordering::AcqRel);
    if previous != desired {
        SCENE_PROMPT_DIAG_AT_MS.store(0, Ordering::Relaxed);
        SCENE_PROMPT_HEARTBEAT_AT_MS.store(0, Ordering::Relaxed);
        LAST_SCENE_PROMPT_INACTIVE_REASON.store(0, Ordering::Relaxed);
        tracing::info!("intimacy[VISE]: scene prompts desired {previous} -> {desired}");
    }
    if !desired || !previous {
        SCENE_PROMPT_INPUT_ARMED.store(false, Ordering::Release);
        SCENE_PROMPT_PREV_HELD.store(0, Ordering::Release);
        SCENE_PROMPT_BLOCKED.store(0, Ordering::Release);
        if !desired {
            SCENE_PROMPT_TRIGGERED.store(0, Ordering::Release);
        }
    }
}

fn scene_prompts_shown() -> bool {
    let expected = scene_prompt_mode().slot_mask();
    scene_prompt_shown_mask() & expected == expected
}

/// Pure rising-edge helper: a slot fires only on a fresh press after the initial
/// held-at-open keys have been released.
fn scene_prompt_fresh_presses(held: u8, prev_held: u8, blocked: u8) -> u8 {
    held & !prev_held & !blocked
}

/// Captures scene prompt button presses from VISF's own keyboard/gamepad latch, mirroring
/// `sample_choice_input` so LARP/VODKA M&K hooks and the scene gameplay input lock cannot
/// swallow a standard A/X/Y/B press. Runs on the game frame thread; never calls game natives.
pub(crate) fn sample_scene_prompt_input(
    keys: &crate::KeyLatch,
    pad: &crate::input::gamepad::PadState,
) {
    if !SCENE_PROMPTS_DESIRED.load(Ordering::Acquire)
        || choice_owns_context_keys()
        || !scene_prompts_shown()
    {
        return;
    }
    let map = crate::input::keybinds::icon_map();
    // Same modifier exclusion as PadState::bind_pressed_ex and choice input: a held LB/RB
    // belongs to a scene modifier chord, not to a standard context button.
    let exclude = crate::input::gamepad::BTN_LB | crate::input::gamepad::BTN_RB;
    let pad_blocked = pad.any_held(exclude);
    let allowed = scene_prompt_mode().slot_mask();
    let mut held_mask = 0u8;
    for slot in ScenePromptSlot::ALL {
        if slot.bit() & allowed == 0 {
            continue;
        }
        let button = slot.pad_button();
        let mut held = !pad_blocked && pad.held(button);
        if !held {
            for &vk in map.pad_btn_vks(button) {
                if vk > 0 && vk <= 254 && keys.held(vk) {
                    held = true;
                    break;
                }
            }
        }
        if held {
            held_mask |= slot.bit();
        }
    }
    if !SCENE_PROMPT_INPUT_ARMED.swap(true, Ordering::AcqRel) {
        SCENE_PROMPT_BLOCKED.store(held_mask, Ordering::Release);
        SCENE_PROMPT_PREV_HELD.store(held_mask, Ordering::Release);
        tracing::info!("intimacy[VISE]: scene prompts input armed held_mask={held_mask:#05b}");
        return;
    }
    let prev_held = SCENE_PROMPT_PREV_HELD.swap(held_mask, Ordering::AcqRel);
    let blocked = SCENE_PROMPT_BLOCKED.fetch_and(held_mask, Ordering::AcqRel) & held_mask;
    let fresh = scene_prompt_fresh_presses(held_mask, prev_held, blocked);
    if fresh != 0 {
        tracing::info!("intimacy[VISE]: scene prompt triggered mask={fresh:#05b}");
        SCENE_PROMPT_TRIGGERED.fetch_or(fresh, Ordering::AcqRel);
    }
}

/// Copies the standard-button presses into the semantic scene action snapshot.
pub(crate) fn apply_scene_prompt_triggers(actions: &mut SceneActionMap) {
    let triggered = SCENE_PROMPT_TRIGGERED.swap(0, Ordering::AcqRel);
    if triggered == 0 {
        return;
    }
    for slot in ScenePromptSlot::ALL {
        if triggered & slot.bit() != 0 {
            actions.set(slot.scene_action(), true);
        }
    }
}

/// Creates / hides the native scene prompts on the VISE script thread.
pub(crate) fn pump_scene_prompts() {
    let now = crate::now_ms();
    let shown_mask = scene_prompt_shown_mask();
    let Ok(api) = bridge() else {
        if scene_prompt_diag_due(&SCENE_PROMPT_DIAG_AT_MS, now, 2_000) {
            tracing::warn!(
                "intimacy[VISE]: scene prompts pump skipped: VISE bridge unavailable shown_mask={shown_mask:#05b}"
            );
        }
        return;
    };
    let desired = SCENE_PROMPTS_DESIRED.load(Ordering::Acquire);
    let mode = scene_prompt_mode();
    let expected_mask = mode.slot_mask();
    let scene_active = crate::is_scene_active();
    let choice_busy_now = choice_busy();
    let grace_ms = CHOICE_RELEASE_UNTIL_MS
        .load(Ordering::Acquire)
        .saturating_sub(now);
    // inactive reason: 1 = desired false (pause/modal/exit/foreground), 2 = scene inactive,
    // 3 = choice dialog busy, 4 = choice release grace period, 0 = active.
    let reason = if !desired {
        1
    } else if !scene_active {
        2
    } else if choice_busy_now {
        3
    } else if grace_ms > 0 {
        4
    } else {
        0
    };
    let previous_reason = LAST_SCENE_PROMPT_INACTIVE_REASON.swap(reason, Ordering::AcqRel);
    let active = reason == 0;
    let mut observed: Option<(u8, PromptStack)> = None;
    if (desired && scene_active) || shown_mask != 0 {
        if scene_prompt_diag_due(&SCENE_PROMPT_HEARTBEAT_AT_MS, now, 5_000) {
            let (valid_mask, stack) = scene_prompt_game_observation(&api);
            observed = Some((valid_mask, stack));
            tracing::info!(
                "intimacy[VISE]: scene prompts heartbeat active={active} reason={reason} desired={desired} scene_active={scene_active} choice_busy={choice_busy_now} choice_grace_ms={grace_ms} shown_mask={shown_mask:#05b} expected_mask={expected_mask:#05b} valid_mask={valid_mask:#05b} stack_count={} stack_hashes=[{}]",
                stack.count,
                format_prompt_stack(&stack)
            );
        }
    }
    if active && shown_mask == expected_mask {
        let (valid_mask, stack) = observed.unwrap_or_else(|| scene_prompt_game_observation(&api));
        if valid_mask != expected_mask
            && scene_prompt_diag_due(&SCENE_PROMPT_DIAG_AT_MS, now, 2_000)
        {
            tracing::warn!(
                "intimacy[VISE]: scene prompts dropped by game manager shown_mask={shown_mask:#05b} expected_mask={expected_mask:#05b} valid_mask={valid_mask:#05b} stack_count={} stack_hashes=[{}]",
                stack.count,
                format_prompt_stack(&stack)
            );
        }
    }
    if !active {
        if ((desired && scene_active) || shown_mask != 0)
            && (previous_reason != reason
                || scene_prompt_diag_due(&SCENE_PROMPT_DIAG_AT_MS, now, 2_000))
        {
            tracing::info!(
                "intimacy[VISE]: scene prompts inactive reason={reason} desired={desired} scene_active={scene_active} choice_busy={choice_busy_now} choice_grace_ms={grace_ms} shown_mask={shown_mask:#05b}"
            );
        }
    } else if previous_reason != 0 {
        tracing::info!(
            "intimacy[VISE]: scene prompts active again previous_reason={previous_reason} shown_mask={shown_mask:#05b}"
        );
    } else if shown_mask != expected_mask
        && scene_prompt_diag_due(&SCENE_PROMPT_DIAG_AT_MS, now, 2_000)
    {
        tracing::info!(
            "intimacy[VISE]: scene prompts partially shown shown_mask={shown_mask:#05b} expected_mask={expected_mask:#05b}"
        );
    }
    for slot in ScenePromptSlot::ALL {
        let index = slot.index();
        let action = slot.action();
        let label = slot.prompt_label(mode);
        let Ok(prompts) = SCENE_PROMPTS.lock() else {
            return;
        };
        let state = prompts[index].clone();
        drop(prompts);
        if !active || slot.bit() & expected_mask == 0 {
            if state.id != 0 {
                let status = unsafe { (api.prompt_hide)(api.ctx as *mut c_void, state.id) };
                if !vise_hide_settled(status) {
                    tracing::warn!(
                        "intimacy[VISE]: scene prompt_hide({}) status={status}; keeping ID for retry",
                        state.id
                    );
                    continue;
                }
                if let Ok(mut prompts) = SCENE_PROMPTS.lock() {
                    let current = &mut prompts[index];
                    if current.id == state.id {
                        *current = ScenePromptState::empty();
                    }
                }
            }
            continue;
        }
        if state.id != 0 && (state.action != action || state.label != label) {
            let status = unsafe { (api.prompt_hide)(api.ctx as *mut c_void, state.id) };
            if !vise_hide_settled(status) {
                tracing::warn!(
                    "intimacy[VISE]: scene prompt_hide({}) status={status}; deferring relabel",
                    state.id
                );
                continue;
            }
            if let Ok(mut prompts) = SCENE_PROMPTS.lock() {
                let current = &mut prompts[index];
                if current.id == state.id {
                    *current = ScenePromptState::empty();
                }
            }
        }
        let current_id = SCENE_PROMPTS
            .lock()
            .ok()
            .map(|prompts| prompts[index].id)
            .unwrap_or(0);
        if current_id != 0 {
            continue;
        }
        let Ok(text) = CString::new(label.as_str()) else {
            continue;
        };
        let mut id = 0u32;
        let status = unsafe {
            (api.prompt_show_for)(api.ctx as *mut c_void, text.as_ptr(), action, &mut id)
        };
        if status != VISE_OK || id == 0 {
            let now = crate::now_ms();
            let at = SCENE_PROMPT_LOG_AT_MS.load(Ordering::Relaxed);
            if now >= at {
                SCENE_PROMPT_LOG_AT_MS.store(now.saturating_add(2_000), Ordering::Relaxed);
                tracing::error!(
                    "intimacy[VISE]: scene prompt_show_for {} status={status}, id={id}",
                    label
                );
            }
            continue;
        }
        if let Ok(mut prompts) = SCENE_PROMPTS.lock() {
            let current = &mut prompts[index];
            if current.id == 0 {
                current.id = id;
                current.action = action;
                current.label.clear();
                current.label.push_str(&label);
            }
        }
        tracing::info!(
            "intimacy[VISE]: scene prompt shown label={label:?} action={action:#010x} id={id}"
        );
    }
}

unsafe extern "system" {
    fn GetModuleHandleW(module_name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *const c_void;
}

fn bridge() -> Result<GameUiBridge, &'static str> {
    let cache = BRIDGE.get_or_init(|| Mutex::new(None));
    let Ok(mut cached) = cache.lock() else {
        return Err("VISE bridge cache mutex is poisoned");
    };
    if let Some(api) = *cached {
        return Ok(api);
    }

    let module_name: Vec<u16> = "vise_core.dll\0".encode_utf16().collect();
    let module = unsafe { GetModuleHandleW(module_name.as_ptr()) };
    if module.is_null() {
        return Err("vise_core.dll is not loaded");
    }
    let symbol = unsafe { GetProcAddress(module, b"vise_core_get_gameui_api\0".as_ptr()) };
    if symbol.is_null() {
        return Err("vise_core_get_gameui_api is not exported");
    }
    let get_api: GetGameUiApi = unsafe { std::mem::transmute(symbol) };
    let mut storage = [0usize; API_BUFFER_WORDS];
    let ok = unsafe {
        get_api(
            storage.as_mut_ptr().cast(),
            (storage.len() * std::mem::size_of::<usize>()) as u32,
        )
    };
    if ok == 0 {
        return Err("VISE Game UI runtime is not ready");
    }
    let prefix = unsafe { std::ptr::read_unaligned(storage.as_ptr().cast::<GameUiPrefix>()) };
    if prefix.size < std::mem::size_of::<GameUiPrefix>() as u32 {
        return Err("VISE Game UI ABI is smaller than the VISF prefix");
    }
    if prefix.version != VISE_GAMEUI_API_VERSION {
        return Err("VISE Game UI API version is unsupported");
    }
    if prefix.available == 0 || prefix.ctx.is_null() {
        return Err("VISE Game UI reports no available surface");
    }
    let Some(notice_show) = prefix.notice_show else {
        return Err("VISE notice_show is unavailable");
    };
    if prefix.size < MIN_GROUP_API_SIZE {
        return Err("VISE Game UI ABI does not expose group_show/group_close");
    }
    let group_show = unsafe {
        std::ptr::read_unaligned(
            storage
                .as_ptr()
                .cast::<u8>()
                .add(OFFSET_GROUP_SHOW)
                .cast::<Option<GroupShow>>(),
        )
    };
    let group_close = unsafe {
        std::ptr::read_unaligned(
            storage
                .as_ptr()
                .cast::<u8>()
                .add(OFFSET_GROUP_CLOSE)
                .cast::<Option<GroupClose>>(),
        )
    };
    let (Some(group_show), Some(group_close)) = (group_show, group_close) else {
        return Err("VISE group bridge is incomplete");
    };
    if prefix.size < MIN_PROMPT_API_SIZE {
        return Err("VISE Game UI ABI does not expose prompt_show_for");
    }
    let prompt_show_for = unsafe {
        std::ptr::read_unaligned(
            storage
                .as_ptr()
                .cast::<u8>()
                .add(OFFSET_PROMPT_SHOW_FOR)
                .cast::<Option<PromptShowFor>>(),
        )
    };
    let prompt_pressed = unsafe {
        std::ptr::read_unaligned(
            storage
                .as_ptr()
                .cast::<u8>()
                .add(OFFSET_PROMPT_PRESSED)
                .cast::<Option<PromptPressed>>(),
        )
    };
    let prompt_hide = unsafe {
        std::ptr::read_unaligned(
            storage
                .as_ptr()
                .cast::<u8>()
                .add(OFFSET_PROMPT_HIDE)
                .cast::<Option<PromptHide>>(),
        )
    };
    let prompt_shown = unsafe {
        std::ptr::read_unaligned(
            storage
                .as_ptr()
                .cast::<u8>()
                .add(OFFSET_PROMPT_SHOWN)
                .cast::<Option<PromptShown>>(),
        )
    };
    let prompt_stack_snapshot = if prefix.size >= MIN_PROMPT_STACK_API_SIZE {
        unsafe {
            std::ptr::read_unaligned(
                storage
                    .as_ptr()
                    .cast::<u8>()
                    .add(OFFSET_PROMPT_STACK_SNAPSHOT)
                    .cast::<Option<PromptStackSnapshot>>(),
            )
        }
    } else {
        None
    };
    let phone_screen_state = if prefix.size >= MIN_PHONE_SCREEN_STATE_API_SIZE {
        unsafe {
            std::ptr::read_unaligned(
                storage
                    .as_ptr()
                    .cast::<u8>()
                    .add(OFFSET_PHONE_SCREEN_STATE)
                    .cast::<Option<PhoneScreenStateFn>>(),
            )
        }
    } else {
        None
    };
    let phone_grid_snapshot = if prefix.size >= MIN_PHONE_GRID_SNAPSHOT_API_SIZE {
        unsafe {
            std::ptr::read_unaligned(
                storage
                    .as_ptr()
                    .cast::<u8>()
                    .add(OFFSET_PHONE_GRID_SNAPSHOT)
                    .cast::<Option<PhoneGridSnapshotFn>>(),
            )
        }
    } else {
        None
    };
    let phone_open_app = if prefix.size >= MIN_PHONE_OPEN_APP_API_SIZE {
        unsafe {
            std::ptr::read_unaligned(
                storage
                    .as_ptr()
                    .cast::<u8>()
                    .add(OFFSET_PHONE_OPEN_APP)
                    .cast::<Option<PhoneOpenApp>>(),
            )
        }
    } else {
        None
    };
    let listing_settings = if prefix.size >= MIN_LISTING_SETTINGS_API_SIZE {
        unsafe {
            let bytes = storage.as_ptr().cast::<u8>();
            let add_clone = std::ptr::read_unaligned(
                bytes
                    .add(OFFSET_PHONE_APP_ADD_CLONE)
                    .cast::<Option<PhoneAppAddClone>>(),
            );
            let select_watch = std::ptr::read_unaligned(
                bytes
                    .add(OFFSET_PHONE_SELECT_WATCH)
                    .cast::<Option<PhoneSelectWatch>>(),
            );
            let select_poll = std::ptr::read_unaligned(
                bytes
                    .add(OFFSET_PHONE_SELECT_POLL)
                    .cast::<Option<PhoneSelectPoll>>(),
            );
            match (add_clone, select_watch, select_poll) {
                (Some(add_clone), Some(select_watch), Some(select_poll)) => {
                    Some(ListingSettingsApi {
                        add_clone,
                        select_watch,
                        select_poll,
                    })
                }
                _ => None,
            }
        }
    } else {
        None
    };
    let (Some(prompt_show_for), Some(prompt_pressed), Some(prompt_hide)) =
        (prompt_show_for, prompt_pressed, prompt_hide)
    else {
        return Err("VISE prompt bridge is incomplete");
    };
    if prefix.size < MIN_PHONE_APP_API_SIZE {
        return Err("VISE Game UI ABI does not expose phone apps");
    }
    let phone_app_add = unsafe {
        std::ptr::read_unaligned(
            storage
                .as_ptr()
                .cast::<u8>()
                .add(OFFSET_PHONE_APP_ADD)
                .cast::<Option<PhoneAppAdd>>(),
        )
    };
    let phone_app_remove = unsafe {
        std::ptr::read_unaligned(
            storage
                .as_ptr()
                .cast::<u8>()
                .add(OFFSET_PHONE_APP_REMOVE)
                .cast::<Option<PhoneAppRemove>>(),
        )
    };
    let phone_app_poll = unsafe {
        std::ptr::read_unaligned(
            storage
                .as_ptr()
                .cast::<u8>()
                .add(OFFSET_PHONE_APP_POLL)
                .cast::<Option<PhoneAppPoll>>(),
        )
    };
    let (Some(phone_app_add), Some(phone_app_remove), Some(phone_app_poll)) =
        (phone_app_add, phone_app_remove, phone_app_poll)
    else {
        return Err("VISE phone app bridge is incomplete");
    };
    if prefix.size < MIN_PHONE_CONTACT_API_SIZE {
        return Err("VISE Game UI ABI does not expose phone contacts");
    }
    let phone_contact_add = unsafe {
        std::ptr::read_unaligned(
            storage
                .as_ptr()
                .cast::<u8>()
                .add(OFFSET_PHONE_CONTACT_CALLABLE_ADD)
                .cast::<Option<PhoneContactCallableAdd>>(),
        )
    };
    let phone_contact_remove = unsafe {
        std::ptr::read_unaligned(
            storage
                .as_ptr()
                .cast::<u8>()
                .add(OFFSET_PHONE_CONTACT_CALLABLE_REMOVE)
                .cast::<Option<PhoneContactCallableRemove>>(),
        )
    };
    let phone_contact_poll = unsafe {
        std::ptr::read_unaligned(
            storage
                .as_ptr()
                .cast::<u8>()
                .add(OFFSET_PHONE_CONTACT_CALLABLE_POLL)
                .cast::<Option<PhoneContactCallablePoll>>(),
        )
    };
    let (Some(phone_contact_add), Some(phone_contact_remove), Some(phone_contact_poll)) =
        (phone_contact_add, phone_contact_remove, phone_contact_poll)
    else {
        return Err("VISE phone contact bridge is incomplete");
    };
    if prefix.size < MIN_PICTURE_RGBA_API_SIZE {
        return Err("VISE Game UI ABI does not expose picture_rgba");
    }
    let picture_rgba = unsafe {
        std::ptr::read_unaligned(
            storage
                .as_ptr()
                .cast::<u8>()
                .add(OFFSET_PICTURE_RGBA)
                .cast::<Option<PictureRgba>>(),
        )
    };
    let Some(picture_rgba) = picture_rgba else {
        return Err("VISE picture_rgba bridge is incomplete");
    };
    if prefix.size < MIN_TEXT_OVERRIDE_API_SIZE {
        return Err("VISE Game UI ABI does not expose text_override");
    }
    let text_override = unsafe {
        std::ptr::read_unaligned(
            storage
                .as_ptr()
                .cast::<u8>()
                .add(OFFSET_TEXT_OVERRIDE)
                .cast::<Option<TextOverride>>(),
        )
    };
    let text_clear = unsafe {
        std::ptr::read_unaligned(
            storage
                .as_ptr()
                .cast::<u8>()
                .add(OFFSET_TEXT_CLEAR)
                .cast::<Option<TextClear>>(),
        )
    };
    let (Some(text_override), Some(text_clear)) = (text_override, text_clear) else {
        return Err("VISE text override bridge is incomplete");
    };
    let bytes = storage.as_ptr().cast::<u8>();
    unsafe fn read_fn<F: Copy>(bytes: *const u8, offset: usize) -> Option<F> {
        unsafe { std::ptr::read_unaligned(bytes.add(offset).cast::<Option<F>>()) }
    }
    let need_text: Option<NeedText> = unsafe { read_fn(bytes, OFFSET_NEED_TEXT) };
    let settings_pages = if prefix.size >= MIN_SETTINGS_PAGE_API_SIZE {
        let ctx = prefix.ctx as usize;
        let create: Option<SettingsPageCreate> =
            unsafe { read_fn(bytes, OFFSET_SETTINGS_PAGE_CREATE) };
        let destroy: Option<SettingsPageDestroy> =
            unsafe { read_fn(bytes, OFFSET_SETTINGS_PAGE_DESTROY) };
        let tab_add: Option<SettingsPageTabAdd> =
            unsafe { read_fn(bytes, OFFSET_SETTINGS_PAGE_TAB_ADD) };
        let section_add: Option<SettingsPageSectionAdd> =
            unsafe { read_fn(bytes, OFFSET_SETTINGS_PAGE_SECTION_ADD) };
        let row_add: Option<SettingsPageRowAdd> =
            unsafe { read_fn(bytes, OFFSET_SETTINGS_PAGE_ROW_ADD) };
        let row_poll: Option<SettingsPageRowPoll> =
            unsafe { read_fn(bytes, OFFSET_SETTINGS_PAGE_ROW_POLL) };
        let open: Option<SettingsPageOpen> = unsafe { read_fn(bytes, OFFSET_SETTINGS_PAGE_OPEN) };
        match (
            create,
            destroy,
            tab_add,
            section_add,
            row_add,
            row_poll,
            open,
        ) {
            (
                Some(create),
                Some(destroy),
                Some(tab_add),
                Some(section_add),
                Some(row_add),
                Some(row_poll),
                Some(open),
            ) => Some(SettingsPagesApi {
                ctx,
                create,
                destroy,
                tab_add,
                section_add,
                row_add,
                row_poll,
                open,
            }),
            _ => None,
        }
    } else {
        None
    };
    let api = GameUiBridge {
        ctx: prefix.ctx as usize,
        notice_show,
        notice_cancel: prefix.notice_cancel,
        group_show,
        group_close,
        prompt_show_for,
        prompt_pressed,
        prompt_hide,
        prompt_shown,
        prompt_stack_snapshot,
        phone_screen_state,
        phone_grid_snapshot,
        phone_open_app,
        listing_settings,
        phone_app_add,
        phone_app_remove,
        phone_app_poll,
        phone_contact_add,
        phone_contact_remove,
        phone_contact_poll,
        picture_rgba,
        text_override,
        text_clear,
        need_text,
        settings_pages,
    };
    *cached = Some(api);
    Ok(api)
}

pub(crate) fn initialize() -> Result<(), &'static str> {
    bridge().map(|_| ())
}

/// Native Settings Pages API from VISE v1.2.0 (absent on older hosts).
pub(crate) fn settings_pages() -> Option<SettingsPagesApi> {
    bridge().ok().and_then(|api| api.settings_pages)
}

/// Registers non-Latin UTF-8 text with VISE's supplemental CJK glyph atlas (v1.2.0).
pub(crate) fn need_text(text: &str) {
    if let Ok(api) = bridge()
        && let Some(need_text) = api.need_text
        && let Ok(cstr) = CString::new(text)
    {
        unsafe { (need_text)(api.ctx as *mut c_void, cstr.as_ptr(), text.len()) };
    }
}

pub(crate) fn override_stock_text(hash: u32, text: &CStr) -> Result<(), i32> {
    let api = bridge().map_err(|_| -1)?;
    let status = unsafe { (api.text_override)(api.ctx as *mut c_void, hash, text.as_ptr()) };
    if status == VISE_OK {
        Ok(())
    } else {
        Err(status)
    }
}

pub(crate) fn clear_stock_text(hash: u32) -> Result<(), i32> {
    let api = bridge().map_err(|_| -1)?;
    let status = unsafe { (api.text_clear)(api.ctx as *mut c_void, hash) };
    if status == VISE_OK || status == VISE_ERR_NOT_FOUND {
        Ok(())
    } else {
        Err(status)
    }
}

pub(crate) fn show_toast(title: &CStr, body: &CStr, seconds: f32) -> Result<u32, i32> {
    let api = bridge().map_err(|reason| {
        tracing::error!("intimacy[VISE]: Game UI bridge unavailable during toast: {reason}");
        -1
    })?;
    let mut id = 0u32;
    let status = unsafe {
        (api.notice_show)(
            api.ctx as *mut c_void,
            VISE_NOTICE_TOAST,
            title.as_ptr(),
            body.as_ptr(),
            0,
            seconds.clamp(0.0, 60.0),
            std::ptr::null(),
            0,
            &mut id,
        )
    };
    if status == VISE_OK && id != 0 {
        Ok(id)
    } else {
        tracing::error!("intimacy[VISE]: notice_show failed with status={status}");
        Err(status)
    }
}

pub(crate) fn cancel_notice(id: u32) -> Result<(), i32> {
    let Ok(api) = bridge() else {
        return Err(-1);
    };
    let Some(cancel) = api.notice_cancel else {
        return Err(-2);
    };
    let status = unsafe { cancel(api.ctx as *mut c_void, id) };
    if status == VISE_OK {
        Ok(())
    } else {
        Err(status)
    }
}

/// Queues the desired phone-book prompt; the VISE tick reconciles it.
pub(crate) fn pump_phone_book_prompt(label: Option<&str>) {
    let Ok(mut state) = PHONE_PROMPT.lock() else {
        tracing::error!("intimacy[VISE]: phone prompt state mutex poisoned");
        return;
    };
    let localized = label.map(localized_prompt_label);
    let desired = localized.as_deref().unwrap_or("");
    if state.desired != desired {
        state.desired.clear();
        state.desired.push_str(desired);
        state.dirty = true;
        tracing::info!("intimacy[VISE]: phone prompt requested: {desired:?}");
    }
}

fn pump_phone_book() {
    let Ok(api) = bridge() else {
        return;
    };
    reconcile_phone_prompt(&PHONE_PROMPT, |state| {
        pump_phone_book_state(&api, state);
    });
}

fn reconcile_phone_prompt(
    prompt: &Mutex<PhonePromptState>,
    pump: impl FnOnce(&mut PhonePromptState),
) {
    let Ok(mut state) = prompt.lock().map(|state| state.clone()) else {
        tracing::error!("intimacy[VISE]: phone prompt state mutex poisoned");
        return;
    };
    let desired = state.desired.clone();
    pump(&mut state);
    let Ok(mut current) = prompt.lock() else {
        tracing::error!("intimacy[VISE]: phone prompt state mutex poisoned");
        return;
    };
    current.id = state.id;
    current.label = state.label;
    current.dirty = state.dirty || current.desired != desired;
}

fn pump_phone_book_state(api: &GameUiBridge, state: &mut PhonePromptState) {
    if !state.dirty && state.id == 0 {
        return;
    }

    // A choice dialog owns the A/X/Y/B context actions; never leave this prompt registered
    // alongside it (VISF reads those same keycaps itself).
    let desired = if choice_owns_context_keys() {
        String::new()
    } else {
        state.desired.clone()
    };
    match if desired.is_empty() {
        None
    } else {
        Some(desired.as_str())
    } {
        None => {
            if state.id != 0 {
                let status = unsafe { (api.prompt_hide)(api.ctx as *mut c_void, state.id) };
                if !vise_hide_settled(status) {
                    tracing::warn!(
                        "intimacy[VISE]: prompt_hide({}) status={status}; keeping ID for retry",
                        state.id
                    );
                    state.dirty = true;
                    PHONE_PROMPT_TRIGGERED.store(false, Ordering::Release);
                    return;
                }
                state.id = 0;
            }
            state.dirty = false;
            state.label.clear();
            PHONE_PROMPT_TRIGGERED.store(false, Ordering::Release);
            PHONE_PROMPT_DIAG_AT.store(0, Ordering::Relaxed);
        }
        Some(label) => {
            if state.id == 0 || state.label != label {
                if state.id != 0 {
                    let status = unsafe { (api.prompt_hide)(api.ctx as *mut c_void, state.id) };
                    if !vise_hide_settled(status) {
                        tracing::warn!(
                            "intimacy[VISE]: prompt_hide({}) status={status}; deferring relabel",
                            state.id
                        );
                        state.dirty = true;
                        return;
                    }
                    state.id = 0;
                }
                let Ok(text) = CString::new(label) else {
                    tracing::error!("intimacy[VISE]: phone prompt contains invalid text");
                    return;
                };
                let mut id = 0;
                let status = unsafe {
                    (api.prompt_show_for)(
                        api.ctx as *mut c_void,
                        text.as_ptr(),
                        CONTROL_CELLPHONE_SELECT,
                        &mut id,
                    )
                };
                if status != VISE_OK || id == 0 {
                    tracing::error!("intimacy[VISE]: prompt_show_for status={status}, id={id}");
                    return;
                }
                state.id = id;
                state.label.clear();
                state.label.push_str(label);
                PHONE_PROMPT_POLL_COUNT.store(0, Ordering::Relaxed);
                PHONE_PROMPT_FRAME_COUNT.store(0, Ordering::Relaxed);
                PHONE_PROMPT_ELIGIBLE_COUNT.store(0, Ordering::Relaxed);
                PHONE_PROMPT_DIAG_AT.store(crate::now_ms().saturating_add(1000), Ordering::Relaxed);
                tracing::info!(
                    "intimacy[VISE]: phone prompt registered id={id} action={CONTROL_CELLPHONE_SELECT:#010x}"
                );
            }
            let mut pressed = 0;
            PHONE_PROMPT_POLL_COUNT.fetch_add(1, Ordering::Relaxed);
            let status =
                unsafe { (api.prompt_pressed)(api.ctx as *mut c_void, state.id, &mut pressed) };
            if status == VISE_OK {
                if pressed != 0 {
                    tracing::info!("intimacy[VISE]: phone prompt pressed id={}", state.id);
                    PHONE_PROMPT_TRIGGERED.store(true, Ordering::Release);
                }
            } else {
                tracing::warn!(
                    "intimacy[VISE]: prompt_pressed({}) status={status}",
                    state.id
                );
            }
            let now = crate::now_ms();
            let diag_at = PHONE_PROMPT_DIAG_AT.load(Ordering::Relaxed);
            if diag_at != 0 && now >= diag_at {
                PHONE_PROMPT_DIAG_AT.store(now.saturating_add(5000), Ordering::Relaxed);
                let mut valid = 0;
                let valid_status = api
                    .prompt_shown
                    .map(|shown| unsafe { shown(api.ctx as *mut c_void, state.id, &mut valid) });
                let mut stack = PromptStack {
                    size: std::mem::size_of::<PromptStack>() as u32,
                    count: 0,
                    truncated: 0,
                    reserved: 0,
                    hashes: [0; 16],
                };
                let stack_status = api
                    .prompt_stack_snapshot
                    .map(|snapshot| unsafe { snapshot(api.ctx as *mut c_void, 1000, &mut stack) });
                let mut phone = PhoneScreenState::new();
                let phone_status = api
                    .phone_screen_state
                    .map(|snapshot| unsafe { snapshot(api.ctx as *mut c_void, &mut phone) });
                let frame_flags = PHONE_PROMPT_FRAME_FLAGS.load(Ordering::Relaxed);
                let polls = PHONE_PROMPT_POLL_COUNT.swap(0, Ordering::Relaxed);
                let frames = PHONE_PROMPT_FRAME_COUNT.swap(0, Ordering::Relaxed);
                let eligible_frames = PHONE_PROMPT_ELIGIBLE_COUNT.swap(0, Ordering::Relaxed);
                tracing::info!(
                    "intimacy[phone-prompt-diag]: id={} prompt_poll_count={polls} last_poll_status={status} last_pressed={pressed} pending={} frame_count={frames} eligible_frames={eligible_frames} fappages={} pester={} foreground={} paused={} scene={} choice_busy={}",
                    state.id,
                    PHONE_PROMPT_TRIGGERED.load(Ordering::Acquire),
                    frame_flags & 1 != 0,
                    frame_flags & 2 != 0,
                    frame_flags & 4 != 0,
                    frame_flags & 8 != 0,
                    frame_flags & 16 != 0,
                    choice_busy()
                );
                if phone_status == Some(VISE_OK) {
                    tracing::info!(
                        "intimacy[phone-prompt-diag]: phone_state_status={phone_status:?} home_active={} fill_active={} overlay_busy={} focus_kind={} focus_id={:#010x} tile_id={:#010x} slot={} generations=({},{},{})",
                        phone.home_active,
                        phone.home_fill_active,
                        phone.native_overlay_busy,
                        phone.focused_app_kind,
                        phone.focused_app_id,
                        phone.focused_tile_id,
                        phone.focused_slot,
                        phone.home_fill_generation,
                        phone.home_clear_generation,
                        phone.home_change_generation
                    );
                } else {
                    tracing::info!(
                        "intimacy[phone-prompt-diag]: phone_state_status={phone_status:?} phone state unavailable"
                    );
                }
                if stack_status == Some(VISE_OK) {
                    let count = (stack.count as usize).min(stack.hashes.len());
                    tracing::info!(
                        "intimacy[phone-prompt-diag]: id={} valid_status={valid_status:?} valid={valid} stack_status={stack_status:?} stack_truncated={} active_hashes={:08x?}; validity does not establish visibility",
                        state.id,
                        stack.truncated,
                        &stack.hashes[..count]
                    );
                } else {
                    tracing::info!(
                        "intimacy[phone-prompt-diag]: id={} valid_status={valid_status:?} valid={valid} stack_status={stack_status:?} stack unavailable; validity does not establish visibility",
                        state.id
                    );
                }
            }
            state.dirty = false;
        }
    }
}

pub(crate) fn pump_queued_phone_book_prompt() {
    pump_phone_book();
}

pub(crate) fn open_registered_phone_app(app: PhoneApp) -> Result<(), i32> {
    let api = bridge().map_err(|_| VISE_ERR_UNAVAILABLE)?;
    let open = api.phone_open_app.ok_or(VISE_ERR_NOT_SUPPORTED)?;
    let name = match app {
        PhoneApp::Fappages => c"visf.fappages",
        PhoneApp::Pester => c"visf.pester",
        PhoneApp::Strangers => c"visf.strangers",
        PhoneApp::Rates => return Err(VISE_ERR_NOT_SUPPORTED),
    };
    let status = unsafe { open(api.ctx as *mut c_void, 0, name.as_ptr()) };
    if status == VISE_OK {
        Ok(())
    } else {
        Err(status)
    }
}

pub(crate) fn phone_open_retryable(status: i32) -> bool {
    status == VISE_ERR_NOT_FOUND || status == VISE_ERR_UNAVAILABLE
}

pub(crate) fn phone_home_has_focus() -> Result<bool, i32> {
    let api = bridge().map_err(|_| VISE_ERR_UNAVAILABLE)?;
    let snapshot = api.phone_screen_state.ok_or(VISE_ERR_NOT_SUPPORTED)?;
    let mut phone = PhoneScreenState::new();
    let status = unsafe { snapshot(api.ctx as *mut c_void, &mut phone) };
    if status != VISE_OK {
        return Err(status);
    }
    Ok(is_focused_phone_home(&phone))
}

fn is_focused_phone_home(phone: &PhoneScreenState) -> bool {
    phone.home_active != 0
        && phone.home_fill_active == 0
        && phone.native_overlay_busy == 0
        && matches!(phone.focused_app_kind, 1 | 3)
}

fn listing_diag_log_due(
    status: i32,
    generation: u64,
    previous: u64,
    last_log: u64,
    now: u64,
) -> bool {
    last_log == 0
        || (status == VISE_OK && generation != previous)
        || now.saturating_sub(last_log) >= 2_000
}

fn focused_phone_tile(grid: &PhoneGrid) -> Option<&PhoneTile> {
    usize::try_from(grid.focused_index)
        .ok()
        .filter(|&idx| idx < grid.count as usize)
        .and_then(|idx| grid.tiles.get(idx))
}

pub(crate) fn pump_listing_settings_diagnostics() {
    let until = LISTING_DIAG_UNTIL_MS.load(Ordering::Acquire);
    if until == 0 {
        return;
    }
    let now = crate::now_ms();
    if now >= until {
        LISTING_DIAG_UNTIL_MS.store(0, Ordering::Release);
        tracing::info!("intimacy[listing-settings-diag]: finished");
        return;
    }
    if now < LISTING_DIAG_NEXT_SAMPLE_MS.load(Ordering::Acquire) {
        return;
    }
    LISTING_DIAG_NEXT_SAMPLE_MS.store(now.saturating_add(200), Ordering::Release);
    let Ok(api) = bridge() else {
        LISTING_DIAG_UNTIL_MS.store(0, Ordering::Release);
        tracing::error!("intimacy[listing-settings-diag]: VISE bridge unavailable");
        return;
    };
    let Some(snapshot) = api.phone_screen_state else {
        LISTING_DIAG_UNTIL_MS.store(0, Ordering::Release);
        tracing::error!("intimacy[listing-settings-diag]: VISE phone_screen_state unavailable");
        return;
    };
    let mut phone = PhoneScreenState::new();
    let status = unsafe { snapshot(api.ctx as *mut c_void, &mut phone) };
    let last_log = LISTING_DIAG_LAST_LOG_MS.load(Ordering::Acquire);
    if !listing_diag_log_due(
        status,
        phone.home_change_generation,
        LISTING_DIAG_LAST_GENERATION.load(Ordering::Acquire),
        last_log,
        now,
    ) {
        return;
    }
    LISTING_DIAG_LAST_LOG_MS.store(now, Ordering::Release);
    if status != VISE_OK {
        tracing::warn!("intimacy[listing-settings-diag]: phone_screen_state status={status}");
        return;
    }
    LISTING_DIAG_LAST_GENERATION.store(phone.home_change_generation, Ordering::Release);
    let mut grid = PhoneGrid {
        size: std::mem::size_of::<PhoneGrid>() as u32,
        count: 0,
        list_changes: 0,
        focused_index: -1,
        inputs_enabled: 0,
        reserved: 0,
        tiles: [PhoneTile::default(); 64],
    };
    let grid_status = api
        .phone_grid_snapshot
        .map(|snapshot| unsafe { snapshot(api.ctx as *mut c_void, &mut grid) });
    tracing::info!(
        "intimacy[listing-settings-diag]: home={} fill={} overlay={} focus_kind={} focus_id={:#010x} tile_id={:#010x} slot={} generations=({},{},{}) grid_status={grid_status:?}",
        phone.home_active,
        phone.home_fill_active,
        phone.native_overlay_busy,
        phone.focused_app_kind,
        phone.focused_app_id,
        phone.focused_tile_id,
        phone.focused_slot,
        phone.home_fill_generation,
        phone.home_clear_generation,
        phone.home_change_generation
    );
    if grid_status == Some(VISE_OK) {
        if let Some(tile) = focused_phone_tile(&grid) {
            tracing::info!(
                "intimacy[listing-settings-diag]: grid count={} changes={} inputs={} focused={} app_id={:#010x} label={:#010x} icon={:#018x} enabled={}",
                grid.count,
                grid.list_changes,
                grid.inputs_enabled,
                grid.focused_index,
                tile.app_id,
                tile.label_hash,
                tile.icon_key,
                tile.enabled
            );
        } else {
            tracing::info!(
                "intimacy[listing-settings-diag]: grid count={} changes={} inputs={} focused={} (no focused tile)",
                grid.count,
                grid.list_changes,
                grid.inputs_enabled,
                grid.focused_index
            );
        }
    }
}

fn release_listing_settings(control: ListingSettingsControl, state: &mut ListingSettingsState) {
    let ctx = control.ctx as *mut c_void;
    if state.select_watched {
        let status = unsafe { (control.native.select_watch)(ctx, LISTING_ROW_SELECT, 0) };
        if status != VISE_OK && status != VISE_ERR_NOT_FOUND {
            tracing::warn!("intimacy[listing-settings]: release select status={status}");
        } else {
            state.select_watched = false;
        }
    }
    if state.text_overridden {
        let status = unsafe { (control.text_clear)(ctx, LISTING_ROW_LABEL) };
        if status != VISE_OK && status != VISE_ERR_NOT_FOUND {
            tracing::warn!("intimacy[listing-settings]: restore text status={status}");
        } else {
            state.text_overridden = false;
        }
    }
    state.saw_home_blur = false;
}

fn arm_listing_settings(
    control: ListingSettingsControl,
    state: &mut ListingSettingsState,
    now: u64,
) -> bool {
    let ctx = control.ctx as *mut c_void;
    let text = CString::new(crate::vise::i18n::translate_owned(LISTING_TEXT))
        .expect("listing settings text must not contain NUL bytes");
    let status = unsafe { (control.text_override)(ctx, LISTING_ROW_LABEL, text.as_ptr()) };
    if status != VISE_OK {
        tracing::error!("intimacy[listing-settings]: override text status={status}");
        return false;
    }
    state.text_overridden = true;
    let status = unsafe { (control.native.select_watch)(ctx, LISTING_ROW_SELECT, 1) };
    if status != VISE_OK {
        tracing::error!("intimacy[listing-settings]: watch select status={status}");
        release_listing_settings(control, state);
        return false;
    }
    state.select_watched = true;
    state.phase = ListingSettingsPhase::Armed;
    state.started_ms = now;
    tracing::info!(
        "intimacy[listing-settings]: clone focused; text override and select watch armed"
    );
    true
}

fn activate_listing_settings(state: &mut ListingSettingsState, now: u64) {
    state.phase = ListingSettingsPhase::Active;
    state.started_ms = now;
    state.tier = crate::ui::phone::fappages::lucia_listing_tier();
    tracing::info!(
        "intimacy[listing-settings]: clone launched tier={:?}",
        state.tier
    );
    crate::people::undress::request_toast("FAPPAGES", state.tier.status_label(), 4.0);
}

fn next_listing_tier(
    tier: crate::ui::phone::fappages::LuciaListingTier,
) -> crate::ui::phone::fappages::LuciaListingTier {
    use crate::ui::phone::fappages::LuciaListingTier;
    match tier {
        LuciaListingTier::Standard => LuciaListingTier::VipHighRoller,
        LuciaListingTier::VipHighRoller => LuciaListingTier::Paused,
        LuciaListingTier::Paused => LuciaListingTier::Standard,
    }
}

fn listing_tier_after_presses(
    mut tier: crate::ui::phone::fappages::LuciaListingTier,
    count: u32,
) -> crate::ui::phone::fappages::LuciaListingTier {
    for _ in 0..count % 3 {
        tier = next_listing_tier(tier);
    }
    tier
}

fn listing_settings_failed(control: ListingSettingsControl, state: &mut ListingSettingsState) {
    release_listing_settings(control, state);
    state.phase = ListingSettingsPhase::Blocked;
    crate::people::undress::request_toast(
        "FAPPAGES",
        "Rate settings unavailable. Use your listing in Fappages.",
        5.0,
    );
}

pub(crate) fn pump_listing_settings(desired: bool) {
    let Ok(api) = bridge() else { return };
    let (Some(native), Some(snapshot)) = (api.listing_settings, api.phone_screen_state) else {
        if desired && !LISTING_SETTINGS_UNSUPPORTED_LOGGED.swap(true, Ordering::AcqRel) {
            tracing::error!("intimacy[listing-settings]: required VISE phone APIs unavailable");
            crate::people::undress::request_toast(
                "FAPPAGES",
                "Rate settings unavailable. Use your listing in Fappages.",
                5.0,
            );
        }
        return;
    };
    let Ok(mut state) = LISTING_SETTINGS.lock() else {
        tracing::error!("intimacy[listing-settings]: state mutex poisoned");
        return;
    };
    let ctx = api.ctx as *mut c_void;
    let control = ListingSettingsControl {
        ctx: api.ctx,
        native,
        text_override: api.text_override,
        text_clear: api.text_clear,
    };
    if matches!(
        state.phase,
        ListingSettingsPhase::Idle | ListingSettingsPhase::Blocked
    ) && (state.select_watched || state.text_overridden)
    {
        release_listing_settings(control, &mut state);
        if state.select_watched || state.text_overridden {
            return;
        }
    }
    if !desired {
        if state.phase != ListingSettingsPhase::Idle {
            release_listing_settings(control, &mut state);
            state.phase = ListingSettingsPhase::Idle;
        }
        if state.id != 0 {
            let status = unsafe { (api.phone_app_remove)(ctx, state.id) };
            if status == VISE_OK || status == VISE_ERR_NOT_FOUND {
                tracing::info!(
                    "intimacy[listing-settings]: removed clone id={:#010x}",
                    state.id
                );
                state.id = 0;
            } else {
                tracing::warn!("intimacy[listing-settings]: remove clone status={status}");
            }
        }
        return;
    }
    let now = crate::now_ms();
    if state.id == 0 {
        if now < state.retry_ms {
            return;
        }
        let first_attempt = state.retry_ms == 0;
        state.retry_ms = now.saturating_add(10_000);
        let label = CString::new(crate::vise::i18n::translate_owned("Fappages Rates"))
            .expect("listing app label must not contain NUL bytes");
        let mut id = 0;
        let status = unsafe {
            (native.add_clone)(
                ctx,
                c"visf.fappages.rates".as_ptr(),
                label.as_ptr(),
                SETTINGS_APP_ICON,
                SETTINGS_APP_ID,
                &mut id,
            )
        };
        if (status != VISE_OK && status != VISE_ERR_UNAVAILABLE) || id == 0 {
            tracing::warn!(
                "intimacy[listing-settings]: register clone status={status} id={id:#010x}"
            );
            if first_attempt {
                crate::people::undress::request_toast(
                    "FAPPAGES",
                    "Rate settings unavailable. Use your listing in Fappages.",
                    5.0,
                );
            }
            return;
        }
        state.id = id;
        tracing::info!(
            "intimacy[listing-settings]: registered clone id={id:#010x} stock={SETTINGS_APP_ID:#010x}"
        );
    }
    let mut opened = 0;
    let status = unsafe { (api.phone_app_poll)(ctx, state.id, &mut opened) };
    if status != VISE_OK {
        tracing::warn!("intimacy[listing-settings]: poll clone status={status}");
        release_listing_settings(control, &mut state);
        state.phase = ListingSettingsPhase::Idle;
        if status == VISE_ERR_NOT_FOUND {
            state.id = 0;
        }
        return;
    }
    let mut phone = PhoneScreenState::new();
    let status = unsafe { snapshot(ctx, &mut phone) };
    if status != VISE_OK || phone.home_active == 0 {
        if state.phase == ListingSettingsPhase::Active {
            tracing::warn!(
                "intimacy[listing-settings]: phone closed or state unavailable status={status}"
            );
        }
        release_listing_settings(control, &mut state);
        state.phase = ListingSettingsPhase::Idle;
        return;
    }
    let clone_focused = phone.focused_app_kind == 1 && phone.focused_app_id == state.id;
    if opened == state.id {
        if state.phase != ListingSettingsPhase::Armed {
            tracing::warn!(
                "intimacy[listing-settings]: clone launch not armed; leaving stock settings unchanged"
            );
            listing_settings_failed(control, &mut state);
            return;
        }
        activate_listing_settings(&mut state, now);
    }
    match state.phase {
        ListingSettingsPhase::Idle if clone_focused => {
            if !arm_listing_settings(control, &mut state, now) {
                listing_settings_failed(control, &mut state);
            }
        }
        ListingSettingsPhase::Armed if !clone_focused && phone.focused_app_kind != 0 => {
            release_listing_settings(control, &mut state);
            state.phase = ListingSettingsPhase::Idle;
        }
        ListingSettingsPhase::Armed
            if !clone_focused && now.saturating_sub(state.started_ms) >= 2_000 =>
        {
            tracing::warn!("intimacy[listing-settings]: clone focus lost without a launch");
            release_listing_settings(control, &mut state);
            state.phase = ListingSettingsPhase::Blocked;
        }
        ListingSettingsPhase::Blocked if phone.focused_app_kind != 0 => {
            state.phase = ListingSettingsPhase::Idle;
        }
        ListingSettingsPhase::Active => {
            if phone.focused_app_kind == 0 {
                state.saw_home_blur = true;
            } else if (state.saw_home_blur || !clone_focused)
                && now.saturating_sub(state.started_ms) >= 200
            {
                tracing::info!(
                    "intimacy[listing-settings]: returned to phone home; restoring stock rows"
                );
                release_listing_settings(control, &mut state);
                state.phase = ListingSettingsPhase::Idle;
                return;
            }
            if !state.saw_home_blur && now.saturating_sub(state.started_ms) >= 2_000 {
                tracing::warn!("intimacy[listing-settings]: clone did not leave home");
                listing_settings_failed(control, &mut state);
                return;
            }
            let mut count = 0;
            let status = unsafe { (native.select_poll)(ctx, LISTING_ROW_SELECT, &mut count) };
            if status != VISE_OK {
                tracing::error!("intimacy[listing-settings]: poll select status={status}");
                listing_settings_failed(control, &mut state);
                return;
            }
            if count != 0 {
                state.tier = listing_tier_after_presses(state.tier, count);
                crate::ui::phone::fappages::queue_lucia_listing_tier(state.tier);
                tracing::info!(
                    "intimacy[listing-settings]: presses={count} tier={:?}",
                    state.tier
                );
            }
        }
        _ => {}
    }
}

pub(crate) fn shutdown_listing_settings() {
    pump_listing_settings(false);
}

/// Synchronizes the plugin-wide targeted-person prompt on the VISE script thread.
pub(crate) fn pump_targeted_prompt(label: Option<&str>) {
    let Ok(api) = bridge() else {
        tracing::error!("intimacy[VISE]: targeted prompt bridge unavailable");
        TARGETED_PROMPT_TRIGGERED.store(false, Ordering::Release);
        return;
    };
    let Ok(mut state) = TARGETED_PROMPT.lock() else {
        tracing::error!("intimacy[VISE]: targeted prompt state mutex poisoned");
        return;
    };
    // INPUT_CONTEXT_Y / A are also choice slots 3 / 1, so hide the targeted prompt while a choice owns them.
    // A vanilla context prompt (typically a hold-to-activate "press and hold F" action) uses the
    // same physical key: yield completely so the native hold can complete and no input lock is
    // installed on INPUT_ENTER / INPUT_PICKUP. Hiding our entry here also clears
    // TARGETED_PROMPT_ACTIVE, which is what gates that lock in `hook_control_update`.
    let action = targeted_prompt_action(label);
    let choice_owns = choice_owns_context_keys();
    let native_occupied = crate::ui::prompt::native_context_prompt_occupied();
    // Scene prompts own INPUT_CONTEXT_A / X / B (`ScenePromptSlot`) and are pumped before this
    // function in `pump_vise_game_ui`. A lingering targeted-person entry on INPUT_CONTEXT_Y
    // would otherwise reappear alongside the scene prompts (and further crowd the native stack).
    // In the three clubs, Lucia's clock-in / stage-show prompt owns the same INPUT_CONTEXT_Y slot;
    // once she is working, Jason's "Flirt (<club>)" entry must stay down even when he walks away
    // from her pole. Lucia's own targeted "Offer Private Dance" / "Dance with Her or Swap Shift"
    // entries belong to `ClubPrivateDance` and stay visible.
    let flirt_yields_to_club = crate::interaction::target::is_owned_by(
        crate::interaction::target::TargetedOwner::StreetFlirt,
    ) && (crate::ambient::npc::lucia_stage::owns_prompts()
        || crate::interaction::strip_club::is_lucia_working()
        || crate::interaction::strip_club::owns_escort_prompts());
    // Jason's "Have Lucia Join This Dancer" entry belongs to `LuciaStage` and shares the Y
    // slot with Lucia's stage controls; it must survive while her on-shift prompts are up.
    let hidden = crate::is_scene_active()
        || (crate::ambient::npc::lucia_stage::owns_prompts()
            && !crate::interaction::target::is_owned_by(
                crate::interaction::target::TargetedOwner::LuciaStage,
            ))
        || flirt_yields_to_club
        || targeted_prompt_hidden(choice_owns, native_occupied);
    let localized = if hidden {
        None
    } else {
        label.map(localized_prompt_label)
    };
    match localized.as_deref() {
        None => {
            if state.id != 0 {
                let status = unsafe { (api.prompt_hide)(api.ctx as *mut c_void, state.id) };
                if !vise_hide_settled(status) {
                    tracing::warn!(
                        "intimacy[VISE]: targeted prompt_hide({}) status={status}; keeping ID for retry",
                        state.id
                    );
                    TARGETED_PROMPT_ACTION.store(CONTROL_TARGETED_PERSON, Ordering::Release);
                    TARGETED_PROMPT_TRIGGERED.store(false, Ordering::Release);
                    TARGETED_PROMPT_ACTIVE.store(false, Ordering::Release);
                    return;
                }
                state.id = 0;
            }
            state.label.clear();
            TARGETED_PROMPT_ACTION.store(CONTROL_TARGETED_PERSON, Ordering::Release);
            TARGETED_PROMPT_TRIGGERED.store(false, Ordering::Release);
            TARGETED_PROMPT_ACTIVE.store(false, Ordering::Release);
        }
        Some(label) => {
            if state.id == 0
                || state.label != label
                || TARGETED_PROMPT_ACTION.load(Ordering::Acquire) != action
            {
                if state.id != 0 {
                    let status = unsafe { (api.prompt_hide)(api.ctx as *mut c_void, state.id) };
                    if !vise_hide_settled(status) {
                        tracing::warn!(
                            "intimacy[VISE]: targeted prompt_hide({}) status={status}; deferring relabel",
                            state.id
                        );
                        TARGETED_PROMPT_TRIGGERED.store(false, Ordering::Release);
                        return;
                    }
                    state.id = 0;
                }
                let Ok(text) = CString::new(label) else {
                    tracing::error!("intimacy[VISE]: targeted prompt contains invalid text");
                    return;
                };
                let mut id = 0;
                let status = unsafe {
                    (api.prompt_show_for)(api.ctx as *mut c_void, text.as_ptr(), action, &mut id)
                };
                if status != VISE_OK || id == 0 {
                    tracing::error!(
                        "intimacy[VISE]: targeted prompt_show_for status={status}, id={id}"
                    );
                    return;
                }
                state.id = id;
                state.label.clear();
                state.label.push_str(label);
                TARGETED_PROMPT_ACTION.store(action, Ordering::Release);
                TARGETED_PROMPT_ACTIVE.store(true, Ordering::Release);
            }
            let mut pressed = 0;
            let status =
                unsafe { (api.prompt_pressed)(api.ctx as *mut c_void, state.id, &mut pressed) };
            if status == VISE_OK {
                if pressed != 0 {
                    TARGETED_PROMPT_TRIGGERED.store(true, Ordering::Release);
                }
            } else {
                tracing::warn!(
                    "intimacy[VISE]: targeted prompt_pressed({}) status={status}",
                    state.id
                );
            }
        }
    }
    static LAST_TARGETED_DIAG_MS: AtomicU64 = AtomicU64::new(0);
    let now = crate::now_ms();
    if now.saturating_sub(LAST_TARGETED_DIAG_MS.load(Ordering::Relaxed)) >= 2_000 {
        LAST_TARGETED_DIAG_MS.store(now, Ordering::Relaxed);
        tracing::info!(
            "intimacy[targeted-diag]: raw={label:?} action={action:#010x} hidden={hidden} choice_owns={choice_owns} native_occupied={native_occupied} id={} shown={:?} registered_action={:#010x}",
            state.id,
            state.label,
            TARGETED_PROMPT_ACTION.load(Ordering::Acquire)
        );
    }
}

pub(crate) fn take_targeted_prompt_triggered() -> bool {
    TARGETED_PROMPT_TRIGGERED.swap(false, Ordering::AcqRel)
}

pub(crate) fn clear_targeted_prompt_triggered() {
    TARGETED_PROMPT_TRIGGERED.store(false, Ordering::Release);
}

pub(crate) fn targeted_prompt_active() -> bool {
    TARGETED_PROMPT_ACTIVE.load(Ordering::Acquire)
}

/// True when `text` is the currently displayed label of any VISF-owned VISE prompt.
/// Used by the native prompt-manager scanner so our own prompts are never mistaken for a
/// vanilla context-prompt conflict on `INPUT_CONTEXT_Y`.
pub(crate) fn vise_prompt_label_matches(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    if TARGETED_PROMPT
        .lock()
        .is_ok_and(|state| state.id != 0 && state.label == text)
    {
        return true;
    }
    if MANAGED_PROMPTS.lock().is_ok_and(|prompts| {
        prompts
            .iter()
            .any(|state| state.id != 0 && state.label == text)
    }) {
        return true;
    }
    if SCENE_PROMPTS.lock().is_ok_and(|prompts| {
        prompts
            .iter()
            .any(|state| state.id != 0 && state.label == text)
    }) {
        return true;
    }
    PHONE_PROMPT
        .lock()
        .is_ok_and(|state| state.id != 0 && state.label == text)
}

/// Pure decision helper: a vanilla context prompt (usually hold-to-activate) shares the physical
/// key with the targeted-person entry. Vanilla wins — hide our entry and leave its input unlocked.
#[inline]
pub(crate) fn targeted_prompt_hidden(
    choice_owns_context_keys: bool,
    native_context_occupied: bool,
) -> bool {
    choice_owns_context_keys || native_context_occupied
}

/// `Send <Name> Home` is fixed on `INPUT_CONTEXT_Y` (F / Y). The companion outfit-cycle
/// ("Strip Top" / "Strip Naked" / "Put Outfit Back On") entry shares the target-lock HUD,
/// where the native UI already claims X and B, so it uses the free `INPUT_CONTEXT_A` button
/// instead. Normal StreetFlirt / ClubPrivateDance entries keep `INPUT_CONTEXT_Y`.
fn targeted_prompt_action(label: Option<&str>) -> u32 {
    match label {
        // Accept both the English keys and their zh-CN translations in case a caller
        // localized before handing the label to the VISE pump.
        Some(
            "Strip Top" | "Strip Naked" | "Put Outfit Back On" | "脱去上衣" | "脱去衣服"
            | "重新穿好衣服",
        ) => CONTROL_OUTFIT_CYCLE,
        _ => CONTROL_TARGETED_PERSON,
    }
}

pub(crate) fn set_managed_prompt(prompt: ManagedPrompt, label: Option<&str>) -> Result<(), i32> {
    let Ok(mut prompts) = MANAGED_PROMPTS.lock() else {
        tracing::error!("intimacy[VISE]: managed prompt state mutex poisoned");
        return Err(-2);
    };
    let state = &mut prompts[prompt as usize];
    let allow_during_lock = managed_prompt_allows_lock(prompt, label);
    state.allow_during_lock = allow_during_lock;
    let localized = label.map(localized_prompt_label);
    let label = localized.as_deref().unwrap_or("");
    if state.desired == label {
        return Ok(());
    }
    MANAGED_PROMPT_TRIGGERED.fetch_and(!prompt.bit(), Ordering::AcqRel);
    state.desired.clear();
    state.desired.push_str(label);
    MANAGED_PROMPT_DIRTY.fetch_or(prompt.bit(), Ordering::Release);
    if label.is_empty() {
        MANAGED_PROMPT_ACTIVE.fetch_and(!prompt.bit(), Ordering::AcqRel);
    } else {
        MANAGED_PROMPT_ACTIVE.fetch_or(prompt.bit(), Ordering::Release);
    }
    Ok(())
}

pub(crate) fn pump_managed_prompts() {
    let Ok(api) = bridge() else {
        return;
    };
    let dirty = MANAGED_PROMPT_DIRTY.swap(0, Ordering::AcqRel);
    for index in 0..MANAGED_PROMPT_COUNT {
        let bit = 1u16 << index;
        let Ok(prompts) = MANAGED_PROMPTS.lock() else {
            return;
        };
        let state = prompts[index].clone();
        drop(prompts);
        let prompt = ManagedPrompt::from_index(index);
        let action = prompt.action();

        // Managed prompts are registered on INPUT_CONTEXT_Y / X / B — exactly the choice
        // slots 2..4. A choice dialog takes priority over all of them (and over scene prompts).
        let desired = if choice_owns_context_keys() {
            ""
        } else {
            effective_managed_label(
                &state,
                crate::is_scene_active(),
                crate::followup_lock_blocked(),
            )
        };
        if index == ManagedPrompt::SendHome as usize {
            static LAST_SEND_HOME_DIAG_MS: AtomicU64 = AtomicU64::new(0);
            let now = crate::now_ms();
            if (!desired.is_empty() || !state.desired.is_empty())
                && now.saturating_sub(LAST_SEND_HOME_DIAG_MS.load(Ordering::Relaxed)) >= 2_000
            {
                LAST_SEND_HOME_DIAG_MS.store(now, Ordering::Relaxed);
                tracing::info!(
                    "intimacy[send-home-diag]: desired={desired:?} state_desired={:?} label={:?} id={} action={action:#010x} allow_lock={} choice_owns={} lock_blocked={} scene={} reconcile={}",
                    state.desired,
                    state.label,
                    state.id,
                    state.allow_during_lock,
                    choice_owns_context_keys(),
                    crate::followup_lock_blocked(),
                    crate::is_scene_active(),
                    managed_prompt_needs_reconcile(&state, desired, dirty & bit != 0)
                        || (state.id != 0 && state.action != action)
                );
            }
        }
        if managed_prompt_needs_reconcile(&state, desired, dirty & bit != 0)
            || (state.id != 0 && state.action != action)
        {
            if desired.is_empty() {
                MANAGED_PROMPT_TRIGGERED.fetch_and(!bit, Ordering::AcqRel);
                if state.id != 0 {
                    let status = unsafe { (api.prompt_hide)(api.ctx as *mut c_void, state.id) };
                    if !vise_hide_settled(status) {
                        tracing::warn!(
                            "intimacy[VISE]: managed prompt_hide({}) status={status}; keeping ID for retry",
                            state.id
                        );
                        MANAGED_PROMPT_DIRTY.fetch_or(bit, Ordering::Release);
                        continue;
                    }
                }
                if let Ok(mut prompts) = MANAGED_PROMPTS.lock() {
                    let current = &mut prompts[index];
                    if current.id == state.id {
                        current.id = 0;
                        current.action = 0;
                        current.label.clear();
                    }
                }
                continue;
            }
            if state.id == 0 || state.action != action || state.label != desired {
                if state.id != 0 {
                    let status = unsafe { (api.prompt_hide)(api.ctx as *mut c_void, state.id) };
                    if !vise_hide_settled(status) {
                        tracing::warn!(
                            "intimacy[VISE]: managed prompt_hide({}) status={status}; deferring relabel",
                            state.id
                        );
                        MANAGED_PROMPT_DIRTY.fetch_or(bit, Ordering::Release);
                        continue;
                    }
                }
                let Ok(text) = CString::new(desired) else {
                    MANAGED_PROMPT_DIRTY.fetch_or(bit, Ordering::Release);
                    continue;
                };
                let mut id = 0;
                let status = unsafe {
                    (api.prompt_show_for)(api.ctx as *mut c_void, text.as_ptr(), action, &mut id)
                };
                if status != VISE_OK || id == 0 {
                    tracing::error!(
                        "intimacy[VISE]: managed prompt_show_for {index} status={status}, id={id}"
                    );
                    MANAGED_PROMPT_DIRTY.fetch_or(bit, Ordering::Release);
                    continue;
                }
                if let Ok(mut prompts) = MANAGED_PROMPTS.lock() {
                    let current = &mut prompts[index];
                    if current.id == state.id {
                        current.id = id;
                        current.action = action;
                        current.label.clear();
                        current.label.push_str(desired);
                    }
                }
            }
        }
        let Some(id) = MANAGED_PROMPTS
            .lock()
            .ok()
            .map(|prompts| prompts[index].id)
            .filter(|id| *id != 0)
        else {
            continue;
        };
        let mut pressed = 0;
        let status = unsafe { (api.prompt_pressed)(api.ctx as *mut c_void, id, &mut pressed) };
        if status == VISE_OK {
            if pressed != 0 {
                MANAGED_PROMPT_TRIGGERED.fetch_or(bit, Ordering::Release);
            }
        } else {
            tracing::warn!("intimacy[VISE]: managed prompt_pressed({id}) status={status}");
        }
    }
}

pub(crate) fn take_managed_prompt(prompt: ManagedPrompt) -> bool {
    let bit = prompt.bit();
    let allow_during_lock = MANAGED_PROMPTS
        .lock()
        .ok()
        .is_some_and(|prompts| prompts[prompt as usize].allow_during_lock);
    if crate::is_scene_active() || (crate::followup_lock_blocked() && !allow_during_lock) {
        MANAGED_PROMPT_TRIGGERED.fetch_and(!bit, Ordering::AcqRel);
        return false;
    }
    (MANAGED_PROMPT_TRIGGERED.fetch_and(!bit, Ordering::AcqRel) & bit) != 0
}

pub(crate) fn managed_prompt_active(prompt: ManagedPrompt) -> bool {
    let allow_during_lock = MANAGED_PROMPTS
        .lock()
        .ok()
        .is_some_and(|prompts| prompts[prompt as usize].allow_during_lock);
    !crate::is_scene_active()
        && (!crate::followup_lock_blocked() || allow_during_lock)
        && (MANAGED_PROMPT_ACTIVE.load(Ordering::Acquire) & prompt.bit()) != 0
}

pub(crate) fn reset_managed_prompt(prompt: ManagedPrompt) {
    MANAGED_PROMPT_TRIGGERED.fetch_and(!prompt.bit(), Ordering::AcqRel);
}

/// Diagnostic snapshot of the VISE-managed `Send <Name> Home` prompt, so lock-diag can tell
/// whether the entry was never requested, suppressed by the followup/choice arbitration, or
/// shown with no visible id.
pub(crate) fn diagnostic_send_home_prompt() -> (String, String, u32, u32, bool, bool) {
    let state = MANAGED_PROMPTS
        .lock()
        .ok()
        .map(|prompts| prompts[ManagedPrompt::SendHome as usize].clone());
    match state {
        Some(state) => (
            state.desired,
            state.label,
            state.id,
            state.action,
            state.allow_during_lock,
            choice_owns_context_keys(),
        ),
        None => (
            String::new(),
            String::new(),
            0,
            0,
            false,
            choice_owns_context_keys(),
        ),
    }
}

/// Diagnostic snapshot of any VISE-managed prompt: desired/localized label, handle, control
/// action, lock exemption and whether the current pressed latch is set.
pub(crate) fn diagnostic_managed_prompt(
    prompt: ManagedPrompt,
) -> (String, String, u32, u32, bool, bool) {
    let state = MANAGED_PROMPTS
        .lock()
        .ok()
        .map(|prompts| prompts[prompt as usize].clone());
    match state {
        Some(state) => {
            let triggered = (MANAGED_PROMPT_TRIGGERED.load(Ordering::Acquire) & prompt.bit()) != 0;
            (
                state.desired,
                state.label,
                state.id,
                state.action,
                state.allow_during_lock,
                triggered,
            )
        }
        None => (String::new(), String::new(), 0, 0, false, false),
    }
}

/// Queues a choice dialog rendered entirely with the game's own native UI: `group_show` draws the
/// A/X/Y/B prompt rows (non-full-screen, keycaps/icons drawn by the game itself) and `notice_show`
/// (TIP) draws the heading + body line. Answers are captured by VISF's own per-frame keyboard/
/// gamepad latch (`sample_choice_input`), bypassing the prompt manager's `_UI_PROMPT_IS_JUST_PRESSED`
/// chain that LARP/VODKA M&K hooks don't feed. No full-screen art, no white screen, no self-drawn
/// choice panel, no private hook — so it cannot collide with other VISE plugins. The frozen state
/// is shown by the game's own `HUD_PauseMenu` post-effect (see `choice_blur_desired`), not by a
/// self-drawn overlay that could cover the prompt rows.
pub(crate) fn request_choice(
    title: &str,
    body: &str,
    answers: &[&str],
) -> Result<(), &'static str> {
    if answers.is_empty() || answers.len() > 4 {
        return Err("group must have one to four choices");
    }
    let heading = if title.trim().is_empty() {
        "CHOICE"
    } else {
        title
    };
    let line = if body.trim().is_empty() {
        heading.to_owned()
    } else if heading.trim().is_empty() || heading == "CHOICE" {
        body.to_owned()
    } else {
        format!("{heading}: {body}")
    };
    let Ok(mut state) = CHOICE_STATE.lock() else {
        return Err("choice state mutex poisoned");
    };
    state.pending = Some(ChoiceRequest {
        body: line,
        buttons: answers.iter().map(|answer| (*answer).to_owned()).collect(),
    });
    Ok(())
}

pub(crate) fn request_close_choice() {
    CHOICE_CLOSE_PENDING.store(true, Ordering::Release);
}

pub(crate) fn choice_busy() -> bool {
    CHOICE_STATE
        .lock()
        .is_ok_and(|state| state.group_id != 0 || state.pending.is_some())
        || CHOICE_CLOSE_PENDING.load(Ordering::Acquire)
        || CHOICE_SELECTED_SLOT.load(Ordering::Acquire) != 0
}

pub(crate) fn has_choice_work() -> bool {
    choice_busy()
}

/// True while the choice dialog must exclusively own INPUT_CONTEXT_A/X/Y/B. VISF's own
/// `prompt_show_for` prompts use exactly those actions (managed prompts = X/Y/B, targeted =
/// Y, phone = CELLPHONE_SELECT), so they are suppressed from the moment a choice is queued
/// until a short grace period after it closes.
fn choice_owns_context_keys() -> bool {
    choice_busy() || crate::now_ms() < CHOICE_RELEASE_UNTIL_MS.load(Ordering::Acquire)
}

/// True when every VISF prompt that could share the A/X/Y/B context actions is hidden.
/// VISE's `group_show` has no exclusivity check — it just registers one prompt per choice on
/// the shared prompt manager — so we do our own clearance before opening a group.
fn vise_prompts_clear() -> bool {
    if !MANAGED_PROMPTS
        .lock()
        .is_ok_and(|prompts| prompts.iter().all(|state| state.id == 0))
    {
        return false;
    }
    if !SCENE_PROMPTS
        .lock()
        .is_ok_and(|prompts| prompts.iter().all(|state| state.id == 0))
    {
        return false;
    }
    TARGETED_PROMPT.lock().is_ok_and(|state| state.id == 0)
        && PHONE_PROMPT.lock().is_ok_and(|state| state.id == 0)
}

/// Read-only observation of any prompt still registered on the title's prompt manager
/// (game-native or another VISE plugin). VISE exposes no API to close someone else's prompt,
/// so this is reported rather than forcibly removed; VISF's input lock keeps such a prompt
/// from stealing the choice answer.
fn log_external_prompt_stack(api: &GroupApi, group_id: u32) {
    let Some(snapshot) = api.stack_snapshot else {
        return;
    };
    let mut stack = PromptStack {
        size: std::mem::size_of::<PromptStack>() as u32,
        count: 0,
        truncated: 0,
        reserved: 0,
        hashes: [0; 16],
    };
    let status = unsafe { snapshot(api.ctx, 250, &mut stack) };
    if status != VISE_OK {
        tracing::info!(
            "intimacy[VISE]: choice exclusive group={group_id} external_prompt_stack=unavailable({status})"
        );
        return;
    }
    let count = (stack.count as usize).min(stack.hashes.len());
    tracing::info!(
        "intimacy[VISE]: choice exclusive group={group_id} external_prompt_stack=[{:08x?}] truncated={}",
        &stack.hashes[..count],
        stack.truncated
    );
}

/// Captures one choice answer from VISF's own per-frame keyboard/gamepad latch, keeping the native
/// A/X/Y/B <-> runner keycap correspondence on both device types and allowing mid-dialog device
/// switches. Runs on the game frame thread; never invokes game natives.
///
/// Rather than relying on a precise rising edge (which other input hooks — Kerosene, ViceHook,
/// vise-menu — can swallow on the frame it matters), this accepts a slot as soon as ANY key bound
/// to its pad control, or the pad button itself, is held. Slots already held when the group opened
/// are armed out until released, so opening a dialog cannot self-confirm.
pub(crate) fn sample_choice_input(keys: &crate::KeyLatch, pad: &crate::input::gamepad::PadState) {
    if CHOICE_CLOSE_PENDING.load(Ordering::Acquire)
        || CHOICE_SELECTED_SLOT.load(Ordering::Acquire) != 0
    {
        return;
    }
    let (group_id, count) = CHOICE_STATE
        .lock()
        .ok()
        .map(|state| {
            if state.group_id != 0 {
                (state.group_id, state.choice_count)
            } else {
                (0, 0)
            }
        })
        .unwrap_or((0, 0));
    if count == 0 {
        CHOICE_INPUT_ARM_GROUP.store(0, Ordering::Release);
        CHOICE_INPUT_BLOCKED.store(0, Ordering::Release);
        return;
    }
    // Only read the keys while VISF has no other prompt registered on the same context
    // actions; otherwise a shared gesture could be consumed by both paths.
    if !vise_prompts_clear() {
        return;
    }
    let map = crate::input::keybinds::icon_map();
    // Same modifier exclusion as `PadState::bind_pressed_ex`: a held LB/RB means the buttons
    // belong to a scene modifier, not to a choice confirm.
    let exclude = crate::input::gamepad::BTN_LB | crate::input::gamepad::BTN_RB;
    let pad_blocked = pad.any_held(exclude);
    let mut held_mask = 0u32;
    for slot in 0..count.min(CHOICE_PAD_BUTTONS.len()) {
        let btn = CHOICE_PAD_BUTTONS[slot];
        let mut held = !pad_blocked && pad.held(btn);
        for &vk in map.pad_btn_vks(btn) {
            if vk > 0 && vk <= 254 && keys.held(vk) {
                held = true;
                break;
            }
        }
        if held {
            held_mask |= 1u32 << slot;
        }
    }
    if CHOICE_INPUT_ARM_GROUP.load(Ordering::Acquire) != group_id {
        // First frame of a new group: whatever is held right now must be released first.
        CHOICE_INPUT_BLOCKED.store(held_mask, Ordering::Release);
        CHOICE_INPUT_ARM_GROUP.store(group_id, Ordering::Release);
        let bindings: Vec<String> = (0..count.min(CHOICE_PAD_BUTTONS.len()))
            .map(|slot| {
                let vks = map.pad_btn_vks(CHOICE_PAD_BUTTONS[slot]);
                format!(
                    "slot{}={:x?}",
                    slot + 1,
                    vks.iter()
                        .copied()
                        .take_while(|&vk| vk != 0)
                        .collect::<Vec<_>>()
                )
            })
            .collect();
        tracing::info!(
            "intimacy[VISE]: choice keys group={group_id} map=[{}] held_at_open={held_mask:#x}",
            bindings.join(", ")
        );
        return;
    }
    let blocked = CHOICE_INPUT_BLOCKED.load(Ordering::Acquire) & held_mask;
    CHOICE_INPUT_BLOCKED.store(blocked, Ordering::Release);
    let fresh = held_mask & !blocked;
    if fresh == 0 {
        return;
    }
    let slot = fresh.trailing_zeros() as usize;
    let btn = CHOICE_PAD_BUTTONS[slot];
    let source = if !pad_blocked && pad.held(btn) {
        "gamepad"
    } else {
        "keyboard"
    };
    let chosen = (slot + 1) as u8;
    if CHOICE_SELECTED_SLOT
        .compare_exchange(0, chosen, Ordering::AcqRel, Ordering::Acquire)
        .is_ok()
    {
        tracing::info!("intimacy[VISE]: choice input slot={chosen} source={source}");
    }
}

/// Opens and closes native VISE choice groups/prompts exclusively on the script thread.
pub(crate) fn pump_choice() -> Option<u8> {
    let api = match bridge() {
        Ok(api) => api,
        Err(reason) => {
            tracing::error!("intimacy[VISE]: choice bridge unavailable: {reason}");
            if let Ok(mut state) = CHOICE_STATE.lock() {
                if state.group_id == 0 {
                    state.pending = None;
                    CHOICE_CLOSE_PENDING.store(false, Ordering::Release);
                    CHOICE_SELECTED_SLOT.store(0, Ordering::Release);
                }
            }
            return None;
        }
    };
    pump_choice_with(
        &CHOICE_STATE,
        &CHOICE_CLOSE_PENDING,
        &CHOICE_SELECTED_SLOT,
        api.notice_show,
        api.notice_cancel,
        GroupApi {
            ctx: api.ctx as *mut c_void,
            show: api.group_show,
            close: api.group_close,
            stack_snapshot: api.prompt_stack_snapshot,
        },
    )
}

fn pump_choice_with(
    state: &Mutex<ChoiceState>,
    close_pending: &AtomicBool,
    selected_slot: &AtomicU8,
    notice_show: NoticeShow,
    notice_cancel: Option<NoticeCancel>,
    api: GroupApi,
) -> Option<u8> {
    if close_pending.load(Ordering::Acquire) {
        let (group_id, notice_id) = state
            .lock()
            .ok()
            .map(|s| (s.group_id, s.notice_id))
            .unwrap_or((0, 0));
        if group_id != 0 {
            let status = unsafe { (api.close)(api.ctx, group_id) };
            if status != VISE_OK && status != VISE_ERR_NOT_FOUND {
                tracing::warn!("intimacy[VISE]: group_close({group_id}) status={status}");
                return None;
            }
        }
        dismiss_choice_notice(notice_cancel, api.ctx, notice_id);
        if let Ok(mut s) = state.lock() {
            if s.group_id == group_id {
                *s = ChoiceState::new();
            }
        }
        selected_slot.store(0, Ordering::Release);
        close_pending.store(false, Ordering::Release);
        arm_choice_release_grace();
        return None;
    }
    let mut group_id = state.lock().ok().map(|s| s.group_id)?;
    if group_id == 0 {
        // `pump_vise_game_ui` reconciles every VISF prompt before it calls this pump, so the
        // clearance normally completes on the very first frame. If it did not, keep the request
        // queued rather than stacking our A/X/Y/B prompts on top of prompts that still own them.
        if !vise_prompts_clear() {
            let now = crate::now_ms();
            let at = CHOICE_CLEAR_LOG_AT.load(Ordering::Relaxed);
            if now >= at {
                CHOICE_CLEAR_LOG_AT.store(now.saturating_add(1_000), Ordering::Relaxed);
                tracing::info!("intimacy[VISE]: choice group deferred until context prompts clear");
            }
            return None;
        }
        let Some(request) = state.lock().ok()?.pending.clone() else {
            return None;
        };
        let choices: Vec<CString> = request
            .buttons
            .into_iter()
            .map(|text| CString::new(text.replace('\0', "")).expect("NUL removed"))
            .collect();
        let choice_ptrs: Vec<_> = choices.iter().map(|text| text.as_ptr()).collect();
        let heading = CString::new("").expect("NUL removed");
        let status = unsafe {
            (api.show)(
                api.ctx,
                heading.as_ptr(),
                choice_ptrs.as_ptr(),
                choice_ptrs.len() as u32,
                &mut group_id,
            )
        };
        if status != VISE_OK || group_id == 0 {
            tracing::error!(
                "intimacy[VISE]: group_show status={status}, group_id={group_id}; keeping choice request for retry"
            );
            return None;
        }
        // Only consume the request once a group handle actually exists. A transient
        // UNAVAILABLE / OUT_OF_MEMORY must not drop the player's pending choice.
        if let Ok(mut s) = state.lock() {
            if s.group_id == 0 {
                s.pending = None;
            }
        }
        let mut notice_id = 0;
        let line = CString::new(request.body.replace('\0', "")).ok();
        let title = CString::new("").expect("NUL removed");
        if let Some(line) = line {
            let notice_status = unsafe {
                notice_show(
                    api.ctx,
                    VISE_NOTICE_TIP,
                    title.as_ptr(),
                    line.as_ptr(),
                    0,
                    60.0,
                    std::ptr::null(),
                    0,
                    &mut notice_id,
                )
            };
            if notice_status != VISE_OK || notice_id == 0 {
                tracing::warn!(
                    "intimacy[VISE]: choice notice_show status={notice_status}, id={notice_id}"
                );
                notice_id = 0;
            }
        }
        let choice_count = choice_ptrs.len();
        if let Ok(mut s) = state.lock() {
            s.group_id = group_id;
            s.notice_id = notice_id;
            s.choice_count = choice_count;
        }
        tracing::info!(
            "intimacy[VISE]: choice group opened group_id={group_id} choices={} notice_id={notice_id} context_prompts_clear=true",
            choice_ptrs.len()
        );
        log_external_prompt_stack(&api, group_id);
    }
    if close_pending.load(Ordering::Acquire) {
        return None;
    }
    let slot = selected_slot.load(Ordering::Acquire);
    if slot == 0 || slot > 4 {
        return None;
    }
    let close_status = unsafe { (api.close)(api.ctx, group_id) };
    if close_status != VISE_OK && close_status != VISE_ERR_NOT_FOUND {
        tracing::warn!("intimacy[VISE]: group_close({group_id}) status={close_status}");
        return None;
    }
    let notice_id = state.lock().ok().map(|s| s.notice_id).unwrap_or(0);
    dismiss_choice_notice(notice_cancel, api.ctx, notice_id);
    if let Ok(mut s) = state.lock() {
        if s.group_id == group_id {
            *s = ChoiceState::new();
        }
    }
    selected_slot.store(0, Ordering::Release);
    arm_choice_release_grace();
    Some(slot)
}

/// Keep the context keys exclusive for a few frames after the dialog closes, so the key that
/// confirmed the choice cannot immediately fire a VISF prompt restored on the next pump.
fn arm_choice_release_grace() {
    CHOICE_RELEASE_UNTIL_MS.store(
        crate::now_ms().saturating_add(CHOICE_RELEASE_GRACE_MS),
        Ordering::Release,
    );
}

fn dismiss_choice_notice(cancel: Option<NoticeCancel>, ctx: *mut c_void, id: u32) {
    if id == 0 {
        return;
    }
    if let Some(cancel) = cancel {
        let status = unsafe { cancel(ctx, id) };
        if status != VISE_OK && status != VISE_ERR_NOT_FOUND {
            tracing::warn!("intimacy[VISE]: choice notice_cancel({id}) status={status}");
        }
    }
}

/// True for the whole window in which the choice dialog owns `INPUT_CONTEXT_A/X/Y/B`
/// (queued/open plus the release grace). The VISE plugin drives the game's native
/// `HUD_PauseMenu` AnimPostFX from this on the script tick: a blurred/darkened world behind the
/// still-crisp native A/X/Y/B prompt rows.
pub(crate) fn choice_blur_desired() -> bool {
    choice_owns_context_keys()
}

/// Synchronizes one VISE home tile and consumes one launch edge.
pub(crate) fn pump_phone_app(
    app: PhoneApp,
    desired: bool,
    name: &str,
    label: &str,
    icon_name: &str,
    icon_rgba: &[u8],
) -> bool {
    let api = match bridge() {
        Ok(api) => api,
        Err(reason) => {
            tracing::error!("intimacy[VISE]: phone app bridge unavailable: {reason}");
            return false;
        }
    };
    let Ok(mut apps) = PHONE_APPS.lock() else {
        tracing::error!("intimacy[VISE]: phone app state mutex poisoned");
        return false;
    };
    let state = &mut apps[app as usize];
    if !desired {
        if state.id != 0 {
            let status = unsafe { (api.phone_app_remove)(api.ctx as *mut c_void, state.id) };
            if status != VISE_OK {
                tracing::warn!(
                    "intimacy[VISE]: phone_app_remove({:?}, {}) status={status}",
                    app,
                    state.id
                );
                if status != VISE_ERR_NOT_FOUND {
                    return false;
                }
            }
            state.id = 0;
            state.label.clear();
            state.icon_key = 0;
        }
        return false;
    }

    let localized_label = localized_prompt_label(label);
    let icon_key = match load_phone_app_picture(app, icon_name, icon_rgba) {
        Some(key) => key,
        None => return false,
    };
    if state.id == 0 || state.label != localized_label || state.icon_key != icon_key {
        let Ok(name) = CString::new(name) else {
            tracing::error!("intimacy[VISE]: phone app name contains NUL");
            return false;
        };
        let Ok(label) = CString::new(localized_label.as_str()) else {
            tracing::error!("intimacy[VISE]: phone app label contains NUL");
            return false;
        };
        let mut id = 0;
        let status = unsafe {
            (api.phone_app_add)(
                api.ctx as *mut c_void,
                name.as_ptr(),
                label.as_ptr(),
                icon_key,
                &mut id,
            )
        };
        if !(status == VISE_OK || status == VISE_ERR_UNAVAILABLE) || id == 0 {
            tracing::warn!("intimacy[VISE]: phone_app_add({app:?}) status={status}, id={id}");
            return false;
        }
        state.id = id;
        state.label.clone_from(&localized_label);
        state.icon_key = icon_key;
    }

    let mut opened_id = 0;
    let status = unsafe { (api.phone_app_poll)(api.ctx as *mut c_void, state.id, &mut opened_id) };
    if status != VISE_OK {
        tracing::warn!(
            "intimacy[VISE]: phone_app_poll({:?}, {}) status={status}",
            app,
            state.id
        );
        if status == VISE_ERR_NOT_FOUND {
            *state = PhoneAppState::empty();
        }
        return false;
    }
    opened_id == state.id
}

fn load_phone_app_picture(app: PhoneApp, name: &str, rgba: &[u8]) -> Option<u64> {
    let Ok(mut pictures) = PHONE_APP_PICTURES.lock() else {
        tracing::error!("intimacy[VISE]: phone app picture state mutex poisoned");
        return None;
    };
    let cached = &mut pictures[app as usize];
    if cached.key != 0 {
        return Some(cached.key);
    }
    if !cached.begin_attempt(crate::now_ms()) {
        return None;
    }
    if rgba.len() != 128 * 128 * 4 {
        tracing::error!(
            "intimacy[VISE]: phone app picture {app:?} has invalid RGBA length {}",
            rgba.len()
        );
        return None;
    }
    let api = match bridge() {
        Ok(api) => api,
        Err(reason) => {
            tracing::error!("intimacy[VISE]: picture bridge unavailable: {reason}");
            return None;
        }
    };
    let Ok(name) = CString::new(name) else {
        tracing::error!("intimacy[VISE]: phone app picture name contains NUL");
        return None;
    };
    let mut key = 0;
    let status = unsafe {
        (api.picture_rgba)(
            api.ctx as *mut c_void,
            name.as_ptr(),
            128,
            128,
            rgba.as_ptr(),
            rgba.len(),
            &mut key,
        )
    };
    if status != VISE_OK || key == 0 {
        tracing::warn!("intimacy[VISE]: picture_rgba({app:?}) status={status}, key={key:#018x}");
        return None;
    }
    cached.key = key;
    tracing::info!("intimacy[VISE]: loaded phone app picture {app:?} key={key:#018x}");
    Some(key)
}

pub(crate) fn load_png_picture(name: &str, png: &[u8]) -> Option<u64> {
    let decoder = png::Decoder::new(std::io::Cursor::new(png));
    let mut reader = decoder.read_info().ok()?;
    let mut pixels = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut pixels).ok()?;
    pixels.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => pixels,
        png::ColorType::Rgb => {
            let mut rgba = Vec::with_capacity(info.width as usize * info.height as usize * 4);
            for rgb in pixels.chunks_exact(3) {
                rgba.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
            }
            rgba
        }
        png::ColorType::Grayscale => {
            let mut rgba = Vec::with_capacity(info.width as usize * info.height as usize * 4);
            for gray in pixels {
                rgba.extend_from_slice(&[gray, gray, gray, 255]);
            }
            rgba
        }
        _ => {
            tracing::error!("intimacy[VISE]: unsupported PNG color type for {name}");
            return None;
        }
    };
    load_rgba_picture(name, info.width, info.height, &rgba)
}

pub(crate) fn load_rgba_picture(name: &str, width: u32, height: u32, rgba: &[u8]) -> Option<u64> {
    let api = match bridge() {
        Ok(api) => api,
        Err(reason) => {
            tracing::error!("intimacy[VISE]: picture bridge unavailable: {reason}");
            return None;
        }
    };
    let Ok(name) = CString::new(name) else {
        tracing::error!("intimacy[VISE]: picture name contains NUL");
        return None;
    };
    if rgba.len() != width as usize * height as usize * 4 {
        tracing::error!("intimacy[VISE]: picture RGBA size does not match dimensions");
        return None;
    }
    let mut key = 0;
    let status = unsafe {
        (api.picture_rgba)(
            api.ctx as *mut c_void,
            name.as_ptr(),
            width,
            height,
            rgba.as_ptr(),
            rgba.len(),
            &mut key,
        )
    };
    if status != VISE_OK || key == 0 {
        tracing::warn!("intimacy[VISE]: picture_rgba status={status}, key={key:#018x}");
        return None;
    }
    Some(key)
}

pub(crate) fn phone_app_picture_key(app: PhoneApp) -> Option<u64> {
    PHONE_APP_PICTURES.lock().ok().and_then(|pictures| {
        let key = pictures[app as usize].key;
        (key != 0).then_some(key)
    })
}

/// Synchronizes a Lucia story contact and consumes one VISE Select/Call event.
pub(crate) fn pump_phone_contact(
    slot: usize,
    desired: bool,
    name: &str,
    subtitle: &str,
    icon_key: u64,
) -> PhoneContactEventKind {
    let api = match bridge() {
        Ok(api) => api,
        Err(reason) => {
            tracing::error!("intimacy[VISE]: phone contact bridge unavailable: {reason}");
            return PhoneContactEventKind::None;
        }
    };
    let Ok(mut contacts) = PHONE_CONTACTS.lock() else {
        tracing::error!("intimacy[VISE]: phone contact state mutex poisoned");
        return PhoneContactEventKind::None;
    };
    let Some(state) = contacts.get_mut(slot) else {
        tracing::error!("intimacy[VISE]: invalid phone contact slot={slot}");
        return PhoneContactEventKind::None;
    };
    if !desired {
        if state.id != 0 {
            let status = unsafe { (api.phone_contact_remove)(api.ctx as *mut c_void, state.id) };
            if status != VISE_OK {
                tracing::warn!(
                    "intimacy[VISE]: phone_contact_remove(slot={slot}, id={}) status={status}",
                    state.id
                );
                if status != VISE_ERR_NOT_FOUND {
                    return PhoneContactEventKind::None;
                }
            }
            *state = PhoneContactState::empty();
        }
        return PhoneContactEventKind::None;
    }

    let localized_name = localized_prompt_label(name);
    let localized_subtitle = localized_prompt_label(subtitle);
    if state.id == 0
        || state.name != localized_name
        || state.subtitle != localized_subtitle
        || state.icon_key != icon_key
    {
        let Ok(name) = CString::new(localized_name.as_str()) else {
            tracing::error!("intimacy[VISE]: phone contact name contains NUL");
            return PhoneContactEventKind::None;
        };
        let Ok(subtitle) = CString::new(localized_subtitle.as_str()) else {
            tracing::error!("intimacy[VISE]: phone contact subtitle contains NUL");
            return PhoneContactEventKind::None;
        };
        let opts = PhoneContactOpts {
            size: std::mem::size_of::<PhoneContactOpts>() as u32,
            subtitle: subtitle.as_ptr(),
            icon_key,
            choices: std::ptr::null(),
            choice_count: 0,
            arm_call: 0,
        };
        let mut id = 0;
        let status = unsafe {
            (api.phone_contact_add)(
                api.ctx as *mut c_void,
                state.id,
                name.as_ptr(),
                &opts,
                &mut id,
            )
        };
        if status != VISE_OK || id == 0 {
            tracing::warn!(
                "intimacy[VISE]: phone_contact_add(slot={slot}) status={status}, id={id}"
            );
            return PhoneContactEventKind::None;
        }
        state.id = id;
        state.name.clone_from(&localized_name);
        state.subtitle.clone_from(&localized_subtitle);
        state.icon_key = icon_key;
    }

    let mut event = PhoneContactEvent::default();
    let status = unsafe { (api.phone_contact_poll)(api.ctx as *mut c_void, state.id, &mut event) };
    if status != VISE_OK {
        tracing::warn!(
            "intimacy[VISE]: phone_contact_poll(slot={slot}, id={}) status={status}",
            state.id
        );
        if status == VISE_ERR_NOT_FOUND {
            *state = PhoneContactState::empty();
        }
        return PhoneContactEventKind::None;
    }
    match event.kind {
        0 => PhoneContactEventKind::None,
        1 => PhoneContactEventKind::Select,
        2 => PhoneContactEventKind::Call,
        3 => PhoneContactEventKind::Choice(event.choice),
        kind => {
            tracing::warn!("intimacy[VISE]: unknown phone contact event kind={kind}");
            PhoneContactEventKind::None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Serializes tests that touch the global choice release grace / prompt IDs.
    static CHOICE_TEST_LOCK: Mutex<()> = Mutex::new(());

    #[derive(Default)]
    struct FakeListingSettings {
        select: bool,
        text: bool,
        fail_select: bool,
        fail_select_release: bool,
    }

    unsafe extern "C" fn fake_listing_clone(
        _: *mut c_void,
        _: *const i8,
        _: *const i8,
        _: u64,
        _: u32,
        _: *mut u32,
    ) -> i32 {
        VISE_OK
    }

    unsafe extern "C" fn fake_listing_select_watch(ctx: *mut c_void, hash: u32, on: i32) -> i32 {
        let fake = unsafe { &mut *(ctx as *mut FakeListingSettings) };
        assert_eq!(hash, LISTING_ROW_SELECT);
        if on != 0 && fake.fail_select {
            return VISE_ERR_UNAVAILABLE;
        }
        if on == 0 && fake.fail_select_release {
            return VISE_ERR_UNAVAILABLE;
        }
        fake.select = on != 0;
        VISE_OK
    }

    unsafe extern "C" fn fake_listing_select_poll(_: *mut c_void, _: u32, count: *mut u32) -> i32 {
        unsafe { *count = 0 };
        VISE_OK
    }

    unsafe extern "C" fn fake_listing_text_override(
        ctx: *mut c_void,
        hash: u32,
        _: *const i8,
    ) -> i32 {
        let fake = unsafe { &mut *(ctx as *mut FakeListingSettings) };
        assert_eq!(hash, LISTING_ROW_LABEL);
        fake.text = true;
        VISE_OK
    }

    unsafe extern "C" fn fake_listing_text_clear(ctx: *mut c_void, hash: u32) -> i32 {
        let fake = unsafe { &mut *(ctx as *mut FakeListingSettings) };
        assert_eq!(hash, LISTING_ROW_LABEL);
        fake.text = false;
        VISE_OK
    }

    fn fake_listing_control(fake: &mut FakeListingSettings) -> ListingSettingsControl {
        ListingSettingsControl {
            ctx: fake as *mut FakeListingSettings as usize,
            native: ListingSettingsApi {
                add_clone: fake_listing_clone,
                select_watch: fake_listing_select_watch,
                select_poll: fake_listing_select_poll,
            },
            text_override: fake_listing_text_override,
            text_clear: fake_listing_text_clear,
        }
    }

    #[test]
    fn listing_settings_restore_override_and_watch_on_exit_or_failure() {
        let mut fake = FakeListingSettings::default();
        let control = fake_listing_control(&mut fake);
        let mut state = ListingSettingsState::new();
        assert!(arm_listing_settings(control, &mut state, 10));
        assert_eq!((fake.select, fake.text), (true, true));
        release_listing_settings(control, &mut state);
        assert_eq!((fake.select, fake.text), (false, false));
        assert_eq!(
            (state.select_watched, state.text_overridden),
            (false, false)
        );

        assert!(arm_listing_settings(control, &mut state, 25));
        fake.fail_select_release = true;
        release_listing_settings(control, &mut state);
        assert!(state.select_watched);
        fake.fail_select_release = false;
        release_listing_settings(control, &mut state);
        assert_eq!((fake.select, fake.text), (false, false));

        fake.fail_select = true;
        assert!(!arm_listing_settings(control, &mut state, 30));
        assert_eq!((fake.select, fake.text), (false, false));
    }

    #[test]
    fn listing_rate_toggle_cycles_all_three_tiers() {
        use crate::ui::phone::fappages::LuciaListingTier::*;
        assert_eq!(next_listing_tier(Paused), Standard);
        assert_eq!(next_listing_tier(Standard), VipHighRoller);
        assert_eq!(next_listing_tier(VipHighRoller), Paused);
        assert_eq!(listing_tier_after_presses(Paused, 0), Paused);
        assert_eq!(listing_tier_after_presses(Paused, 1), Standard);
        assert_eq!(listing_tier_after_presses(Paused, 2), VipHighRoller);
        assert_eq!(listing_tier_after_presses(Standard, 2), Paused);
        assert_eq!(listing_tier_after_presses(Standard, 3), Standard);
    }

    #[test]
    fn listing_diagnostics_match_vise_layout_and_bound_focus() {
        assert_eq!(std::mem::size_of::<PhoneTile>(), 24);
        assert_eq!(std::mem::size_of::<PhoneGrid>(), 1560);
        assert_eq!(std::mem::size_of::<PhoneScreenState>(), 128);
        let mut grid = PhoneGrid {
            size: std::mem::size_of::<PhoneGrid>() as u32,
            count: 1,
            list_changes: 0,
            focused_index: 0,
            inputs_enabled: 1,
            reserved: 0,
            tiles: [PhoneTile::default(); 64],
        };
        grid.tiles[0].app_id = 42;
        assert_eq!(focused_phone_tile(&grid).map(|tile| tile.app_id), Some(42));
        grid.focused_index = -1;
        assert!(focused_phone_tile(&grid).is_none());
        grid.focused_index = 1;
        assert!(focused_phone_tile(&grid).is_none());
        grid.count = 100;
        grid.focused_index = 99;
        assert!(focused_phone_tile(&grid).is_none());
    }

    #[test]
    fn return_requires_home_focus_not_a_stale_registered_grid() {
        let mut phone = PhoneScreenState::new();
        phone.home_active = 1;
        assert!(!is_focused_phone_home(&phone));
        phone.focused_app_kind = 3;
        assert!(is_focused_phone_home(&phone));
        phone.home_fill_active = 1;
        assert!(!is_focused_phone_home(&phone));
        phone.home_fill_active = 0;
        phone.native_overlay_busy = 1;
        assert!(!is_focused_phone_home(&phone));
    }

    #[test]
    fn listing_diagnostics_log_changes_and_rate_limit_repeats() {
        assert!(listing_diag_log_due(VISE_OK, 1, 0, 100, 101));
        assert!(!listing_diag_log_due(VISE_OK, 1, 1, 100, 2_099));
        assert!(listing_diag_log_due(VISE_OK, 1, 1, 100, 2_100));
        assert!(!listing_diag_log_due(VISE_ERR_UNAVAILABLE, 2, 1, 100, 101));
        assert!(listing_diag_log_due(VISE_ERR_UNAVAILABLE, 2, 1, 100, 2_100));
    }

    #[test]
    fn phone_prompt_pump_allows_reentrant_updates() {
        let prompt = Mutex::new(PhonePromptState {
            id: 0,
            label: String::new(),
            desired: "First".into(),
            dirty: true,
        });
        reconcile_phone_prompt(&prompt, |state| {
            let mut queued = prompt
                .try_lock()
                .expect("prompt lock held across host call");
            queued.desired = "Next".into();
            queued.dirty = true;
            state.id = 42;
            state.label = state.desired.clone();
            state.dirty = false;
        });
        let state = prompt.lock().unwrap();
        assert_eq!(state.id, 42);
        assert_eq!(state.label, "First");
        assert_eq!(state.desired, "Next");
        assert!(state.dirty);
    }

    #[test]
    fn phone_prompt_pump_clears_dirty_when_request_is_unchanged() {
        let prompt = Mutex::new(PhonePromptState {
            id: 0,
            label: String::new(),
            desired: "First".into(),
            dirty: true,
        });
        reconcile_phone_prompt(&prompt, |state| {
            state.id = 42;
            state.label = state.desired.clone();
            state.dirty = false;
        });
        let state = prompt.lock().unwrap();
        assert_eq!(state.id, 42);
        assert_eq!(state.label, "First");
        assert!(!state.dirty);
    }

    #[test]
    fn failed_phone_picture_upload_is_rate_limited() {
        let mut picture = PhoneAppPicture::default();
        assert!(picture.begin_attempt(100));
        assert!(!picture.begin_attempt(2_099));
        assert!(picture.begin_attempt(2_100));
        picture.key = 42;
        assert!(!picture.begin_attempt(10_000));
    }

    #[test]
    fn prompt_labels_use_current_locale_and_sanitize_nul() {
        assert_eq!(
            crate::vise::i18n::translate_owned_for("zh-CN", "Start Street Twerk"),
            "开始街头热舞"
        );
        assert_eq!(
            localized_prompt_label("Start Street Twerk"),
            crate::vise::i18n::translate_owned("Start Street Twerk")
        );
        assert!(!localized_prompt_label("Flirt\0").contains('\0'));
    }

    #[test]
    fn send_home_is_fixed_on_context_y_and_crib_prompts_keep_original_keys() {
        assert_eq!(ManagedPrompt::SendHome.action(), 0xD51B_784F);
        assert_eq!(ManagedPrompt::SpendTime.action(), 0xD51B_784F);
        assert_eq!(ManagedPrompt::FurniturePrimary.action(), 0xD51B_784F);
        assert_eq!(ManagedPrompt::CarPrimary.action(), 0xE3BF_959B);
        assert_eq!(ManagedPrompt::EscortSecondary.action(), 0xE3BF_959B);
    }

    #[test]
    fn outfit_cycle_uses_input_context_a_distinct_from_send_home() {
        assert_eq!(CONTROL_OUTFIT_CYCLE, 0x5181_713D);
        assert_eq!(
            targeted_prompt_action(Some("Flirt")),
            CONTROL_TARGETED_PERSON
        );
        assert_eq!(
            targeted_prompt_action(Some("Flirt (Delights)")),
            CONTROL_TARGETED_PERSON
        );
        for label in [
            "Strip Top",
            "Strip Naked",
            "Put Outfit Back On",
            "脱去上衣",
            "脱去衣服",
            "重新穿好衣服",
        ] {
            assert_eq!(targeted_prompt_action(Some(label)), CONTROL_OUTFIT_CYCLE);
        }
        assert_ne!(
            targeted_prompt_action(Some("Strip Top")),
            ManagedPrompt::SendHome.action()
        );
    }

    #[test]
    fn scene_prompts_use_standard_context_buttons_and_scene_actions() {
        assert_eq!(SCENE_PROMPT_COUNT, ScenePromptSlot::ALL.len());
        assert_eq!(ScenePromptSlot::NextStage.action(), CONTROL_CONTEXT_X);
        assert_eq!(ScenePromptSlot::PrevStage.action(), CONTROL_CONTEXT_A);
        assert_eq!(ScenePromptSlot::EndScene.action(), CONTROL_CONTEXT_B);
        assert_eq!(
            ScenePromptSlot::NextStage.pad_button(),
            crate::input::gamepad::BTN_X
        );
        assert_eq!(
            ScenePromptSlot::PrevStage.pad_button(),
            crate::input::gamepad::BTN_A
        );
        assert_eq!(
            ScenePromptSlot::EndScene.pad_button(),
            crate::input::gamepad::BTN_B
        );
        assert_eq!(
            ScenePromptSlot::NextStage.scene_action(),
            SceneAction::NextStage
        );
        assert_eq!(
            ScenePromptSlot::PrevStage.scene_action(),
            SceneAction::PrevStage
        );
        assert_eq!(
            ScenePromptSlot::EndScene.scene_action(),
            SceneAction::EndScene
        );
        assert_eq!(ScenePromptSlot::NextStage.source_label(), "Next Stage");
        assert_eq!(ScenePromptSlot::PrevStage.source_label(), "Previous Stage");
        assert_eq!(ScenePromptSlot::EndScene.source_label(), "End Scene");
        assert_ne!(
            ScenePromptSlot::NextStage.action(),
            ScenePromptSlot::PrevStage.action()
        );
        assert_ne!(
            ScenePromptSlot::NextStage.action(),
            ScenePromptSlot::EndScene.action()
        );
        assert_ne!(
            ScenePromptSlot::PrevStage.action(),
            ScenePromptSlot::EndScene.action()
        );
    }

    #[test]
    fn scene_prompt_mode_hides_stage_controls_and_relabels_end_scene() {
        assert_eq!(ScenePromptMode::Normal.slot_mask(), 0b111);
        assert_eq!(
            ScenePromptMode::Finisher.slot_mask(),
            ScenePromptSlot::EndScene.bit()
        );
        assert_eq!(ScenePromptMode::Normal.end_scene_label(), "End Scene");
        assert_eq!(
            ScenePromptMode::Finisher.end_scene_label(),
            "Skip Animation"
        );
        assert_eq!(
            localized_prompt_label(ScenePromptMode::Finisher.end_scene_label()),
            "Skip Animation"
        );
    }

    #[test]
    fn scene_prompt_input_requires_release_before_fresh_presses() {
        // Held at open: blocked until released, then a fresh press fires exactly once.
        assert_eq!(scene_prompt_fresh_presses(0b001, 0b001, 0b001), 0);
        assert_eq!(scene_prompt_fresh_presses(0b001, 0b000, 0b001), 0);
        assert_eq!(scene_prompt_fresh_presses(0b001, 0b000, 0b000), 0b001);
        // Holding a fresh press does not re-trigger on the next frame.
        assert_eq!(scene_prompt_fresh_presses(0b001, 0b001, 0b000), 0);
        assert_eq!(scene_prompt_fresh_presses(0b101, 0b001, 0b000), 0b100);
    }

    #[test]
    fn capture_and_phone_use_distinct_native_actions() {
        assert_eq!(ManagedPrompt::CapturePerson.action(), 0x3B24_C470);
        assert_eq!(CONTROL_CELLPHONE_SELECT, 0xDC26_4018);
    }

    #[test]
    fn street_empty_lock_prompts_are_the_only_escort_lock_exceptions() {
        assert!(managed_prompt_allows_lock(
            ManagedPrompt::CapturePerson,
            Some("Capture Person Resources")
        ));
        assert!(managed_prompt_allows_lock(
            ManagedPrompt::EscortPrimary,
            Some("Start Street Twerk")
        ));
        assert!(managed_prompt_allows_lock(
            ManagedPrompt::EscortCancel,
            Some("Strip Top")
        ));
        assert!(managed_prompt_allows_lock(
            ManagedPrompt::EscortCancel,
            Some("Strip Naked")
        ));
        assert!(managed_prompt_allows_lock(
            ManagedPrompt::EscortCancel,
            Some("Put Outfit Back On")
        ));
        assert!(managed_prompt_allows_lock(
            ManagedPrompt::EscortSecondary,
            Some("Dance on Pole")
        ));
        assert!(!managed_prompt_allows_lock(
            ManagedPrompt::EscortSecondary,
            Some("Strip Top")
        ));
        assert!(!managed_prompt_allows_lock(
            ManagedPrompt::SpendTime,
            Some("Spend Time With Jason")
        ));
    }

    #[test]
    fn managed_prompt_recovers_after_lock_or_scene_suppression() {
        let mut state = ManagedPromptState::empty();
        state.desired = "Next Twerk Style".into();

        assert_eq!(effective_managed_label(&state, false, true), "");
        assert_eq!(effective_managed_label(&state, true, false), "");
        let desired = effective_managed_label(&state, false, false);
        assert_eq!(desired, "Next Twerk Style");
        assert!(managed_prompt_needs_reconcile(&state, desired, false));

        state.id = 42;
        state.label = state.desired.clone();
        assert!(!managed_prompt_needs_reconcile(
            &state,
            &state.desired,
            false
        ));
        assert!(managed_prompt_needs_reconcile(
            &state,
            effective_managed_label(&state, false, true),
            false
        ));
        state.allow_during_lock = true;
        assert_eq!(
            effective_managed_label(&state, false, true),
            "Next Twerk Style"
        );
        assert_eq!(effective_managed_label(&state, true, true), "");
    }

    #[test]
    fn game_ui_prefix_matches_exported_prefix_layout() {
        assert_eq!(core::mem::offset_of!(GameUiPrefix, size), 0);
        assert_eq!(core::mem::offset_of!(GameUiPrefix, version), 4);
        assert_eq!(core::mem::offset_of!(GameUiPrefix, available), 8);
        assert_eq!(core::mem::offset_of!(GameUiPrefix, ctx), 16);
        assert_eq!(core::mem::offset_of!(GameUiPrefix, status), 24);
        assert_eq!(core::mem::offset_of!(GameUiPrefix, notice_show), 32);
        assert_eq!(core::mem::offset_of!(GameUiPrefix, notice_cancel), 40);
        assert_eq!(std::mem::size_of::<GameUiPrefix>(), 48);
        assert_eq!(std::mem::size_of::<PhoneScreenState>(), 128);
        assert_eq!(
            core::mem::offset_of!(PhoneScreenState, home_fill_generation),
            32
        );
        assert_eq!(core::mem::offset_of!(PhoneScreenState, overlay_label), 64);
        assert_eq!(OFFSET_PROMPT_PRESSED, 72);
        assert_eq!(OFFSET_PROMPT_HIDE, 80);
        assert_eq!(OFFSET_GROUP_SHOW, 88);
        assert_eq!(OFFSET_GROUP_CLOSE, 104);
        assert_eq!(MIN_GROUP_API_SIZE, 112);
        assert_eq!(OFFSET_PROMPT_SHOW_FOR, 688);
        assert_eq!(MIN_PROMPT_API_SIZE, 704);
        assert_eq!(OFFSET_PHONE_APP_ADD, 144);
        assert_eq!(OFFSET_PHONE_APP_REMOVE, 152);
        assert_eq!(OFFSET_PHONE_APP_POLL, 384);
        assert_eq!(MIN_PHONE_APP_API_SIZE, 392);
        assert_eq!(OFFSET_PHONE_CONTACT_CALLABLE_ADD, 648);
        assert_eq!(OFFSET_PHONE_CONTACT_CALLABLE_REMOVE, 656);
        assert_eq!(OFFSET_PHONE_CONTACT_CALLABLE_POLL, 672);
        assert_eq!(MIN_PHONE_CONTACT_API_SIZE, 680);
        assert_eq!(OFFSET_PICTURE_RGBA, 592);
        assert_eq!(MIN_PICTURE_RGBA_API_SIZE, 600);
        assert_eq!(std::mem::size_of::<PhoneContactOpts>(), 40);
        assert_eq!(std::mem::offset_of!(PhoneContactOpts, subtitle), 8);
        assert_eq!(std::mem::offset_of!(PhoneContactOpts, icon_key), 16);
        assert_eq!(std::mem::size_of::<PhoneContactEvent>(), 20);
        assert_eq!(std::mem::offset_of!(PhoneContactEvent, choice), 12);
    }

    #[test]
    fn choice_request_validates_button_count_and_tracks_busy_state() {
        // Reset global state so this test is independent of ordering.
        {
            let mut state = CHOICE_STATE.lock().unwrap();
            *state = ChoiceState::new();
        }
        CHOICE_CLOSE_PENDING.store(false, Ordering::Release);
        CHOICE_SELECTED_SLOT.store(0, Ordering::Release);
        CHOICE_INPUT_ARM_GROUP.store(0, Ordering::Release);
        CHOICE_INPUT_BLOCKED.store(0, Ordering::Release);

        assert_eq!(
            request_choice("MANDY", "body", &[]),
            Err("group must have one to four choices")
        );
        assert_eq!(
            request_choice("MANDY", "body", &["a", "b", "c", "d", "e"]),
            Err("group must have one to four choices")
        );
        assert!(!choice_busy());

        assert!(request_choice("MANDY", "body", &["Bikini", "Nude", "Not Now"]).is_ok());
        assert!(choice_busy());
        assert!(has_choice_work());
        assert_eq!(
            CHOICE_STATE
                .lock()
                .unwrap()
                .pending
                .as_ref()
                .unwrap()
                .buttons
                .len(),
            3
        );

        request_close_choice();
        assert!(choice_busy());
        CHOICE_CLOSE_PENDING.store(false, Ordering::Release);
        CHOICE_STATE.lock().unwrap().pending = None;
        assert!(!choice_busy());
    }

    #[test]
    fn choice_exclusivity_requires_every_visf_context_prompt_hidden() {
        let _guard = CHOICE_TEST_LOCK.lock().unwrap();
        // Isolate the global prompt states from other tests.
        {
            let mut prompts = MANAGED_PROMPTS.lock().unwrap();
            for state in prompts.iter_mut() {
                state.id = 0;
            }
        }
        TARGETED_PROMPT.lock().unwrap().id = 0;
        PHONE_PROMPT.lock().unwrap().id = 0;
        for state in SCENE_PROMPTS.lock().unwrap().iter_mut() {
            state.id = 0;
        }
        CHOICE_RELEASE_UNTIL_MS.store(0, Ordering::Release);
        assert!(vise_prompts_clear());

        MANAGED_PROMPTS.lock().unwrap()[3].id = 77; // INPUT_CONTEXT_Y / X / B family
        assert!(!vise_prompts_clear());
        MANAGED_PROMPTS.lock().unwrap()[3].id = 0;

        SCENE_PROMPTS.lock().unwrap()[0].id = 78; // scene prompt on INPUT_CONTEXT_X
        assert!(!vise_prompts_clear());
        SCENE_PROMPTS.lock().unwrap()[0].id = 0;
        assert!(vise_prompts_clear());

        TARGETED_PROMPT.lock().unwrap().id = 88; // INPUT_CONTEXT_Y, choice slot 3
        assert!(!vise_prompts_clear());
        TARGETED_PROMPT.lock().unwrap().id = 0;

        PHONE_PROMPT.lock().unwrap().id = 99;
        assert!(!vise_prompts_clear());
        PHONE_PROMPT.lock().unwrap().id = 0;
        assert!(vise_prompts_clear());

        // The release grace keeps the context keys exclusive after close even though
        // choice_busy() has already gone false.
        CHOICE_RELEASE_UNTIL_MS.store(u64::MAX, Ordering::Release);
        assert!(!choice_busy());
        assert!(choice_owns_context_keys());
        CHOICE_RELEASE_UNTIL_MS.store(0, Ordering::Release);
        assert!(!choice_owns_context_keys());
    }

    #[test]
    fn choice_blur_window_matches_context_key_exclusivity() {
        let _guard = CHOICE_TEST_LOCK.lock().unwrap();
        CHOICE_RELEASE_UNTIL_MS.store(0, Ordering::Release);
        assert_eq!(choice_blur_desired(), choice_owns_context_keys());
        // The release grace keeps the world blurred a few frames after the dialog closes.
        CHOICE_RELEASE_UNTIL_MS.store(u64::MAX, Ordering::Release);
        assert!(choice_blur_desired());
        CHOICE_RELEASE_UNTIL_MS.store(0, Ordering::Release);
        assert_eq!(choice_blur_desired(), choice_owns_context_keys());
    }

    #[test]
    fn send_home_managed_prompt_is_allowed_during_the_target_lock_followup_block() {
        assert!(managed_prompt_allows_lock(
            ManagedPrompt::SendHome,
            Some("Send Devon Home")
        ));
        assert!(managed_prompt_allows_lock(
            ManagedPrompt::CapturePerson,
            None
        ));
        assert!(!managed_prompt_allows_lock(
            ManagedPrompt::SpendTime,
            Some("Spend Time With Devon")
        ));
        assert!(managed_prompt_allows_lock(
            ManagedPrompt::EscortPrimary,
            Some("Start Street Twerk")
        ));
        for label in [
            "Ask Lucia to Clock In",
            "Clock In (Strip Club)",
            "Clock In at Jack of Hearts",
            "Clock In at Delights Cabaret",
            "Clock In at NINE1NINE",
            "Next Pole Move",
            "Next Cage Dance",
            "Next Dance",
            "Perform on Stage Pole",
            "Have Lucia Perform on Stage Pole",
            "Have Lucia Dance in Cage",
            "Have Lucia Dance on Stage",
        ] {
            assert!(
                managed_prompt_allows_lock(ManagedPrompt::EscortPrimary, Some(label)),
                "club prompt {label} must survive the target-lock gate"
            );
        }
        assert!(managed_prompt_allows_lock(
            ManagedPrompt::EscortSecondary,
            Some("Strip / Restore Outfit")
        ));
        assert!(managed_prompt_allows_lock(
            ManagedPrompt::EscortSecondary,
            Some("Stop Dancing")
        ));
        assert!(managed_prompt_allows_lock(
            ManagedPrompt::EscortCancel,
            Some("Ask Lucia to Clock Out")
        ));
        assert!(managed_prompt_allows_lock(
            ManagedPrompt::EscortCancel,
            Some("Clock Out")
        ));
        assert!(managed_prompt_allows_lock(
            ManagedPrompt::EscortCancel,
            Some("Stop Dancing")
        ));
        assert!(!managed_prompt_allows_lock(
            ManagedPrompt::EscortPrimary,
            Some("Follow Lucia")
        ));
    }

    #[test]
    fn native_hold_prompt_and_choice_both_hide_the_targeted_entry() {
        assert!(!targeted_prompt_hidden(false, false));
        assert!(targeted_prompt_hidden(true, false));
        assert!(targeted_prompt_hidden(false, true));
        assert!(targeted_prompt_hidden(true, true));
    }

    #[test]
    fn vise_hide_settled_only_accepts_ok_or_not_found() {
        assert!(vise_hide_settled(VISE_OK));
        assert!(vise_hide_settled(VISE_ERR_NOT_FOUND));
        assert!(!vise_hide_settled(VISE_ERR_UNAVAILABLE));
        assert!(!vise_hide_settled(-1));
    }

    #[test]
    fn group_show_transient_failure_keeps_pending_request() {
        let _guard = CHOICE_TEST_LOCK.lock().unwrap();
        static SHOW_CALLS: AtomicU32 = AtomicU32::new(0);
        unsafe extern "C" fn flaky_group_show(
            _: *mut c_void,
            _: *const i8,
            _: *const *const i8,
            _: u32,
            out_id: *mut u32,
        ) -> i32 {
            if SHOW_CALLS.fetch_add(1, Ordering::AcqRel) == 0 {
                return VISE_ERR_UNAVAILABLE;
            }
            unsafe { *out_id = 42 };
            VISE_OK
        }
        unsafe extern "C" fn ok_group_close(_: *mut c_void, _: u32) -> i32 {
            VISE_OK
        }
        unsafe extern "C" fn noop_notice(
            _: *mut c_void,
            _: i32,
            _: *const i8,
            _: *const i8,
            _: u64,
            _: f32,
            _: *const *const i8,
            _: u32,
            out_id: *mut u32,
        ) -> i32 {
            unsafe { *out_id = 0 };
            VISE_OK
        }

        SHOW_CALLS.store(0, Ordering::Release);
        CHOICE_RELEASE_UNTIL_MS.store(0, Ordering::Release);
        PHONE_PROMPT.lock().unwrap().id = 0;
        TARGETED_PROMPT.lock().unwrap().id = 0;
        for prompt in MANAGED_PROMPTS.lock().unwrap().iter_mut() {
            prompt.id = 0;
        }
        let state = Mutex::new(ChoiceState {
            group_id: 0,
            notice_id: 0,
            choice_count: 0,
            pending: Some(ChoiceRequest {
                body: "Pick".into(),
                buttons: vec!["A".into()],
            }),
        });
        let api = GroupApi {
            ctx: std::ptr::null_mut(),
            show: flaky_group_show,
            close: ok_group_close,
            stack_snapshot: None,
        };
        assert!(
            pump_choice_with(
                &state,
                &AtomicBool::new(false),
                &AtomicU8::new(0),
                noop_notice,
                None,
                api,
            )
            .is_none()
        );
        assert!(state.lock().unwrap().pending.is_some());
        assert_eq!(state.lock().unwrap().group_id, 0);
        assert!(
            pump_choice_with(
                &state,
                &AtomicBool::new(false),
                &AtomicU8::new(0),
                noop_notice,
                None,
                api,
            )
            .is_none()
        );
        assert!(state.lock().unwrap().pending.is_none());
        assert_eq!(state.lock().unwrap().group_id, 42);
        assert_eq!(SHOW_CALLS.load(Ordering::Acquire), 2);
    }
}
