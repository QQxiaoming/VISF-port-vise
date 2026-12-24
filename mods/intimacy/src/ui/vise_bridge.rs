//! VISE-required Game UI ABI bridge.
//!
//! VISF requires the VISE Game UI bridge and its required surfaces.

use std::ffi::{CStr, CString, c_void};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU32, AtomicU64, Ordering};

// Game UI is an append-only v1 table. New APIs are capability-gated by table `size`
// and field presence, while VISE_CORE_HOST ABI is versioned separately.
const VISE_GAMEUI_API_VERSION: u32 = 1;
const VISE_OK: i32 = 0;
const VISE_ERR_NOT_SUPPORTED: i32 = 3;
const VISE_NOTICE_TOAST: i32 = 1;
const VISE_PAGE_PRIORITY: u32 = 0;
const VISE_PAGE_BACKGROUND: u32 = 6;
const API_BUFFER_WORDS: usize = 512;
const OFFSET_PROMPT_PRESSED: usize = 72;
const OFFSET_PROMPT_HIDE: usize = 80;
const OFFSET_GROUP_SHOW: usize = 88;
const OFFSET_GROUP_POLL: usize = 96;
const OFFSET_GROUP_CLOSE: usize = 104;
const MIN_GROUP_API_SIZE: u32 = 112;
const OFFSET_PROMPT_SHOW_FOR: usize = 688;
const MIN_PROMPT_API_SIZE: u32 = 704;
const OFFSET_PROMPT_SHOWN: usize = 696;
const OFFSET_PROMPT_STACK_SNAPSHOT: usize = 744;
const MIN_PROMPT_STACK_API_SIZE: u32 = 752;
const OFFSET_PAGE_SHOW: usize = 112;
const OFFSET_PAGE_CLOSE: usize = 120;
const OFFSET_PAGE_POLL: usize = 136;
const MIN_PAGE_API_SIZE: u32 = 144;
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
const CONTROL_CELLPHONE_SELECT: u32 = 0xDC26_4018;
const CONTROL_TARGETED_PERSON: u32 = 0xD51B_784F; // INPUT_CONTEXT_Y
const VISE_ERR_UNAVAILABLE: i32 = 7;
const VISE_ERR_NOT_FOUND: i32 = 6;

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
type PromptPressed = unsafe extern "C" fn(*mut c_void, u32, *mut i32) -> i32;
type PromptHide = unsafe extern "C" fn(*mut c_void, u32) -> i32;
type PromptShowFor = unsafe extern "C" fn(*mut c_void, *const i8, u32, *mut u32) -> i32;
type PromptShown = unsafe extern "C" fn(*mut c_void, u32, *mut i32) -> i32;
type PromptStackSnapshot = unsafe extern "C" fn(*mut c_void, u32, *mut PromptStack) -> i32;
type PhoneScreenStateFn = unsafe extern "C" fn(*mut c_void, *mut PhoneScreenState) -> i32;
type PhoneGridSnapshotFn = unsafe extern "C" fn(*mut c_void, *mut PhoneGrid) -> i32;
type PhoneOpenApp = unsafe extern "C" fn(*mut c_void, u32, *const i8) -> i32;
#[repr(C)]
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
type GroupShow =
    unsafe extern "C" fn(*mut c_void, *const i8, *const *const i8, u32, *mut u32) -> i32;
type GroupPoll = unsafe extern "C" fn(*mut c_void, u32, *mut i32) -> i32;
type GroupClose = unsafe extern "C" fn(*mut c_void, u32) -> i32;
type PageShow = unsafe extern "C" fn(
    *mut c_void,
    *const i8,
    *const i8,
    *const *const i8,
    u32,
    u32,
    u32,
    *mut u64,
) -> i32;
type PageClose = unsafe extern "C" fn(*mut c_void, u64) -> i32;
type PagePoll = unsafe extern "C" fn(*mut c_void, u64, *mut i32) -> i32;
#[derive(Clone, Copy)]
struct PageApi {
    ctx: *mut c_void,
    show: PageShow,
    close: PageClose,
    poll: PagePoll,
}
type PhoneAppAdd =
    unsafe extern "C" fn(*mut c_void, *const i8, *const i8, u64, *mut u32) -> i32;
type PhoneAppRemove = unsafe extern "C" fn(*mut c_void, u32) -> i32;
type PhoneAppPoll = unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32;
type PhoneAppAddClone =
    unsafe extern "C" fn(*mut c_void, *const i8, *const i8, u64, u32, *mut u32) -> i32;
type PhoneSelectWatch = unsafe extern "C" fn(*mut c_void, u32, i32) -> i32;
type PhoneSelectPoll = unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32;
type PhoneContactCallableAdd = unsafe extern "C" fn(
    *mut c_void,
    u32,
    *const i8,
    *const PhoneContactOpts,
    *mut u32,
) -> i32;
type PhoneContactCallableRemove = unsafe extern "C" fn(*mut c_void, u32) -> i32;
type PhoneContactCallablePoll =
    unsafe extern "C" fn(*mut c_void, u32, *mut PhoneContactEvent) -> i32;
type PictureRgba =
    unsafe extern "C" fn(*mut c_void, *const i8, u32, u32, *const u8, usize, *mut u64) -> i32;
