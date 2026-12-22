//! VISE-required Game UI ABI bridge.
//!
//! VISF remains standalone: callers explicitly fall back to the existing native path when
//! `vise_core.dll` is absent or the requested surface is unavailable.

use std::ffi::{CStr, CString, c_void};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};

// Game UI is an append-only v1 table. New APIs are capability-gated by table `size`
// and field presence, while VISE_CORE_HOST ABI is versioned separately.
const VISE_GAMEUI_API_VERSION: u32 = 1;
const VISE_OK: i32 = 0;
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
const OFFSET_PAGE_SHOW: usize = 112;
const OFFSET_PAGE_CLOSE: usize = 120;
const OFFSET_PAGE_POLL: usize = 136;
const MIN_PAGE_API_SIZE: u32 = 144;
const OFFSET_PHONE_APP_ADD: usize = 144;
const OFFSET_PHONE_APP_REMOVE: usize = 152;
const OFFSET_PHONE_APP_POLL: usize = 384;
const MIN_PHONE_APP_API_SIZE: u32 = 392;
const OFFSET_PHONE_CONTACT_CALLABLE_ADD: usize = 648;
const OFFSET_PHONE_CONTACT_CALLABLE_REMOVE: usize = 656;
const OFFSET_PHONE_CONTACT_CALLABLE_POLL: usize = 672;
const MIN_PHONE_CONTACT_API_SIZE: u32 = 680;
const OFFSET_PICTURE_RGBA: usize = 592;
const MIN_PICTURE_RGBA_API_SIZE: u32 = 600;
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
type PhoneAppAdd =
    unsafe extern "C" fn(*mut c_void, *const i8, *const i8, u64, *mut u32) -> i32;
type PhoneAppRemove = unsafe extern "C" fn(*mut c_void, u32) -> i32;
type PhoneAppPoll = unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32;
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
}

static BRIDGE: OnceLock<Mutex<Option<GameUiBridge>>> = OnceLock::new();
static PHONE_PROMPT: Mutex<PhonePromptState> = Mutex::new(PhonePromptState {
    id: 0,
    label: String::new(),
    desired: String::new(),
    dirty: false,
});
static PHONE_PROMPT_TRIGGERED: AtomicBool = AtomicBool::new(false);
static TARGETED_PROMPT: Mutex<PhonePromptState> = Mutex::new(PhonePromptState {
    id: 0,
    label: String::new(),
    desired: String::new(),
    dirty: false,
});
static TARGETED_PROMPT_TRIGGERED: AtomicBool = AtomicBool::new(false);
static TARGETED_PROMPT_ACTIVE: AtomicBool = AtomicBool::new(false);
const MANAGED_PROMPT_COUNT: usize = 8;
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
static PHONE_APP_PICTURES: LazyLock<Mutex<[u64; PHONE_APP_COUNT]>> =
    LazyLock::new(|| Mutex::new([0; PHONE_APP_COUNT]));
const PHONE_CONTACT_COUNT: usize = 6;
static PHONE_CONTACTS: LazyLock<Mutex<Vec<PhoneContactState>>> =
    LazyLock::new(|| Mutex::new((0..PHONE_CONTACT_COUNT).map(|_| PhoneContactState::empty()).collect()));

struct PageState {
    handle: u64,
    pending: Option<PageRequest>,
}

struct PageRequest {
    heading: String,
    body: String,
    buttons: [String; 3],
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

const PHONE_APP_COUNT: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PhoneApp {
    Fappages = 0,
    Pester = 1,
    Strangers = 2,
}

struct PhoneAppState {
    id: u32,
    label: String,
    icon_key: u64,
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
}

impl ManagedPrompt {
    const fn action(self) -> u32 {
        match self {
            Self::SpendTime | Self::FurniturePrimary | Self::EscortPrimary => 0xD51B_784F,
            Self::SendHome | Self::CarPrimary | Self::EscortSecondary => 0xE3BF_959B,
            Self::CarSecondary | Self::EscortCancel => 0x3B24_C470,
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
            _ => Self::EscortCancel,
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
        ManagedPrompt::EscortPrimary => label == Some("Start Street Twerk"),
        ManagedPrompt::EscortCancel => matches!(
            label,
            Some("Strip Top" | "Strip Naked" | "Put Outfit Back On")
        ),
        _ => false,
    }
}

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
    let api = GameUiBridge {
        ctx: prefix.ctx as usize,
        notice_show,
        notice_cancel: prefix.notice_cancel,
        prompt_show_for,
        prompt_pressed,
        prompt_hide,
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
    };
    *cached = Some(api);
    Ok(api)
}

pub(crate) fn initialize() -> Result<(), &'static str> {
    bridge().map(|_| ())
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
    }
}

fn pump_phone_book() {
    let Ok(api) = bridge() else {
        return;
    };
    let Ok(mut state) = PHONE_PROMPT.lock() else {
        return;
    };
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
            }
            let mut pressed = 0;
            let status =
                unsafe { (api.prompt_pressed)(api.ctx as *mut c_void, state.id, &mut pressed) };
            if status == VISE_OK {
                if pressed != 0 {
                    PHONE_PROMPT_TRIGGERED.store(true, Ordering::Release);
                }
            } else {
                tracing::warn!(
                    "intimacy[VISE]: prompt_pressed({}) status={status}",
                    state.id
                );
            }
            state.dirty = false;
        }
    }
}