type TextOverride = unsafe extern "C" fn(*mut c_void, u32, *const i8) -> i32;
type TextClear = unsafe extern "C" fn(*mut c_void, u32) -> i32;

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
    prompt_show_for: PromptShowFor,
    prompt_pressed: PromptPressed,
    prompt_hide: PromptHide,
    prompt_shown: Option<PromptShown>,
    prompt_stack_snapshot: Option<PromptStackSnapshot>,
    phone_screen_state: Option<PhoneScreenStateFn>,
    phone_grid_snapshot: Option<PhoneGridSnapshotFn>,
    phone_open_app: Option<PhoneOpenApp>,
    listing_settings: Option<ListingSettingsApi>,
    group_show: GroupShow,
    group_poll: GroupPoll,
    group_close: GroupClose,
    page_show: PageShow,
    page_close: PageClose,
    page_poll: PagePoll,
    phone_app_add: PhoneAppAdd,
    phone_app_remove: PhoneAppRemove,
    phone_app_poll: PhoneAppPoll,
    phone_contact_add: PhoneContactCallableAdd,
    phone_contact_remove: PhoneContactCallableRemove,
    phone_contact_poll: PhoneContactCallablePoll,
    picture_rgba: PictureRgba,
    text_override: TextOverride,
    text_clear: TextClear,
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
static PAGE_STATE: LazyLock<Mutex<PageState>> = LazyLock::new(|| Mutex::new(PageState::new()));
static PAGE_CLOSE_PENDING: AtomicBool = AtomicBool::new(false);
static GROUP_STATE: LazyLock<Mutex<GroupState>> = LazyLock::new(|| Mutex::new(GroupState::new()));
static GROUP_CLOSE_PENDING: AtomicBool = AtomicBool::new(false);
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
static PHONE_CONTACTS: LazyLock<Mutex<Vec<PhoneContactState>>> =
    LazyLock::new(|| Mutex::new((0..PHONE_CONTACT_COUNT).map(|_| PhoneContactState::empty()).collect()));

struct PageState {
    handle: u64,
    pending: Option<PageRequest>,
    selected: Option<u8>,
}

struct PageRequest {
    heading: String,
    body: String,
    buttons: Vec<String>,
}

struct GroupState {
    id: u32,
    pending: Option<GroupRequest>,
    last_open_attempt_ms: u64,
}

#[derive(Clone)]
struct GroupRequest {
    heading: String,
    choices: Vec<String>,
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
    tier: crate::fappages::LuciaListingTier,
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
            tier: crate::fappages::LuciaListingTier::Paused,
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

impl PageState {
    fn new() -> Self {
        Self {
            handle: 0,
            pending: None,
            selected: None,
        }
    }
}

impl GroupState {
    fn new() -> Self {
        Self {
            id: 0,
            pending: None,
            last_open_attempt_ms: 0,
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
            Self::SpendTime | Self::FurniturePrimary | Self::EscortPrimary => 0xD51B_784F,
            Self::SendHome | Self::CarPrimary | Self::EscortSecondary => 0xE3BF_959B,
            Self::CarSecondary | Self::EscortCancel | Self::CapturePerson => 0x3B24_C470,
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
        ManagedPrompt::CapturePerson => true,
        ManagedPrompt::EscortPrimary => label == Some("Start Street Twerk"),
        ManagedPrompt::EscortCancel => matches!(
            label,
            Some("Strip Top" | "Strip Naked" | "Put Outfit Back On")
        ),
        _ => false,
    }
}

fn effective_managed_label(state: &ManagedPromptState, scene_active: bool, lock_blocked: bool) -> &str {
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
    bbc_mods::i18n::translate_owned(&label.replace('\0', ""))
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
            storage.as_ptr().cast::<u8>().add(OFFSET_PROMPT_SHOWN).cast::<Option<PromptShown>>(),
        )
    };
    let prompt_stack_snapshot = if prefix.size >= MIN_PROMPT_STACK_API_SIZE {
        unsafe {
            std::ptr::read_unaligned(
                storage.as_ptr().cast::<u8>().add(OFFSET_PROMPT_STACK_SNAPSHOT)
                    .cast::<Option<PromptStackSnapshot>>(),
            )
        }
    } else {
        None
    };
    let phone_screen_state = if prefix.size >= MIN_PHONE_SCREEN_STATE_API_SIZE {
        unsafe {
            std::ptr::read_unaligned(
                storage.as_ptr().cast::<u8>().add(OFFSET_PHONE_SCREEN_STATE)
                    .cast::<Option<PhoneScreenStateFn>>(),
            )
        }
    } else {
        None
    };
    let phone_grid_snapshot = if prefix.size >= MIN_PHONE_GRID_SNAPSHOT_API_SIZE {
        unsafe {
            std::ptr::read_unaligned(
                storage.as_ptr().cast::<u8>().add(OFFSET_PHONE_GRID_SNAPSHOT)
                    .cast::<Option<PhoneGridSnapshotFn>>(),
            )
        }
    } else {
        None
    };
    let phone_open_app = if prefix.size >= MIN_PHONE_OPEN_APP_API_SIZE {
        unsafe {
            std::ptr::read_unaligned(
                storage.as_ptr().cast::<u8>().add(OFFSET_PHONE_OPEN_APP)
                    .cast::<Option<PhoneOpenApp>>(),
            )
        }
    } else {
        None
    };
    let listing_settings = if prefix.size >= MIN_LISTING_SETTINGS_API_SIZE {
        unsafe {
            let bytes = storage.as_ptr().cast::<u8>();
            let add_clone = std::ptr::read_unaligned(bytes.add(OFFSET_PHONE_APP_ADD_CLONE).cast::<Option<PhoneAppAddClone>>());
            let select_watch = std::ptr::read_unaligned(bytes.add(OFFSET_PHONE_SELECT_WATCH).cast::<Option<PhoneSelectWatch>>());
            let select_poll = std::ptr::read_unaligned(bytes.add(OFFSET_PHONE_SELECT_POLL).cast::<Option<PhoneSelectPoll>>());
            match (add_clone, select_watch, select_poll) {
                (Some(add_clone), Some(select_watch), Some(select_poll)) =>
                    Some(ListingSettingsApi { add_clone, select_watch, select_poll }),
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
    if prefix.size < MIN_GROUP_API_SIZE {
        return Err("VISE Game UI ABI does not expose interaction groups");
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
    let group_poll = unsafe {
        std::ptr::read_unaligned(
            storage
                .as_ptr()
                .cast::<u8>()
                .add(OFFSET_GROUP_POLL)
                .cast::<Option<GroupPoll>>(),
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
    let (Some(group_show), Some(group_poll), Some(group_close)) =
        (group_show, group_poll, group_close)
    else {
        return Err("VISE interaction group bridge is incomplete");
    };
    if prefix.size < MIN_PAGE_API_SIZE {
        return Err("VISE Game UI ABI does not expose pages");
    }
    let page_show = unsafe {
        std::ptr::read_unaligned(
            storage.as_ptr().cast::<u8>().add(OFFSET_PAGE_SHOW).cast::<Option<PageShow>>(),
        )
    };
    let page_close = unsafe {
        std::ptr::read_unaligned(
            storage.as_ptr().cast::<u8>().add(OFFSET_PAGE_CLOSE).cast::<Option<PageClose>>(),
        )
    };
    let page_poll = unsafe {
        std::ptr::read_unaligned(
            storage.as_ptr().cast::<u8>().add(OFFSET_PAGE_POLL).cast::<Option<PagePoll>>(),
        )
    };
    let (Some(page_show), Some(page_close), Some(page_poll)) = (page_show, page_close, page_poll)
    else {
        return Err("VISE page bridge is incomplete");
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
            storage.as_ptr().cast::<u8>().add(OFFSET_TEXT_OVERRIDE).cast::<Option<TextOverride>>(),
        )
    };
    let text_clear = unsafe {
        std::ptr::read_unaligned(
            storage.as_ptr().cast::<u8>().add(OFFSET_TEXT_CLEAR).cast::<Option<TextClear>>(),
        )
    };
    let (Some(text_override), Some(text_clear)) = (text_override, text_clear) else {
        return Err("VISE text override bridge is incomplete");
    };
    let api = GameUiBridge {
        ctx: prefix.ctx as usize,
        notice_show,
        notice_cancel: prefix.notice_cancel,
        prompt_show_for,
        prompt_pressed,
        prompt_hide,
        prompt_shown,
        prompt_stack_snapshot,
        phone_screen_state,
        phone_grid_snapshot,
        phone_open_app,
        listing_settings,
        group_show,
        group_poll,
        group_close,
        page_show,
        page_close,
        page_poll,
        phone_app_add,
        phone_app_remove,
        phone_app_poll,
        phone_contact_add,
        phone_contact_remove,
        phone_contact_poll,
        picture_rgba,
        text_override,
        text_clear,
    };
    *cached = Some(api);
    Ok(api)
}

pub(crate) fn initialize() -> Result<(), &'static str> {
    bridge().map(|_| ())
}

pub(crate) fn override_stock_text(hash: u32, text: &CStr) -> Result<(), i32> {
    let api = bridge().map_err(|_| -1)?;
    let status = unsafe { (api.text_override)(api.ctx as *mut c_void, hash, text.as_ptr()) };
    if status == VISE_OK { Ok(()) } else { Err(status) }
}

pub(crate) fn clear_stock_text(hash: u32) -> Result<(), i32> {
    let api = bridge().map_err(|_| -1)?;
    let status = unsafe { (api.text_clear)(api.ctx as *mut c_void, hash) };
    if status == VISE_OK || status == VISE_ERR_NOT_FOUND { Ok(()) } else { Err(status) }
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

    let desired = state.desired.clone();
    match if desired.is_empty() {
        None
    } else {
        Some(desired.as_str())
    } {
        None => {
            if state.id != 0 {
                let status = unsafe { (api.prompt_hide)(api.ctx as *mut c_void, state.id) };
                if status != VISE_OK {
                    tracing::warn!(
                        "intimacy[VISE]: prompt_hide({}) status={status}",
                        state.id
                    );
                }
            }
            state.dirty = false;
            state.id = 0;
            state.label.clear();
            PHONE_PROMPT_TRIGGERED.store(false, Ordering::Release);
            PHONE_PROMPT_DIAG_AT.store(0, Ordering::Relaxed);
        }
        Some(label) => {
            if state.id == 0 || state.label != label {
                if state.id != 0 {
                    let _ = unsafe { (api.prompt_hide)(api.ctx as *mut c_void, state.id) };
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
                tracing::info!("intimacy[VISE]: phone prompt registered id={id} action={CONTROL_CELLPHONE_SELECT:#010x}");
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
                let valid_status = api.prompt_shown.map(|shown| unsafe {
                    shown(api.ctx as *mut c_void, state.id, &mut valid)
                });
                let mut stack = PromptStack {
                    size: std::mem::size_of::<PromptStack>() as u32,
                    count: 0,
                    truncated: 0,
                    reserved: 0,
                    hashes: [0; 16],
                };
                let stack_status = api.prompt_stack_snapshot.map(|snapshot| unsafe {
                    snapshot(api.ctx as *mut c_void, 1000, &mut stack)
                });
                let mut phone = PhoneScreenState::new();
                let phone_status = api.phone_screen_state.map(|snapshot| unsafe {
                    snapshot(api.ctx as *mut c_void, &mut phone)
                });
                let frame_flags = PHONE_PROMPT_FRAME_FLAGS.load(Ordering::Relaxed);
                let polls = PHONE_PROMPT_POLL_COUNT.swap(0, Ordering::Relaxed);
                let frames = PHONE_PROMPT_FRAME_COUNT.swap(0, Ordering::Relaxed);
                let eligible_frames = PHONE_PROMPT_ELIGIBLE_COUNT.swap(0, Ordering::Relaxed);
                tracing::info!(
                    "intimacy[phone-prompt-diag]: id={} prompt_poll_count={polls} last_poll_status={status} last_pressed={pressed} pending={} frame_count={frames} eligible_frames={eligible_frames} fappages={} pester={} foreground={} paused={} scene={} page_busy={} group_busy={}",
                    state.id, PHONE_PROMPT_TRIGGERED.load(Ordering::Acquire),
                    frame_flags & 1 != 0, frame_flags & 2 != 0, frame_flags & 4 != 0,
                    frame_flags & 8 != 0, frame_flags & 16 != 0, page_busy(), group_busy()
                );
                if phone_status == Some(VISE_OK) {
                    tracing::info!(
                        "intimacy[phone-prompt-diag]: phone_state_status={phone_status:?} home_active={} fill_active={} overlay_busy={} focus_kind={} focus_id={:#010x} tile_id={:#010x} slot={} generations=({},{},{})",
                        phone.home_active, phone.home_fill_active, phone.native_overlay_busy,
                        phone.focused_app_kind, phone.focused_app_id, phone.focused_tile_id,
                        phone.focused_slot, phone.home_fill_generation, phone.home_clear_generation,
                        phone.home_change_generation
                    );
                } else {
                    tracing::info!("intimacy[phone-prompt-diag]: phone_state_status={phone_status:?} phone state unavailable");
                }
                if stack_status == Some(VISE_OK) {
                    let count = (stack.count as usize).min(stack.hashes.len());
                    tracing::info!(
                        "intimacy[phone-prompt-diag]: id={} valid_status={valid_status:?} valid={valid} stack_status={stack_status:?} stack_truncated={} active_hashes={:08x?}; validity does not establish visibility",
                        state.id, stack.truncated, &stack.hashes[..count]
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
    if status == VISE_OK { Ok(()) } else { Err(status) }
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
    phone.home_active != 0 && phone.home_fill_active == 0
        && phone.native_overlay_busy == 0 && matches!(phone.focused_app_kind, 1 | 3)
}

pub(crate) fn start_listing_settings_diagnostics() {
    let now = crate::now_ms();
    LISTING_DIAG_NEXT_SAMPLE_MS.store(0, Ordering::Release);
    LISTING_DIAG_LAST_LOG_MS.store(0, Ordering::Release);
    LISTING_DIAG_LAST_GENERATION.store(u64::MAX, Ordering::Release);
    LISTING_DIAG_UNTIL_MS.store(now.saturating_add(180_000), Ordering::Release);
    tracing::info!(
        "intimacy[listing-settings-diag]: started 180s VISE phone snapshot; existing listing dialog remains available"
    );
}

fn listing_diag_log_due(status: i32, generation: u64, previous: u64, last_log: u64, now: u64) -> bool {
    last_log == 0
        || (status == VISE_OK && generation != previous)
        || now.saturating_sub(last_log) >= 2_000
}

fn focused_phone_tile(grid: &PhoneGrid) -> Option<&PhoneTile> {
    usize::try_from(grid.focused_index).ok()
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
        status, phone.home_change_generation,
        LISTING_DIAG_LAST_GENERATION.load(Ordering::Acquire), last_log, now,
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
    let grid_status = api.phone_grid_snapshot.map(|snapshot| unsafe {
        snapshot(api.ctx as *mut c_void, &mut grid)
    });
    tracing::info!(
        "intimacy[listing-settings-diag]: home={} fill={} overlay={} focus_kind={} focus_id={:#010x} tile_id={:#010x} slot={} generations=({},{},{}) grid_status={grid_status:?}",
        phone.home_active, phone.home_fill_active, phone.native_overlay_busy,
        phone.focused_app_kind, phone.focused_app_id, phone.focused_tile_id,
        phone.focused_slot, phone.home_fill_generation, phone.home_clear_generation,
        phone.home_change_generation
    );
    if grid_status == Some(VISE_OK) {
        if let Some(tile) = focused_phone_tile(&grid) {
            tracing::info!(
                "intimacy[listing-settings-diag]: grid count={} changes={} inputs={} focused={} app_id={:#010x} label={:#010x} icon={:#018x} enabled={}",
                grid.count, grid.list_changes, grid.inputs_enabled, grid.focused_index,
                tile.app_id, tile.label_hash, tile.icon_key, tile.enabled
            );
        } else {
            tracing::info!(
                "intimacy[listing-settings-diag]: grid count={} changes={} inputs={} focused={} (no focused tile)",
                grid.count, grid.list_changes, grid.inputs_enabled, grid.focused_index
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

fn arm_listing_settings(control: ListingSettingsControl, state: &mut ListingSettingsState, now: u64) -> bool {
    let ctx = control.ctx as *mut c_void;
    let text = CString::new(bbc_mods::i18n::translate_owned(LISTING_TEXT))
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
    tracing::info!("intimacy[listing-settings]: clone focused; text override and select watch armed");
    true
}

fn activate_listing_settings(state: &mut ListingSettingsState, now: u64) {
    state.phase = ListingSettingsPhase::Active;
    state.started_ms = now;
    state.tier = crate::fappages::lucia_listing_tier();
    tracing::info!("intimacy[listing-settings]: clone launched tier={:?}", state.tier);
    crate::undress::request_toast("FAPPAGES", state.tier.status_label(), 4.0);
}

fn next_listing_tier(tier: crate::fappages::LuciaListingTier) -> crate::fappages::LuciaListingTier {
    use crate::fappages::LuciaListingTier;
    match tier {
        LuciaListingTier::Standard => LuciaListingTier::VipHighRoller,
        LuciaListingTier::VipHighRoller => LuciaListingTier::Paused,
        LuciaListingTier::Paused => LuciaListingTier::Standard,
    }
}

fn listing_tier_after_presses(mut tier: crate::fappages::LuciaListingTier, count: u32) -> crate::fappages::LuciaListingTier {
    for _ in 0..count % 3 {
        tier = next_listing_tier(tier);
    }
    tier
}

fn listing_settings_failed(control: ListingSettingsControl, state: &mut ListingSettingsState) {
    release_listing_settings(control, state);
    state.phase = ListingSettingsPhase::Blocked;
    crate::undress::request_toast(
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
            crate::undress::request_toast("FAPPAGES", "Rate settings unavailable. Use your listing in Fappages.", 5.0);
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
    if matches!(state.phase, ListingSettingsPhase::Idle | ListingSettingsPhase::Blocked)
        && (state.select_watched || state.text_overridden)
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
                tracing::info!("intimacy[listing-settings]: removed clone id={:#010x}", state.id);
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
        let label = CString::new(bbc_mods::i18n::translate_owned("Fappages Rates"))
            .expect("listing app label must not contain NUL bytes");
        let mut id = 0;
        let status = unsafe {
            (native.add_clone)(ctx, c"visf.fappages.rates".as_ptr(), label.as_ptr(), SETTINGS_APP_ICON, SETTINGS_APP_ID, &mut id)
        };
        if (status != VISE_OK && status != VISE_ERR_UNAVAILABLE) || id == 0 {
            tracing::warn!("intimacy[listing-settings]: register clone status={status} id={id:#010x}");
            if first_attempt {
                crate::undress::request_toast("FAPPAGES", "Rate settings unavailable. Use your listing in Fappages.", 5.0);
            }
            return;
        }
        state.id = id;
        tracing::info!("intimacy[listing-settings]: registered clone id={id:#010x} stock={SETTINGS_APP_ID:#010x}");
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
            tracing::warn!("intimacy[listing-settings]: phone closed or state unavailable status={status}");
        }
        release_listing_settings(control, &mut state);
        state.phase = ListingSettingsPhase::Idle;
        return;
    }
    let clone_focused = phone.focused_app_kind == 1 && phone.focused_app_id == state.id;
    if opened == state.id {
        if state.phase != ListingSettingsPhase::Armed {
            tracing::warn!("intimacy[listing-settings]: clone launch not armed; leaving stock settings unchanged");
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
        ListingSettingsPhase::Armed if !clone_focused && now.saturating_sub(state.started_ms) >= 2_000 => {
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
                tracing::info!("intimacy[listing-settings]: returned to phone home; restoring stock rows");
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
                crate::fappages::queue_lucia_listing_tier(state.tier);
                tracing::info!("intimacy[listing-settings]: presses={count} tier={:?}", state.tier);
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
    let localized = label.map(localized_prompt_label);
    match localized.as_deref() {
        None => {
            if state.id != 0 {
                let status = unsafe { (api.prompt_hide)(api.ctx as *mut c_void, state.id) };
                if status != VISE_OK {
                    tracing::warn!("intimacy[VISE]: targeted prompt_hide({}) status={status}", state.id);
                }
            }
            state.id = 0;
            state.label.clear();
            TARGETED_PROMPT_TRIGGERED.store(false, Ordering::Release);
            TARGETED_PROMPT_ACTIVE.store(false, Ordering::Release);
        }
        Some(label) => {
            if state.id == 0 || state.label != label {
                if state.id != 0 {
                    let _ = unsafe { (api.prompt_hide)(api.ctx as *mut c_void, state.id) };
                    state.id = 0;
                }
                let Ok(text) = CString::new(label) else {
                    tracing::error!("intimacy[VISE]: targeted prompt contains invalid text");
                    return;
                };
                let mut id = 0;
                let status = unsafe {
                    (api.prompt_show_for)(
                        api.ctx as *mut c_void,
                        text.as_ptr(),
                        CONTROL_TARGETED_PERSON,
                        &mut id,
                    )
                };
                if status != VISE_OK || id == 0 {
                    tracing::error!("intimacy[VISE]: targeted prompt_show_for status={status}, id={id}");
                    return;
                }
                state.id = id;
                state.label.clear();
                state.label.push_str(label);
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

        let desired = effective_managed_label(
            &state,
            crate::is_scene_active(),
            crate::followup_lock_blocked(),
        );
        if managed_prompt_needs_reconcile(&state, desired, dirty & bit != 0) {
            if desired.is_empty() {
                MANAGED_PROMPT_TRIGGERED.fetch_and(!bit, Ordering::AcqRel);
                if state.id != 0 {
                    let _ = unsafe { (api.prompt_hide)(api.ctx as *mut c_void, state.id) };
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
            if state.id == 0 || state.action != ManagedPrompt::from_index(index).action()
                || state.label != desired
            {
                if state.id != 0 {
                    let _ = unsafe { (api.prompt_hide)(api.ctx as *mut c_void, state.id) };
                }
                let Ok(text) = CString::new(desired) else {
                    MANAGED_PROMPT_DIRTY.fetch_or(bit, Ordering::Release);
                    continue;
                };
                let mut id = 0;
                let status = unsafe {
                    (api.prompt_show_for)(
                        api.ctx as *mut c_void,
                        text.as_ptr(),
                        ManagedPrompt::from_index(index).action(),
                        &mut id,
                    )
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
                        current.action = ManagedPrompt::from_index(index).action();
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
            tracing::warn!(
                "intimacy[VISE]: managed prompt_pressed({id}) status={status}"
            );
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

pub(crate) fn request_group(heading: &str, choices: &[&str]) -> Result<(), &'static str> {
    if choices.is_empty() || choices.len() > 4 {
        return Err("interaction groups require between one and four choices");
    }
    let Ok(mut state) = GROUP_STATE.lock() else {
        return Err("interaction group state mutex poisoned");
    };
    state.pending = Some(GroupRequest {
        heading: heading.to_owned(),
        choices: choices.iter().map(|choice| (*choice).to_owned()).collect(),
    });
    state.last_open_attempt_ms = 0;
    Ok(())
}

pub(crate) fn request_close_group() {
    GROUP_CLOSE_PENDING.store(true, Ordering::Release);
}

pub(crate) fn group_busy() -> bool {
    GROUP_STATE
        .lock()
        .is_ok_and(|state| state.id != 0 || state.pending.is_some())
        || GROUP_CLOSE_PENDING.load(Ordering::Acquire)
}

pub(crate) fn has_group_work() -> bool {
    group_busy()
}

/// Opens, polls, and closes VISE interaction groups exclusively on the script thread.
pub(crate) fn pump_group() -> Option<u8> {
    let api = match bridge() {
        Ok(api) => api,
        Err(reason) => {
            tracing::debug!("intimacy[VISE]: interaction group bridge not ready: {reason}");
            return None;
        }
    };

    if GROUP_CLOSE_PENDING.swap(false, Ordering::AcqRel) {
        let id = GROUP_STATE
            .lock()
            .ok()
            .map(|state| state.id)
            .unwrap_or(0);
        if id != 0 {
            let status = unsafe { (api.group_close)(api.ctx as *mut c_void, id) };
            if status != VISE_OK && status != VISE_ERR_NOT_FOUND {
                GROUP_CLOSE_PENDING.store(true, Ordering::Release);
                return None;
            }
        }
        if let Ok(mut state) = GROUP_STATE.lock() {
            state.id = 0;
            state.pending = None;
            state.last_open_attempt_ms = 0;
        }
        return None;
    }

    let Some((id, pending)) = GROUP_STATE
        .lock()
        .ok()
        .map(|state| (state.id, state.pending.clone()))
    else {
        return None;
    };

    if id == 0 {
        let request = pending?;
        let now = crate::now_ms();
        if GROUP_STATE
            .lock()
            .ok()
            .is_some_and(|state| now.saturating_sub(state.last_open_attempt_ms) < 250)
        {
            return None;
        }
        if let Ok(mut state) = GROUP_STATE.lock() {
            state.last_open_attempt_ms = now.max(1);
        }
        let heading = CString::new(request.heading.replace('\0', "")).ok()?;
        let choices: Vec<CString> = request
            .choices
            .iter()
            .map(|choice| CString::new(choice.replace('\0', "")).unwrap_or_default())
            .collect();
        let choice_ptrs: Vec<*const i8> = choices.iter().map(|choice| choice.as_ptr()).collect();
        let mut new_id = 0;
        let status = unsafe {
            (api.group_show)(
                api.ctx as *mut c_void,
                heading.as_ptr(),
                choice_ptrs.as_ptr(),
                choice_ptrs.len() as u32,
                &mut new_id,
            )
        };
        if status != VISE_OK || new_id == 0 {
            tracing::debug!(
                "intimacy[VISE]: group_show retry pending status={status}, id={new_id}"
            );
            return None;
        }
        if let Ok(mut state) = GROUP_STATE.lock() {
            state.id = new_id;
            state.pending = None;
        }
        tracing::info!(
            "intimacy[VISE]: interaction group opened (id={new_id}, choices={})",
            choice_ptrs.len()
        );
        return None;
    }

    let mut choice = 0;
    let status = unsafe { (api.group_poll)(api.ctx as *mut c_void, id, &mut choice) };
    if status != VISE_OK {
        tracing::warn!("intimacy[VISE]: group_poll({id}) status={status}");
        if status == VISE_ERR_NOT_FOUND {
            if let Ok(mut state) = GROUP_STATE.lock() {
                if state.id == id {
                    state.id = 0;
                    state.pending = None;
                }
            }
        }
        return None;
    }
    if !(1..=4).contains(&choice) {
        return None;
    }
    if let Ok(mut state) = GROUP_STATE.lock() {
        if state.id == id {
            state.id = 0;
        }
    }
    tracing::info!("intimacy[VISE]: interaction group selected slot={choice}");
    Some(choice as u8)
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
            tracing::warn!(
                "intimacy[VISE]: phone_app_add({app:?}) status={status}, id={id}"
            );
            return false;
        }
        state.id = id;
        state.label.clone_from(&localized_label);
        state.icon_key = icon_key;
    }

    let mut opened_id = 0;
    let status =
        unsafe { (api.phone_app_poll)(api.ctx as *mut c_void, state.id, &mut opened_id) };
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
        tracing::warn!(
            "intimacy[VISE]: picture_rgba({app:?}) status={status}, key={key:#018x}"
        );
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

pub(crate) fn load_rgba_picture(
    name: &str,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> Option<u64> {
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
    PHONE_APP_PICTURES
        .lock()
        .ok()
        .and_then(|pictures| {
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
    let status =
        unsafe { (api.phone_contact_poll)(api.ctx as *mut c_void, state.id, &mut event) };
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

pub(crate) fn request_page(
    heading: &str,
    body: &str,
    buttons: &[&str],
) -> Result<(), &'static str> {
    if buttons.is_empty() || buttons.len() > 5 {
        return Err("page must have one to five buttons");
    }
    let Ok(mut state) = PAGE_STATE.lock() else {
        return Err("page state mutex poisoned");
    };
    state.pending = Some(PageRequest {
        heading: heading.to_owned(),
        body: body.to_owned(),
        buttons: buttons.iter().map(|text| (*text).to_owned()).collect(),
    });
    Ok(())
}

pub(crate) fn request_close_page() {
    PAGE_CLOSE_PENDING.store(true, Ordering::Release);
}

pub(crate) fn page_busy() -> bool {
    PAGE_STATE
        .lock()
        .is_ok_and(|state| state.handle != 0 || state.pending.is_some())
        || PAGE_CLOSE_PENDING.load(Ordering::Acquire)
}

pub(crate) fn has_page_work() -> bool {
    page_busy()
}

/// Opens, polls, and closes VISE pages exclusively on the script thread.
pub(crate) fn pump_page() -> Option<u8> {
    let api = match bridge() {
        Ok(api) => api,
        Err(reason) => {
            tracing::error!("intimacy[VISE]: page bridge unavailable: {reason}");
            if let Ok(mut state) = PAGE_STATE.lock() {
                if state.handle == 0 {
                    state.pending = None;
                    PAGE_CLOSE_PENDING.store(false, Ordering::Release);
                }
            }
            return None;
        }
    };
    pump_page_with(
        &PAGE_STATE,
        &PAGE_CLOSE_PENDING,
        PageApi {
            ctx: api.ctx as *mut c_void,
            show: api.page_show,
            close: api.page_close,
            poll: api.page_poll,
        },
    )
}

fn pump_page_with(
    page: &Mutex<PageState>,
    close_pending: &AtomicBool,
    api: PageApi,
) -> Option<u8> {
    if close_pending.load(Ordering::Acquire) {
        let handle = page.lock().ok()?.handle;
        if handle != 0 {
            let status = unsafe { (api.close)(api.ctx, handle) };
            if status != VISE_OK {
                tracing::warn!("intimacy[VISE]: page_close({handle}) status={status}");
                if status != VISE_ERR_NOT_FOUND {
                    return None;
                }
            }
        }
        let mut state = page.lock().ok()?;
        if state.handle == handle {
            state.handle = 0;
            state.pending = None;
            state.selected = None;
        }
        close_pending.store(false, Ordering::Release);
        return None;
    }
    let mut handle = page.lock().ok().map(|state| state.handle)?;
    if handle == 0 {
        let request = page.lock().ok()?.pending.take()?;
        let heading = CString::new(request.heading.replace('\0', "")).ok()?;
        let body = CString::new(request.body.replace('\0', "")).ok()?;
        let buttons: Vec<CString> = request
            .buttons
            .into_iter()
            .map(|text| CString::new(text.replace('\0', "")).expect("NUL removed"))
            .collect();
        let button_ptrs: Vec<_> = buttons.iter().map(|text| text.as_ptr()).collect();
        let status = unsafe {
            (api.show)(
                api.ctx,
                heading.as_ptr(),
                body.as_ptr(),
                button_ptrs.as_ptr(),
                button_ptrs.len() as u32,
                VISE_PAGE_PRIORITY,
                VISE_PAGE_BACKGROUND,
                &mut handle,
            )
        };
        if status != VISE_OK || handle == 0 {
            tracing::error!("intimacy[VISE]: page_show status={status}, handle={handle}");
            return None;
        }
        if let Ok(mut state) = page.lock() {
            state.handle = handle;
        }
        tracing::info!(
            "intimacy[VISE]: page opened handle={handle} buttons={}",
            button_ptrs.len()
        );
    }
    if close_pending.load(Ordering::Acquire) {
        return None;
    }
    let selected = page.lock().ok()?.selected;
    let slot = if let Some(slot) = selected {
        slot
    } else {
        let mut slot = 0;
        let status = unsafe { (api.poll)(api.ctx, handle, &mut slot) };
        if status != VISE_OK {
            tracing::warn!("intimacy[VISE]: page_poll({handle}) status={status}");
            if status == VISE_ERR_NOT_FOUND {
                let mut state = page.lock().ok()?;
                if state.handle == handle {
                    state.handle = 0;
                    state.selected = None;
                }
            }
            return None;
        }
        if !(1..=5).contains(&slot) {
            return None;
        }
        let slot = slot as u8;
        page.lock().ok()?.selected = Some(slot);
        slot
    };
    let close_status = unsafe { (api.close)(api.ctx, handle) };
    if close_status != VISE_OK && close_status != VISE_ERR_NOT_FOUND {
        tracing::warn!("intimacy[VISE]: page_close({handle}) status={close_status}");
        return None;
    }
    let mut state = page.lock().ok()?;
    if state.handle == handle {
        state.handle = 0;
        state.selected = None;
    }
    Some(slot)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct FakeListingSettings {
        select: bool,
        text: bool,
        fail_select: bool,
        fail_select_release: bool,
    }

    unsafe extern "C" fn fake_listing_clone(_: *mut c_void, _: *const i8, _: *const i8, _: u64, _: u32, _: *mut u32) -> i32 {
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

    unsafe extern "C" fn fake_listing_text_override(ctx: *mut c_void, hash: u32, _: *const i8) -> i32 {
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
        assert_eq!((state.select_watched, state.text_overridden), (false, false));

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
        use crate::fappages::LuciaListingTier::*;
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

    #[derive(Default)]
    struct FakePage {
        buttons: Vec<String>,
        slot: i32,
        polls: u32,
        closes: u32,
        close_failures: u32,
        show_failure: bool,
    }

    unsafe extern "C" fn fake_page_show(
        ctx: *mut c_void,
        _: *const i8,
        _: *const i8,
        buttons: *const *const i8,
        count: u32,
        _: u32,
        _: u32,
        handle: *mut u64,
    ) -> i32 {
        let fake = unsafe { &mut *(ctx as *mut FakePage) };
        if fake.show_failure {
            return VISE_ERR_UNAVAILABLE;
        }
        let buttons = unsafe { std::slice::from_raw_parts(buttons, count as usize) };
        fake.buttons = buttons.iter().map(|&text| {
            unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned()
        }).collect();
        unsafe { *handle = 42 };
        VISE_OK
    }

    unsafe extern "C" fn fake_page_poll(ctx: *mut c_void, _: u64, slot: *mut i32) -> i32 {
        let fake = unsafe { &mut *(ctx as *mut FakePage) };
        fake.polls += 1;
        unsafe { *slot = std::mem::take(&mut fake.slot) };
        VISE_OK
    }

    unsafe extern "C" fn fake_page_close(ctx: *mut c_void, _: u64) -> i32 {
        let fake = unsafe { &mut *(ctx as *mut FakePage) };
        fake.closes += 1;
        if fake.close_failures > 0 {
            fake.close_failures -= 1;
            VISE_ERR_UNAVAILABLE
        } else {
            VISE_OK
        }
    }

    fn fake_page_api(fake: &mut FakePage) -> PageApi {
        PageApi {
            ctx: fake as *mut FakePage as *mut c_void,
            show: fake_page_show,
            close: fake_page_close,
            poll: fake_page_poll,
        }
    }

    fn queued_phone_page() -> Mutex<PageState> {
        Mutex::new(PageState {
            handle: 0,
            pending: Some(PageRequest {
                heading: "Listing".into(),
                body: "Details".into(),
                buttons: vec!["Book".into(), "Back".into()],
            }),
            selected: None,
        })
    }

    #[test]
    fn phone_page_waits_for_close_before_delivering_selection() {
        let page = queued_phone_page();
        let closing = AtomicBool::new(false);
        let mut fake = FakePage { slot: 1, close_failures: 1, ..FakePage::default() };
        let api = fake_page_api(&mut fake);
        assert_eq!(pump_page_with(&page, &closing, api), None);
        assert_eq!(fake.buttons, ["Book", "Back"]);
        assert_eq!(page.lock().unwrap().handle, 42);
        assert_eq!(pump_page_with(&page, &closing, api), Some(1));
        assert_eq!(fake.polls, 1);
        assert_eq!(fake.closes, 2);
        assert_eq!(page.lock().unwrap().handle, 0);
        assert_eq!(pump_page_with(&page, &closing, api), None);
    }

    #[test]
    fn cancelling_phone_page_retries_close_without_delivering_a_choice() {
        let page = queued_phone_page();
        let closing = AtomicBool::new(false);
        let mut fake = FakePage::default();
        let api = fake_page_api(&mut fake);
        assert_eq!(pump_page_with(&page, &closing, api), None);
        fake.slot = 1;
        fake.close_failures = 1;
        closing.store(true, Ordering::Release);
        assert_eq!(pump_page_with(&page, &closing, api), None);
        assert!(closing.load(Ordering::Acquire));
        assert_eq!(page.lock().unwrap().handle, 42);
        assert_eq!(pump_page_with(&page, &closing, api), None);
        assert!(!closing.load(Ordering::Acquire));
        assert_eq!(fake.polls, 1);
        assert_eq!(page.lock().unwrap().handle, 0);
    }

    #[test]
    fn failed_phone_page_open_does_not_deliver_a_choice() {
        let page = queued_phone_page();
        let closing = AtomicBool::new(false);
        let mut fake = FakePage { show_failure: true, ..FakePage::default() };
        assert_eq!(pump_page_with(&page, &closing, fake_page_api(&mut fake)), None);
        let state = page.lock().unwrap();
        assert_eq!(state.handle, 0);
        assert!(state.pending.is_none());
        assert_eq!(fake.polls, 0);
        assert_eq!(fake.closes, 0);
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
            let mut queued = prompt.try_lock().expect("prompt lock held across host call");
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
            bbc_mods::i18n::translate_owned_for("zh-CN", "Start Street Twerk"),
            "开始街头热舞"
        );
        assert_eq!(localized_prompt_label("Start Street Twerk"), bbc_mods::i18n::translate_owned("Start Street Twerk"));
        assert!(!localized_prompt_label("Flirt\0").contains('\0'));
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
        assert!(!managed_prompt_allows_lock(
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
        assert!(!managed_prompt_needs_reconcile(&state, &state.desired, false));
        assert!(managed_prompt_needs_reconcile(
            &state,
            effective_managed_label(&state, false, true),
            false
        ));
        state.allow_during_lock = true;
        assert_eq!(effective_managed_label(&state, false, true), "Next Twerk Style");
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
        assert_eq!(core::mem::offset_of!(PhoneScreenState, home_fill_generation), 32);
        assert_eq!(core::mem::offset_of!(PhoneScreenState, overlay_label), 64);
        assert_eq!(OFFSET_PROMPT_PRESSED, 72);
        assert_eq!(OFFSET_PROMPT_HIDE, 80);
        assert_eq!(OFFSET_GROUP_SHOW, 88);
        assert_eq!(OFFSET_GROUP_POLL, 96);
        assert_eq!(OFFSET_GROUP_CLOSE, 104);
        assert_eq!(MIN_GROUP_API_SIZE, 112);
        assert_eq!(OFFSET_PROMPT_SHOW_FOR, 688);
        assert_eq!(MIN_PROMPT_API_SIZE, 704);
        assert_eq!(OFFSET_PAGE_SHOW, 112);
        assert_eq!(OFFSET_PAGE_CLOSE, 120);
        assert_eq!(OFFSET_PAGE_POLL, 136);
        assert_eq!(MIN_PAGE_API_SIZE, 144);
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
        assert_eq!(VISE_PAGE_PRIORITY, 0);
        assert_eq!(VISE_PAGE_BACKGROUND, 6);
    }
}