pub(crate) fn pump_queued_phone_book_prompt() {
    pump_phone_book();
}

pub(crate) fn take_phone_book_triggered() -> bool {
    PHONE_PROMPT_TRIGGERED.swap(false, Ordering::AcqRel)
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
    let label = if crate::is_scene_active()
        || (crate::followup_lock_blocked() && !allow_during_lock)
    {
        None
    } else {
        label
    };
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

        if dirty & bit != 0 {
            if state.desired.is_empty() {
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
                || state.label != state.desired
            {
                if state.id != 0 {
                    let _ = unsafe { (api.prompt_hide)(api.ctx as *mut c_void, state.id) };
                }
                let Ok(text) = CString::new(state.desired.as_str()) else {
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
                        current.label.clone_from(&state.desired);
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
    if crate::followup_lock_blocked() && !allow_during_lock {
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
    (!crate::followup_lock_blocked() || allow_during_lock)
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
    if *cached != 0 {
        return Some(*cached);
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
    *cached = key;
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
        .and_then(|pictures| (pictures[app as usize] != 0).then_some(pictures[app as usize]))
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
    buttons: [&str; 3],
) -> Result<(), &'static str> {
    let Ok(mut state) = PAGE_STATE.lock() else {
        return Err("page state mutex poisoned");
    };
    state.pending = Some(PageRequest {
        heading: heading.to_owned(),
        body: body.to_owned(),
        buttons: buttons.map(str::to_owned),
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
            return None;
        }
    };
    if PAGE_CLOSE_PENDING.load(Ordering::Acquire) {
        let handle = PAGE_STATE.lock().ok().map(|mut state| {
            let handle = state.handle;
            state.handle = 0;
            state.pending = None;
            handle
        })?;
        if handle != 0 {
            let status = unsafe { (api.page_close)(api.ctx as *mut c_void, handle) };
            if status != VISE_OK {
                tracing::warn!("intimacy[VISE]: page_close({handle}) status={status}");
                if status != VISE_ERR_NOT_FOUND {
                    return None;
                }
            }
        }
        PAGE_CLOSE_PENDING.store(false, Ordering::Release);
        return None;
    }
    let mut handle = PAGE_STATE.lock().ok().map(|state| state.handle)?;
    if handle == 0 {
        let request = PAGE_STATE.lock().ok()?.pending.take()?;
        let heading = CString::new(request.heading.replace('\0', "")).ok()?;
        let body = CString::new(request.body.replace('\0', "")).ok()?;
        let buttons: [CString; 3] = request
            .buttons
            .map(|text| CString::new(text.replace('\0', "")).unwrap_or_default());
        let button_ptrs = [buttons[0].as_ptr(), buttons[1].as_ptr(), buttons[2].as_ptr()];
        let status = unsafe {
            (api.page_show)(
                api.ctx as *mut c_void,
                heading.as_ptr(),
                body.as_ptr(),
                button_ptrs.as_ptr(),
                3,
                VISE_PAGE_PRIORITY,
                VISE_PAGE_BACKGROUND,
                &mut handle,
            )
        };
        if status != VISE_OK || handle == 0 {
            tracing::error!("intimacy[VISE]: page_show status={status}, handle={handle}");
            return None;
        }
        if let Ok(mut state) = PAGE_STATE.lock() {
            state.handle = handle;
        }
    }
    let mut slot = 0;
    let status = unsafe { (api.page_poll)(api.ctx as *mut c_void, handle, &mut slot) };
    if status != VISE_OK {
        tracing::warn!("intimacy[VISE]: page_poll({handle}) status={status}");
        if let Ok(mut state) = PAGE_STATE.lock() {
            if state.handle == handle {
                state.handle = 0;
                state.pending = None;
            }
        }
        return None;
    }
    if !(1..=3).contains(&slot) {
        return None;
    }
    if let Ok(mut state) = PAGE_STATE.lock() {
        if state.handle == handle {
            state.handle = 0;
        }
    }
    let close_status = unsafe { (api.page_close)(api.ctx as *mut c_void, handle) };
    if close_status != VISE_OK {
        tracing::warn!("intimacy[VISE]: page_close({handle}) status={close_status}");
    }
    Some(slot as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn street_empty_lock_prompts_are_the_only_escort_lock_exceptions() {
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
    fn game_ui_prefix_matches_exported_prefix_layout() {
        assert_eq!(core::mem::offset_of!(GameUiPrefix, size), 0);
        assert_eq!(core::mem::offset_of!(GameUiPrefix, version), 4);
        assert_eq!(core::mem::offset_of!(GameUiPrefix, available), 8);
        assert_eq!(core::mem::offset_of!(GameUiPrefix, ctx), 16);
        assert_eq!(core::mem::offset_of!(GameUiPrefix, status), 24);
        assert_eq!(core::mem::offset_of!(GameUiPrefix, notice_show), 32);
        assert_eq!(core::mem::offset_of!(GameUiPrefix, notice_cancel), 40);
        assert_eq!(std::mem::size_of::<GameUiPrefix>(), 48);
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
