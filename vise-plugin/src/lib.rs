use std::ffi::CString;
use std::ffi::c_void;
use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
use windows_sys::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
    GetModuleFileNameW, GetModuleHandleExW, GetModuleHandleW, GetProcAddress,
};
use windows_sys::Win32::System::Threading::GetCurrentProcess;
use windows_sys::Win32::System::Memory::{
    MEM_COMMIT, MEMORY_BASIC_INFORMATION, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE,
    PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY, PAGE_PROTECTION_FLAGS,
    PAGE_READWRITE, VirtualAlloc, VirtualFree, VirtualProtect, VirtualQuery,
};

#[cfg(not(all(target_os = "windows", target_arch = "x86_64")))]
compile_error!("the VISE plugin target requires Windows x86-64");

const VISE_ABI_MAJOR: u16 = 1;
const VISE_ABI_MINOR: u16 = 10;
const VISE_OK: i32 = 0;
/// `joaat("HUD_PauseMenu")`: the title's own pause-menu AnimPostFX stack (world blur + darken),
/// the same effect `scripts/lib/ui_kit_game.luau::G.blur` plays for VISE pause screens.
const PAUSE_LOOK_STACK_HASH: u64 = 0xF408_9660;
/// `GRAPHICS::_PLAY_ANIMPOSTFX_STACKHASH`, `_STOP_ANIMPOSTFX_STACKHASH` and
/// `_IS_ANIMPOSTFX_STACKHASH_PLAYING` (docs/re-deep/interiors-props-timecycles-1.0.2.1.json).
const NATIVE_PLAY_ANIMPOSTFX_STACKHASH: u64 = 0x4750_A74C_6472_A2B3;
const NATIVE_STOP_ANIMPOSTFX_STACKHASH: u64 = 0x0A91_EC79_125A_3413;
const NATIVE_IS_ANIMPOSTFX_STACKHASH_PLAYING: u64 = 0x651F_95D8_1107_C58A;
static BLUR_OWNED: AtomicBool = AtomicBool::new(false);
static BLUR_LAST_STATE: AtomicU8 = AtomicU8::new(0xFF);
static BLUR_LAST_DESIRED: AtomicU8 = AtomicU8::new(0);
const VISE_ERR_INVALID_ARG: i32 = 1;
const VISE_ERR_ABI_MISMATCH: i32 = 2;
const VISE_ERR_NOT_SUPPORTED: i32 = 3;
const VISE_ERR_INTERNAL: i32 = 8;
const VISE_LOG_INFO: i32 = 2;
const VISE_LOG_WARN: i32 = 3;
const VISE_HOOK_MAX_EXPECTED_BYTES: usize = 32;

type Status = i32;

#[repr(C)]
#[derive(Clone, Copy)]
struct AbiHeader {
    size: u32,
    abi_major: u16,
    abi_minor: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct StrView {
    data: *const u8,
    len: usize,
}

#[repr(C)]
struct TargetImageInfo {
    size: u32,
    coff_timestamp: u32,
    base_address: u64,
    image_size: u64,
    build: StrView,
}

#[repr(C)]
struct HookDesc {
    size: u32,
    flags: u32,
    target_rva: u64,
    detour: *mut c_void,
    original: *mut *mut c_void,
    expected: *const u8,
    expected_len: u32,
    reserved: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Handle {
    id: u32,
    generation: u32,
}

type OpaqueFn = unsafe extern "C" fn();
type LogFn = unsafe extern "C" fn(*mut c_void, i32, StrView);
type TickFn = unsafe extern "C" fn(*mut c_void, f64);
type RegisterTickFn =
    unsafe extern "C" fn(*mut c_void, Option<TickFn>, *mut c_void, *mut Handle) -> Status;
type UnregisterTickFn = unsafe extern "C" fn(*mut c_void, Handle) -> Status;
type QueryCapabilityFn = unsafe extern "C" fn(*mut c_void, StrView, *mut i32) -> Status;
type TargetImageFn = unsafe extern "C" fn(*mut c_void, *mut TargetImageInfo) -> Status;
type RegisterHookFn = unsafe extern "C" fn(*mut c_void, *const HookDesc, *mut Handle) -> Status;
type UnregisterHookFn = unsafe extern "C" fn(*mut c_void, Handle) -> Status;
type InvokeNativeFn = unsafe extern "C" fn(*mut c_void, u64, *mut NativeCtx) -> Status;

#[repr(C)]
struct NativeCtx {
    size: u32,
    arg_count: u32,
    return_count: u32,
    flags: u32,
    args: [u64; 32],
    returns: [u64; 4],
}

type MenuExtHandle = u64;
type MenuToggleFn = unsafe extern "C" fn(*mut c_void, i32);
type MenuListFn = unsafe extern "C" fn(*mut c_void, i32);
type RegisterSubmenuFn =
    unsafe extern "C" fn(*const i8, *const i8, *const i8, *mut MenuExtHandle) -> Status;
type UnregisterSubmenuFn = unsafe extern "C" fn(MenuExtHandle) -> Status;
type RegisterToggleFn = unsafe extern "C" fn(
    *const i8,
    *const i8,
    *const i8,
    i32,
    Option<MenuToggleFn>,
    *mut c_void,
    *mut MenuExtHandle,
) -> Status;
type RegisterListFn = unsafe extern "C" fn(
    *const i8,
    *const i8,
    *const i8,
    *const *const i8,
    u32,
    i32,
    Option<MenuListFn>,
    *mut c_void,
    *mut MenuExtHandle,
) -> Status;
type UnregisterItemFn = unsafe extern "C" fn(MenuExtHandle) -> Status;
type GetMenuExtFn = unsafe extern "C" fn() -> *const MenuExtApi;

#[repr(C)]
struct MenuExtApi {
    size: u32,
    abi_major: u16,
    abi_minor: u16,
    register_submenu: Option<RegisterSubmenuFn>,
    unregister_submenu: Option<UnregisterSubmenuFn>,
    register_action: Option<OpaqueFn>,
    register_toggle: Option<RegisterToggleFn>,
    unregister_item: Option<UnregisterItemFn>,
    set_toggle_state: Option<OpaqueFn>,
    is_menu_open: Option<OpaqueFn>,
    register_int: Option<OpaqueFn>,
    register_float: Option<OpaqueFn>,
    register_list: Option<RegisterListFn>,
    register_header: Option<OpaqueFn>,
    set_int: Option<OpaqueFn>,
    set_float: Option<OpaqueFn>,
    set_list_index: Option<OpaqueFn>,
    register_info: Option<OpaqueFn>,
    set_info_text: Option<OpaqueFn>,
    set_label: Option<OpaqueFn>,
    set_description: Option<OpaqueFn>,
    set_visible: Option<OpaqueFn>,
}

const _: () = {
    assert!(std::mem::offset_of!(MenuExtApi, register_list) == 80);
    assert!(std::mem::size_of::<MenuExtApi>() == 160);
};

#[repr(C)]
pub struct HostApi {
    size: u32,
    abi_major: u16,
    abi_minor: u16,
    ctx: *mut c_void,
    log: Option<LogFn>,
    register_tick: Option<RegisterTickFn>,
    unregister_tick: Option<UnregisterTickFn>,
    query_capability: Option<QueryCapabilityFn>,
    register_ui: Option<OpaqueFn>,
    unregister_ui: Option<OpaqueFn>,
    invoke_native: Option<InvokeNativeFn>,
    invoke_interface: Option<OpaqueFn>,
    resolve_native_name: Option<OpaqueFn>,
    is_menu_open: Option<OpaqueFn>,
    target_image: Option<TargetImageFn>,
    subscribe_event: Option<OpaqueFn>,
    unsubscribe_event: Option<OpaqueFn>,
    emit_event: Option<OpaqueFn>,
    register_script: Option<OpaqueFn>,
    unregister_script: Option<OpaqueFn>,
    script_wait: Option<OpaqueFn>,
    register_hud: Option<OpaqueFn>,
    unregister_hud: Option<OpaqueFn>,
    register_key: Option<OpaqueFn>,
    unregister_key: Option<OpaqueFn>,
    register_pause_entry: Option<OpaqueFn>,
    unregister_pause_entry: Option<OpaqueFn>,
    set_pause_page_active: Option<OpaqueFn>,
    return_to_pause_entry: Option<OpaqueFn>,
    register_hook: Option<RegisterHookFn>,
    unregister_hook: Option<UnregisterHookFn>,
}

#[repr(C)]
pub struct PluginInfo {
    size: u32,
    abi_major: u16,
    abi_minor: u16,
    name: StrView,
    version: StrView,
    author: StrView,
}

const _: () = {
    assert!(std::mem::offset_of!(HostApi, target_image) == 96);
    assert!(std::mem::offset_of!(HostApi, register_hook) == 216);
    assert!(std::mem::size_of::<HostApi>() == 232);
};

struct HostState {
    ctx: usize,
    base: usize,
    image_size: usize,
    log: Option<LogFn>,
    invoke_native: InvokeNativeFn,
    register_hook: RegisterHookFn,
    unregister_tick: UnregisterTickFn,
    unregister_hook: UnregisterHookFn,
}

#[derive(Clone)]
enum MenuBinding {
    Switch(String),
    Choice(String),
}

struct MenuAttachment {
    api: usize,
    module: usize,
    submenu: MenuExtHandle,
    items: Vec<MenuExtHandle>,
}

static HOST: OnceLock<HostState> = OnceLock::new();
static MENU_BINDINGS: OnceLock<Mutex<Vec<MenuBinding>>> = OnceLock::new();
static PENDING_MENU_CHANGES: Mutex<Vec<(usize, i32)>> = Mutex::new(Vec::new());
static MENU_ATTACHMENT: Mutex<Option<MenuAttachment>> = Mutex::new(None);
static TICK_HANDLE: Mutex<Option<Handle>> = Mutex::new(None);
static VISE_HOOK_HANDLES: Mutex<Vec<Handle>> = Mutex::new(Vec::new());
static CHAINED_HOOKS: Mutex<Vec<ChainedHook>> = Mutex::new(Vec::new());
static MENU_RETRY_TICKS: AtomicUsize = AtomicUsize::new(0);
static SETTINGS_READY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn view(value: &[u8]) -> StrView {
    StrView {
        data: value.as_ptr(),
        len: value.len(),
    }
}

fn log_host(level: i32, message: &[u8]) {
    if let Some(host) = HOST.get() {
        if let Some(log) = host.log {
            unsafe {
                log(host.ctx as *mut c_void, level, view(message));
            }
        }
    }
}

fn unregister_vise_tick() -> Result<(), Status> {
    let Some(host) = HOST.get() else {
        return Ok(());
    };
    let handle = TICK_HANDLE
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .take();
    let Some(handle) = handle else {
        return Ok(());
    };
    let status = unsafe { (host.unregister_tick)(host.ctx as *mut c_void, handle) };
    if status == VISE_OK {
        Ok(())
    } else {
        *TICK_HANDLE
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = Some(handle);
        Err(status)
    }
}

/// Only ever stop the pause look if this plugin started it: VISE's own `UI.pause` plays the
/// exact same stack, and stopping someone else's effect would break their pause screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BlurAction {
    None,
    Play,
    Stop,
}

fn choice_blur_action(desired: bool, playing: bool, owned: bool) -> BlurAction {
    if desired {
        // If the title or another VISE plugin already has the look on, leave it alone.
        if playing { BlurAction::None } else { BlurAction::Play }
    } else if playing && owned {
        BlurAction::Stop
    } else {
        BlurAction::None
    }
}

fn native_call(host: &HostState, hash: u64, stack_hash: u64) -> Option<NativeCtx> {
    let mut call = NativeCtx {
        size: std::mem::size_of::<NativeCtx>() as u32,
        arg_count: 1,
        return_count: 0,
        flags: 0,
        args: [0; 32],
        returns: [0; 4],
    };
    call.args[0] = stack_hash;
    let status = unsafe { (host.invoke_native)(host.ctx as *mut c_void, hash, &mut call) };
    (status == VISE_OK).then_some(call)
}

/// Drives the game's native `HUD_PauseMenu` AnimPostFX (world blur + darken) from the VISE
/// script tick. `invoke_native` must run on the script thread; these three natives take a global
/// native mutex and need no script-thread lookups (see ui_kit_game.luau::G.blur).
fn sync_choice_blur(host: &HostState, tick: usize) {
    let desired = intimacy::choice_blur_desired();
    // React on the exact frame the exclusivity window changes; in the steady state only poll
    // every few frames so the world isn't hit with a native query on every frame.
    let encoded = if desired { 2u8 } else { 1u8 };
    let changed = BLUR_LAST_DESIRED.swap(encoded, Ordering::AcqRel) != encoded;
    if !changed && tick % 6 != 0 {
        return;
    }
    let playing = native_call(host, NATIVE_IS_ANIMPOSTFX_STACKHASH_PLAYING, PAUSE_LOOK_STACK_HASH)
        .is_some_and(|call| call.return_count > 0 && call.returns[0] != 0);
    let owned = BLUR_OWNED.load(Ordering::Acquire);
    let action = choice_blur_action(desired, playing, owned);
    match action {
        BlurAction::None => {}
        BlurAction::Play => {
            if native_call(host, NATIVE_PLAY_ANIMPOSTFX_STACKHASH, PAUSE_LOOK_STACK_HASH).is_some() {
                BLUR_OWNED.store(true, Ordering::Release);
            }
        }
        BlurAction::Stop => {
            if native_call(host, NATIVE_STOP_ANIMPOSTFX_STACKHASH, PAUSE_LOOK_STACK_HASH).is_some() {
                BLUR_OWNED.store(false, Ordering::Release);
            }
        }
    }
    let owned_now = BLUR_OWNED.load(Ordering::Acquire);
    let state = (desired as u8) | ((playing as u8) << 1) | ((owned_now as u8) << 2);
    if BLUR_LAST_STATE.swap(state, Ordering::AcqRel) != state {
        tracing::info!(
            "VISF: choice pause look desired={desired} playing={playing} owned={owned_now} action={action:?}"
        );
    }
}

fn stop_owned_choice_blur(host: &HostState) {
    if !BLUR_OWNED.swap(false, Ordering::AcqRel) {
        return;
    }
    let _ = native_call(host, NATIVE_STOP_ANIMPOSTFX_STACKHASH, PAUSE_LOOK_STACK_HASH);
}

fn unregister_vise_hooks() -> Result<(), Vec<Status>> {
    let Some(host) = HOST.get() else {
        return Ok(());
    };
    restore_chained_hooks();
    let handles = std::mem::take(
        &mut *VISE_HOOK_HANDLES
            .lock()
            .unwrap_or_else(|error| error.into_inner()),
    );
    let mut failures = Vec::new();
    for handle in handles.into_iter().rev() {
        let status = unsafe { (host.unregister_hook)(host.ctx as *mut c_void, handle) };
        if status != VISE_OK {
            failures.push((handle, status));
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        let mut handles = VISE_HOOK_HANDLES
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        handles.extend(failures.iter().map(|(handle, _)| *handle));
        Err(failures.into_iter().map(|(_, status)| status).collect())
    }
}

fn abort_plugin_init(message: &str) -> Status {
    SETTINGS_READY.store(false, Ordering::Release);
    if let Some(host) = HOST.get() {
        stop_owned_choice_blur(host);
    }
    if let Err(status) = unregister_vise_tick() {
        let detail = format!("VISF could not unregister its VISE tick (status {status})");
        tracing::error!("{detail}");
        log_host(VISE_LOG_WARN, detail.as_bytes());
    }
    if let Err(statuses) = unregister_vise_hooks() {
        let detail = format!(
            "VISF could not unregister {} VISE hook(s) (status {})",
            statuses.len(),
            statuses[0]
        );
        tracing::error!("{detail}");
        log_host(VISE_LOG_WARN, detail.as_bytes());
    }
    intimacy::shutdown();
    tracing::error!("{message}");
    log_host(VISE_LOG_WARN, message.as_bytes());
    VISE_ERR_INTERNAL
}

fn plugin_dir() -> Result<PathBuf, String> {
    use std::os::windows::ffi::OsStringExt;

    let mut module = std::ptr::null_mut();
    let flags = GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
    if unsafe { GetModuleHandleExW(flags, plugin_dir as *const () as *const u16, &mut module) } == 0 {
        return Err(format!("cannot locate VISF module: {}", std::io::Error::last_os_error()));
    }
    let mut buffer = vec![0u16; 32768];
    let len = unsafe { GetModuleFileNameW(module, buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    if len == 0 || len >= buffer.len() {
        return Err(format!("cannot locate VISF plugin path: {}", std::io::Error::last_os_error()));
    }
    let path = PathBuf::from(std::ffi::OsString::from_wide(&buffer[..len]));
    plugin_dir_for_path(&path)
}

fn plugin_dir_for_path(path: &std::path::Path) -> Result<PathBuf, String> {
    let dir = path.parent().ok_or("VISF plugin has no parent directory")?;
    let dir = if dir.file_name().is_some_and(|name| name.eq_ignore_ascii_case(".vise-hot")) {
        dir.parent().ok_or("VISE shadow directory has no parent")?
    } else {
        dir
    };
    Ok(dir.to_path_buf())
}

fn ensure_default_settings(path: &std::path::Path) -> Result<(), String> {
    let file = match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            let metadata = std::fs::metadata(path)
                .map_err(|error| format!("cannot inspect {}: {error}", path.display()))?;
            if metadata.is_file() {
                return Ok(());
            }
            return Err(format!("{} is not a file", path.display()));
        }
        Err(error) => return Err(format!("cannot create {}: {error}", path.display())),
    };
    file.sync_all()
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

fn init_logging() -> Result<(), String> {
    let log_dir = bbc_mods::data_dir().ok_or("VISF data directory is not configured")?;
    std::fs::create_dir_all(&log_dir)
        .map_err(|error| format!("cannot create {}: {error}", log_dir.display()))?;
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_dir.join("visf.log"))
        .map_err(|error| format!("cannot open VISF log: {error}"))?;
    tracing_subscriber::fmt()
        .with_ansi(false)
        .with_target(false)
        .with_writer(std::sync::Mutex::new(file))
        .try_init()
        .map_err(|error| format!("cannot initialize VISF tracing: {error}"))
}

fn init_language() -> Result<(), String> {
    use std::os::windows::ffi::OsStringExt;

    let menu_name: Vec<u16> = "vise-menu.asi\0".encode_utf16().collect();
    let mut module = unsafe { GetModuleHandleW(menu_name.as_ptr()) };
    if module.is_null() {
        let flags =
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
        if unsafe {
            GetModuleHandleExW(flags, init_language as *const () as *const u16, &mut module)
        } == 0
        {
            return Err(format!(
                "cannot locate VISF module: {}",
                std::io::Error::last_os_error()
            ));
        }
    }
    let mut buffer = vec![0u16; 32768];
    let len =
        unsafe { GetModuleFileNameW(module, buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    if len == 0 || len >= buffer.len() {
        return Err(format!(
            "cannot locate plugin directory: {}",
            std::io::Error::last_os_error()
        ));
    }
    let path = PathBuf::from(std::ffi::OsString::from_wide(&buffer[..len]));
    let path = path
        .parent()
        .ok_or("plugin has no parent directory")?
        .join("vise-menu-settings.json");
    let json = match std::fs::read_to_string(&path) {
        Ok(json) => json,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            tracing::info!("VISF: VISE menu settings not saved; using English");
            bbc_mods::i18n::set_language("en");
            return Ok(());
        }
        Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
    };
    let language = bbc_mods::i18n::language_from_settings(&json)?;
    bbc_mods::i18n::set_language(&language);
    if !language.eq_ignore_ascii_case("en") && !language.eq_ignore_ascii_case("zh-CN") {
        tracing::info!("VISF: language {language} is not translated; using English");
    } else {
        tracing::info!(
            "VISF: using VISE menu language {language} from {}",
            path.display()
        );
    }
    Ok(())
}

fn menu_text(text: &str, max_bytes: usize) -> Result<CString, String> {
    CString::new(bbc_mods::i18n::truncate_utf8(text, max_bytes)).map_err(|error| error.to_string())
}

fn vise_detour(
    target: usize,
    entry: &[u8],
    _rip_rel: &[usize],
    hook: usize,
    original: &AtomicUsize,
) -> Result<(), String> {
    let host = HOST
        .get()
        .ok_or_else(|| "VISE host API is not initialized".to_owned())?;
    if entry.is_empty() || entry.len() > VISE_HOOK_MAX_EXPECTED_BYTES {
        return Err(format!("unsupported expected-byte length {}", entry.len()));
    }
    let rva = target
        .checked_sub(host.base)
        .ok_or_else(|| format!("hook target {target:#x} is before the game image"))?;
    if rva >= host.image_size || entry.len() > host.image_size - rva {
        return Err(format!(
            "hook target RVA {rva:#x} is outside the game image"
        ));
    }

    let desc = HookDesc {
        size: std::mem::size_of::<HookDesc>() as u32,
        flags: 0,
        target_rva: rva as u64,
        detour: hook as *mut c_void,
        original: original as *const AtomicUsize as *mut *mut c_void,
        expected: entry.as_ptr(),
        expected_len: entry.len() as u32,
        reserved: 0,
    };
    let mut handle = Handle {
        id: 0,
        generation: 0,
    };
    let status = unsafe { (host.register_hook)(host.ctx as *mut c_void, &desc, &mut handle) };
    if status != VISE_OK {
        return Err(format!(
            "VISE register_hook rejected RVA {rva:#x} (status {status})"
        ));
    }
    VISE_HOOK_HANDLES
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .push(handle);
    Ok(())
}

/// State needed to restore a front-chained detour on shutdown.
#[derive(Clone, Copy)]
struct ChainedHook {
    target: usize,
    hook: usize,
    saved: [u8; 14],
    saved_len: usize,
    trampoline: usize,
}

/// Human-readable shape of a foreign trampoline, for coexistence diagnostics.
fn trampoline_shape(bytes: &[u8], saved_len: usize) -> &'static str {
    match saved_len {
        14 if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0x25 => "FF25 abs64",
        12 if bytes.len() >= 2 && bytes[0] == 0x48 && bytes[1] == 0xB8 => "movabs/jmp rax",
        5 if bytes.first() == Some(&0xE9) => "E9 rel32",
        _ => "unknown",
    }
}

/// Returns the target of a 5-byte `E9 rel32` jump at `target`, if present.
fn our_jump_target(target: usize, bytes: &[u8]) -> Option<usize> {
    if bytes.len() < 5 || bytes[0] != 0xE9 {
        return None;
    }
    let rel = i32::from_le_bytes(bytes[1..5].try_into().ok()?);
    Some(target.wrapping_add(5).wrapping_add_signed(rel as isize))
}

/// True only if `target` still holds our own front-chained `E9 rel32` jump.
fn owns_chained_entry(entry: &ChainedHook, current: &[u8]) -> bool {
    our_jump_target(entry.target, current) == Some(entry.hook)
}

fn hex_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" ")
}

/// Recognizes a pure jump trampoline written by another plugin at `target`.
/// Returns `(bytes_to_preserve, jump_destination)`. Multi-instruction prologues and hotpatch
/// pads are rejected — only an unconditional, side-effect-free jump can be safely chained.
fn parse_pure_trampoline(target: usize, bytes: &[u8]) -> Option<(usize, usize)> {
    if bytes.len() < 14 {
        return None;
    }
    // FF 25 00 00 00 00 <abs64> — Modmee / Villain Wear / Kerosene (14 bytes).
    if bytes[0] == 0xFF && bytes[1] == 0x25 && bytes[2..6] == [0, 0, 0, 0] {
        let dest = u64::from_le_bytes(bytes[6..14].try_into().ok()?) as usize;
        return Some((14, dest));
    }
    // E9 rel32 — VISE JumpHook (5 bytes, optionally followed by 0xCC hotpatch padding).
    if bytes[0] == 0xE9 {
        let rel = i32::from_le_bytes(bytes[1..5].try_into().ok()?);
        let dest = target.wrapping_add(5).wrapping_add_signed(rel as isize);
        return Some((5, dest));
    }
    // 48 B8 <abs64> FF E0 — movabs rax, imm64; jmp rax (12 bytes).
    if bytes[0] == 0x48 && bytes[1] == 0xB8 && bytes[10] == 0xFF && bytes[11] == 0xE0 {
        let dest = u64::from_le_bytes(bytes[2..10].try_into().ok()?) as usize;
        return Some((12, dest));
    }
    None
}

/// Writes an absolute `jmp [rip+0]; <u64 dest>` pair (28 bytes) into `trampoline`:
/// first the foreign plugin's relocated jump, then a jump back to `target + resume_at`.
unsafe fn write_chain_trampoline(trampoline: usize, dest: usize, resume_at: usize) {
    let code: [u8; 28] = [
        0xFF, 0x25, 0x00, 0x00, 0x00, 0x00, 0, 0, 0, 0, 0, 0, 0, 0,
        0xFF, 0x25, 0x00, 0x00, 0x00, 0x00, 0, 0, 0, 0, 0, 0, 0, 0,
    ];
    let mut code = code;
    code[6..14].copy_from_slice(&(dest as u64).to_le_bytes());
    code[20..28].copy_from_slice(&(resume_at as u64).to_le_bytes());
    unsafe { std::ptr::copy_nonoverlapping(code.as_ptr(), trampoline as *mut u8, code.len()) };
}

/// Verifies that `addr` points into a committed, executable region of this process.
///
/// Modmee (0.42.3+) and Villain Wear allocate their hook stubs with `VirtualAlloc` outside the
/// game image, then write an `FF25 abs64` trampoline at the hooked entry. Requiring the foreign
/// jump target to lie inside the game image therefore made chaining impossible in the default
/// load order (`modmee.asi` < `visf-vise.asi`). Checking the destination's actual page protection
/// keeps the relay safe while accepting external stub pages.
unsafe fn is_executable_code(addr: usize) -> bool {
    let mut info = std::mem::MaybeUninit::<MEMORY_BASIC_INFORMATION>::uninit();
    let written = unsafe {
        VirtualQuery(
            addr as *const c_void,
            info.as_mut_ptr(),
            std::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
        )
    };
    if written == 0 {
        return false;
    }
    let info = unsafe { info.assume_init() };
    let base = info.BaseAddress as usize;
    let end = base.saturating_add(info.RegionSize);
    const EXECUTE_MASK: u32 = PAGE_EXECUTE
        | PAGE_EXECUTE_READ
        | PAGE_EXECUTE_READWRITE
        | PAGE_EXECUTE_WRITECOPY;
    addr >= base
        && addr < end
        && info.State == MEM_COMMIT
        && (info.Protect & EXECUTE_MASK) != 0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProtectFailure {
    Unprotect,
    Restore,
}

/// Unprotect `addr` for `len` bytes, run `f`, then restore the original protection.
/// Never executes `f` when the write-protection change fails.
unsafe fn with_writable_code<T>(
    addr: usize,
    len: usize,
    f: impl FnOnce() -> T,
) -> Result<T, ProtectFailure> {
    let mut old: PAGE_PROTECTION_FLAGS = 0;
    if unsafe { VirtualProtect(addr as *const _, len, PAGE_READWRITE, &mut old) } == 0 {
        tracing::warn!(
            "VISF coexistence: VirtualProtect({addr:#x}, {len}) for write failed: {}",
            std::io::Error::last_os_error()
        );
        return Err(ProtectFailure::Unprotect);
    }
    let result = f();
    let mut ignored: PAGE_PROTECTION_FLAGS = 0;
    if unsafe { VirtualProtect(addr as *const _, len, old, &mut ignored) } == 0 {
        tracing::warn!(
            "VISF coexistence: VirtualProtect({addr:#x}, {len}) restore failed: {}",
            std::io::Error::last_os_error()
        );
        return Err(ProtectFailure::Restore);
    }
    Ok(result)
}

fn rva_of(target: usize) -> usize {
    HOST.get()
        .map(|host| target.saturating_sub(host.base))
        .unwrap_or(0)
}

fn report_coexist_degraded(target: usize, bytes: &[u8], reason: &str) {
    let message = format!(
        "VISF coexistence: coexist-degraded RVA {:08X} (entry={}): {reason}",
        rva_of(target),
        hex_bytes(bytes)
    );
    tracing::warn!("{message}");
    log_host(VISE_LOG_WARN, message.as_bytes());
}

/// Chains our detour in front of a foreign plugin's pure jump trampoline.
///
/// VISE `register_hook` refuses an entry whose bytes were already patched by another mod. When
/// the foreign patch is a pure, unconditional jump (Modmee `hook_chain`, Villain Wear, Kerosene,
/// VISE `JumpHook`), we overwrite only the jump with our own `E9 rel32` and hand `original` a
/// trampoline that reproduces the foreign jump — so both plugins run in series instead of
/// aborting initialization. Refuses any non-trampoline or potentially recursive chain.
fn chainable_inner(
    target: usize,
    hook: usize,
    original: &AtomicUsize,
    bytes: &[u8],
) -> Result<(usize, usize, usize), String> {
    let host = HOST
        .get()
        .ok_or_else(|| "VISE host API is not initialized".to_owned())?;
    let image_end = host
        .base
        .checked_add(host.image_size as usize)
        .ok_or_else(|| "game image bounds overflow".to_owned())?;
    let (saved_len, dest) =
        parse_pure_trampoline(target, bytes).ok_or_else(|| "entry is not a pure jump trampoline".to_owned())?;
    if target < host.base || target >= image_end {
        return Err(format!("hook target {target:#x} is outside the game image"));
    }
    if !unsafe { is_executable_code(dest) } {
        return Err(format!("foreign jump target {dest:#x} is not executable code"));
    }
    if dest == hook {
        return Err("foreign jump already targets our detour (chain cycle)".to_owned());
    }
    let chained = CHAINED_HOOKS
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    if chained.iter().any(|c| {
        dest == c.trampoline
            || (dest >= c.trampoline && dest < c.trampoline + 64)
            || dest == c.target
    }) {
        return Err("foreign jump already targets a chained hook (chain cycle)".to_owned());
    }
    let mut saved = [0u8; 14];
    saved[..saved_len].copy_from_slice(&bytes[..saved_len]);

    let trampoline = unsafe {
        VirtualAlloc(
            std::ptr::null_mut(),
            64,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_EXECUTE_READWRITE,
        )
    } as usize;
    if trampoline == 0 {
        return Err("VirtualAlloc failed for chain trampoline".to_owned());
    }
    unsafe { write_chain_trampoline(trampoline, dest, target + saved_len) };

    let rel = (hook as isize)
        .checked_sub((target + 5) as isize)
        .ok_or_else(|| {
            unsafe { VirtualFree(trampoline as *mut _, 0, MEM_RELEASE) };
            "detour displacement overflow".to_owned()
        })?;
    if !(-0x8000_0000isize..=0x7FFF_FFFFisize).contains(&rel) {
        unsafe { VirtualFree(trampoline as *mut _, 0, MEM_RELEASE) };
        return Err("detour displacement exceeds rel32 range".to_owned());
    }
    let mut patch = [0xE9u8, 0, 0, 0, 0];
    patch[1..5].copy_from_slice(&(rel as i32).to_le_bytes());
    match unsafe {
        with_writable_code(target, saved_len, || {
            std::ptr::copy_nonoverlapping(patch.as_ptr(), target as *mut u8, patch.len());
            FlushInstructionCache(GetCurrentProcess(), target as *const _, saved_len);
        })
    } {
        Ok(()) => {}
        Err(ProtectFailure::Unprotect) => {
            unsafe { VirtualFree(trampoline as *mut _, 0, MEM_RELEASE) };
            return Err("could not make chained hook entry writable".to_owned());
        }
        Err(ProtectFailure::Restore) => {
            // The patch was already written; roll it back before reporting failure.
            let _ = unsafe {
                with_writable_code(target, saved_len, || {
                    std::ptr::copy_nonoverlapping(saved.as_ptr(), target as *mut u8, saved_len);
                    FlushInstructionCache(GetCurrentProcess(), target as *const _, saved_len);
                })
            };
            unsafe { VirtualFree(trampoline as *mut _, 0, MEM_RELEASE) };
            return Err("could not restore protection of chained hook entry".to_owned());
        }
    }
    original.store(trampoline, Ordering::Release);
    drop(chained);
    CHAINED_HOOKS
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .push(ChainedHook {
            target,
            hook,
            saved,
            saved_len,
            trampoline,
        });
    Ok((saved_len, dest, trampoline))
}

fn vise_detour_chainable(
    target: usize,
    hook: usize,
    original: &AtomicUsize,
) -> Result<(), String> {
    // Snapshot the entry before patching: the log must describe the foreign trampoline,
    // and avoiding a live slice across the write prevents aliasing UB.
    let mut entry_bytes = [0u8; 14];
    unsafe { std::ptr::copy_nonoverlapping(target as *const u8, entry_bytes.as_mut_ptr(), 14) };
    let bytes = &entry_bytes;
    match chainable_inner(target, hook, original, bytes) {
        Ok((saved_len, dest, trampoline)) => {
            let message = format!(
                "VISF coexistence: front-chained RVA {:08X} load_order=foreign-first shape={} bytes={} foreign_dest={dest:#x} trampoline={trampoline:#x}",
                rva_of(target),
                trampoline_shape(bytes, saved_len),
                hex_bytes(&bytes[..saved_len])
            );
            tracing::info!("{message}");
            log_host(VISE_LOG_INFO, message.as_bytes());
            Ok(())
        }
        Err(reason) => {
            report_coexist_degraded(target, bytes, &reason);
            Err(reason)
        }
    }
}

/// Restores front-chained detours only when the entry still holds our jump.
/// Call before unloading. A trampoline is freed only after its entry is restored, so another
/// plugin that took over the entry cannot be left pointing at freed code.
fn restore_chained_hooks() {
    let entries = std::mem::take(
        &mut *CHAINED_HOOKS
            .lock()
            .unwrap_or_else(|error| error.into_inner()),
    );
    for entry in entries.into_iter().rev() {
        let mut current = [0u8; 5];
        unsafe { std::ptr::copy_nonoverlapping(entry.target as *const u8, current.as_mut_ptr(), 5) };
        if !owns_chained_entry(&entry, &current) {
            let message = format!(
                "VISF coexistence: skipped restoring RVA {:08X}; entry no longer points to our detour (owned by another plugin), keeping trampoline {:#x} alive",
                rva_of(entry.target),
                entry.trampoline
            );
            tracing::warn!("{message}");
            log_host(VISE_LOG_WARN, message.as_bytes());
            continue;
        }
        match unsafe {
            with_writable_code(entry.target, entry.saved_len, || {
                std::ptr::copy_nonoverlapping(
                    entry.saved.as_ptr(),
                    entry.target as *mut u8,
                    entry.saved_len,
                );
                FlushInstructionCache(GetCurrentProcess(), entry.target as *const _, entry.saved_len);
            })
        } {
            Ok(()) => {
                unsafe { VirtualFree(entry.trampoline as *mut _, 0, MEM_RELEASE) };
            }
            Err(_) => {
                tracing::warn!(
                    "VISF coexistence: could not restore chained hook RVA {:08X}; keeping trampoline {:#x} alive",
                    rva_of(entry.target),
                    entry.trampoline
                );
            }
        }
    }
}

fn menu_binding(binding: MenuBinding) -> *mut c_void {
    let bindings = MENU_BINDINGS.get_or_init(|| Mutex::new(Vec::new()));
    let mut bindings = bindings.lock().unwrap_or_else(|error| error.into_inner());
    let index = bindings.len();
    bindings.push(binding);
    (index + 1) as *mut c_void
}

fn queue_menu_change(user: *mut c_void, value: i32) {
    let encoded = user as usize;
    if encoded == 0 {
        return;
    }
    PENDING_MENU_CHANGES
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .push((encoded - 1, value));
}

unsafe extern "C" fn on_menu_toggle(user: *mut c_void, enabled: i32) {
    queue_menu_change(user, i32::from(enabled != 0));
}

unsafe extern "C" fn on_menu_list(user: *mut c_void, index: i32) {
    if index >= 0 {
        queue_menu_change(user, index);
    }
}

fn process_menu_changes() {
    let changes = std::mem::take(
        &mut *PENDING_MENU_CHANGES
            .lock()
            .unwrap_or_else(|error| error.into_inner()),
    );
    if changes.is_empty() {
        return;
    }
    let bindings = MENU_BINDINGS.get_or_init(|| Mutex::new(Vec::new()));
    let bindings = bindings
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .clone();
    for (index, value) in changes {
        let Some(binding) = bindings.get(index) else {
            continue;
        };
        match binding {
            MenuBinding::Switch(key) => {
                bbc_mods::switches::set(key, value != 0);
            }
            MenuBinding::Choice(key) => {
                bbc_mods::switches::set_choice(key, value as usize);
            }
        }
    }
}

fn rollback_menu(api: &MenuExtApi, submenu: MenuExtHandle, items: &[MenuExtHandle]) {
    if let Some(unregister_item) = api.unregister_item {
        for &item in items.iter().rev() {
            let status = unsafe { unregister_item(item) };
            if status != VISE_OK {
                tracing::warn!(
                    "VISF: could not unregister VISE menu item {item} (status {status})"
                );
            }
        }
    }
    if let Some(unregister_submenu) = api.unregister_submenu {
        let status = unsafe { unregister_submenu(submenu) };
        if status != VISE_OK {
            tracing::warn!(
                "VISF: could not unregister VISE menu submenu {submenu} (status {status})"
            );
        }
    }
}

fn register_menu_rows(api: &MenuExtApi, module: usize) -> Result<MenuAttachment, String> {
    let (Some(register_submenu), Some(register_toggle)) =
        (api.register_submenu, api.register_toggle)
    else {
        return Err("vise-menu extension is missing registration functions".to_owned());
    };
    if api.unregister_submenu.is_none() || api.unregister_item.is_none() {
        return Err("vise-menu extension is missing required ABI functions".to_owned());
    }
    let page = CString::new("visf_intimacy").expect("static page id");
    let title = CString::new("VISF").expect("static title");
    let description = CString::new(bbc_mods::i18n::translate("VI Sex Framework settings"))
        .expect("static description");
    let mut submenu = 0;
    let status = unsafe {
        register_submenu(
            page.as_ptr(),
            title.as_ptr(),
            description.as_ptr(),
            &mut submenu,
        )
    };
    if status != VISE_OK {
        return Err(format!("register_submenu failed (status {status})"));
    }

    let mut items = Vec::new();
    let result = (|| {
        for (group, switches, choices, _sliders) in bbc_mods::switches::tabs() {
            for entry in switches {
                let label = menu_text(
                    &format!(
                        "{}: {}",
                        bbc_mods::i18n::translate(&group),
                        bbc_mods::i18n::translate(entry.label)
                    ),
                    80,
                )?;
                let help = menu_text(bbc_mods::i18n::translate(entry.help), 240)?;
                let binding = menu_binding(MenuBinding::Switch(entry.key.to_owned()));
                let mut handle = 0;
                let status = unsafe {
                    register_toggle(
                        page.as_ptr(),
                        label.as_ptr(),
                        help.as_ptr(),
                        i32::from(entry.get()),
                        Some(on_menu_toggle),
                        binding,
                        &mut handle,
                    )
                };
                if status != VISE_OK {
                    return Err(format!(
                        "register_toggle '{}' failed (status {status})",
                        entry.key
                    ));
                }
                items.push(handle);
            }
            for entry in choices {
                let Some(register_list) = api.register_list else {
                    return Err("vise-menu extension does not support list settings".to_owned());
                };
                let options = entry.values();
                if options.is_empty() || options.len() > 64 {
                    return Err(format!(
                        "choice '{}' has {} options; VISE menu supports 1..64",
                        entry.key,
                        options.len()
                    ));
                }
                let initial_index = entry.get();
                if initial_index >= options.len() {
                    return Err(format!(
                        "choice '{}' has invalid selected index {initial_index}",
                        entry.key
                    ));
                }
                let label = menu_text(
                    &format!(
                        "{}: {}",
                        bbc_mods::i18n::translate(&group),
                        bbc_mods::i18n::translate(entry.label)
                    ),
                    80,
                )?;
                let help = menu_text(bbc_mods::i18n::translate(entry.help), 240)?;
                let options: Vec<CString> = options
                    .iter()
                    .map(|option| menu_text(&bbc_mods::i18n::translate_owned(option), 80))
                    .collect::<Result<_, _>>()?;
                let option_ptrs: Vec<*const i8> =
                    options.iter().map(|option| option.as_ptr()).collect();
                let binding = menu_binding(MenuBinding::Choice(entry.key.to_owned()));
                let mut handle = 0;
                let status = unsafe {
                    register_list(
                        page.as_ptr(),
                        label.as_ptr(),
                        help.as_ptr(),
                        option_ptrs.as_ptr(),
                        option_ptrs.len() as u32,
                        initial_index as i32,
                        Some(on_menu_list),
                        binding,
                        &mut handle,
                    )
                };
                if status != VISE_OK {
                    return Err(format!(
                        "register_list '{}' failed (status {status})",
                        entry.key
                    ));
                }
                items.push(handle);
            }
        }
        Ok(())
    })();

    if let Err(error) = result {
        rollback_menu(api, submenu, &items);
        return Err(error);
    }
    Ok(MenuAttachment {
        api: api as *const MenuExtApi as usize,
        module: module as usize,
        submenu,
        items,
    })
}

fn try_attach_menu() {
    if MENU_ATTACHMENT
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .is_some()
    {
        return;
    }
    let menu_name: Vec<u16> = "vise-menu.asi\0".encode_utf16().collect();
    let module = unsafe { GetModuleHandleW(menu_name.as_ptr()) };
    if module.is_null() {
        return;
    }
    let symbol = unsafe { GetProcAddress(module, b"vise_menu_get_ext_v1\0".as_ptr()) };
    let Some(symbol) = symbol else {
        log_host(
            VISE_LOG_WARN,
            b"VISF: vise-menu.asi has no menu extension export",
        );
        return;
    };
    let get_ext: GetMenuExtFn = unsafe { std::mem::transmute(symbol) };
    let api = unsafe { get_ext() };
    if api.is_null() {
        return;
    }
    let api = unsafe { &*api };
    let min_size = std::mem::offset_of!(MenuExtApi, register_list)
        + std::mem::size_of::<Option<RegisterListFn>>();
    if api.abi_major != 1 || api.size < min_size as u32 {
        log_host(
            VISE_LOG_WARN,
            b"VISF: vise-menu extension ABI is incompatible; settings were not registered",
        );
        return;
    }
    match register_menu_rows(api, module as usize) {
        Ok(attachment) => {
            let count = attachment.items.len();
            *MENU_ATTACHMENT
                .lock()
                .unwrap_or_else(|error| error.into_inner()) = Some(attachment);
            tracing::info!("VISF: registered {count} settings in VISE Menu");
            log_host(VISE_LOG_INFO, b"VISF settings are available in VISE Menu");
        }
        Err(error) => {
            tracing::warn!("VISF: VISE Menu settings registration failed: {error}");
            log_host(
                VISE_LOG_WARN,
                b"VISF could not register its settings in VISE Menu; see visf.log",
            );
        }
    }
}

unsafe extern "C" fn on_vise_tick(_user: *mut c_void, _dt_seconds: f64) {
    if !SETTINGS_READY.load(Ordering::Acquire) {
        return;
    }
    // VISE dispatches tick callbacks from the `scrThread_interp` inline hook, where
    // `TLS + 0x1478` holds a live `CGameScriptHandler*`. That is the safe replacement for our
    // former `RVA_UNLOCK` detour for REQUEST_ANIM_DICT / PTFX streaming (all dance clips).
    intimacy::pump_script_handler_locked();
    if let Some(host) = HOST.get() {
        intimacy::pump_model_outfits(|hash, args| {
            let mut call = NativeCtx {
                size: std::mem::size_of::<NativeCtx>() as u32,
                arg_count: args.len() as u32,
                return_count: 0,
                flags: 0,
                args: [0; 32],
                returns: [0; 4],
            };
            call.args[..args.len()].copy_from_slice(args);
            let status = unsafe { (host.invoke_native)(host.ctx as *mut c_void, hash, &mut call) };
            if status != VISE_OK {
                Err(status)
            } else if (hash == 0x5649_5345_4D4F_5231 && call.return_count < 2)
                || (hash == 0xFCB8_DFE9_6657_55DB && call.return_count < 1)
            {
                Err(VISE_ERR_INTERNAL)
            } else {
                Ok(call.returns)
            }
        });
    }
    intimacy::pump_vise_game_ui();
    let tick = MENU_RETRY_TICKS.fetch_add(1, Ordering::Relaxed);
    if let Some(host) = HOST.get() {
        sync_choice_blur(host, tick);
    }
    process_menu_changes();
    if tick % 120 == 0 {
        try_attach_menu();
    }
}

fn host_init(host: &HostApi, info: &mut PluginInfo) -> Status {
    if host.abi_major != VISE_ABI_MAJOR || host.abi_minor < VISE_ABI_MINOR {
        return VISE_ERR_ABI_MISMATCH;
    }
    if host.size < std::mem::size_of::<HostApi>() as u32 {
        return VISE_ERR_ABI_MISMATCH;
    }
    let (
        Some(query_capability),
        Some(target_image),
        Some(register_hook),
        Some(register_tick),
        Some(unregister_tick),
        Some(unregister_hook),
        Some(invoke_native),
    ) = (
        host.query_capability,
        host.target_image,
        host.register_hook,
        host.register_tick,
        host.unregister_tick,
        host.unregister_hook,
        host.invoke_native,
    )
    else {
        return VISE_ERR_ABI_MISMATCH;
    };

    let mut has_hooks = 0;
    let status = unsafe { query_capability(host.ctx, view(b"hooks"), &mut has_hooks) };
    if status != VISE_OK || has_hooks == 0 {
        return VISE_ERR_NOT_SUPPORTED;
    }
    let mut has_script_tick = 0;
    let status = unsafe { query_capability(host.ctx, view(b"script_tick"), &mut has_script_tick) };
    if status != VISE_OK || has_script_tick == 0 {
        return VISE_ERR_NOT_SUPPORTED;
    }

    let mut image = TargetImageInfo {
        size: std::mem::size_of::<TargetImageInfo>() as u32,
        coff_timestamp: 0,
        base_address: 0,
        image_size: 0,
        build: StrView {
            data: std::ptr::null(),
            len: 0,
        },
    };
    let status = unsafe { target_image(host.ctx, &mut image) };
    if status != VISE_OK || image.base_address == 0 || image.image_size == 0 {
        return VISE_ERR_NOT_SUPPORTED;
    }
    if image.build.data.is_null() && image.build.len != 0 {
        return VISE_ERR_INTERNAL;
    }
    let build = if image.build.len == 0 {
        ""
    } else {
        let bytes = unsafe { std::slice::from_raw_parts(image.build.data, image.build.len) };
        match std::str::from_utf8(bytes) {
            Ok(build) => build,
            Err(_) => return VISE_ERR_INTERNAL,
        }
    };
    if build != "1.0.2.1" {
        return VISE_ERR_NOT_SUPPORTED;
    }

    info.size = std::mem::size_of::<PluginInfo>() as u32;
    info.abi_major = VISE_ABI_MAJOR;
    info.abi_minor = VISE_ABI_MINOR;
    info.name = view(b"VISF");
    info.version = view(env!("CARGO_PKG_VERSION").as_bytes());
    info.author = view(b"VISF");

    let state = HostState {
        ctx: host.ctx as usize,
        base: image.base_address as usize,
        image_size: image.image_size as usize,
        log: host.log,
        invoke_native,
        register_hook,
        unregister_tick,
        unregister_hook,
    };
    if HOST.set(state).is_err() {
        return VISE_ERR_INTERNAL;
    }
    let portable_dir = match plugin_dir() {
        Ok(dir) => dir.join("visf"),
        Err(error) => {
            log_host(VISE_LOG_WARN, format!("VISF cannot locate its data directory: {error}").as_bytes());
            return VISE_ERR_INTERNAL;
        }
    };
    match std::fs::metadata(&portable_dir) {
        Ok(metadata) if metadata.is_dir() => {
            if std::env::var_os("BBC_MODS_INI").is_none_or(|value| value.is_empty())
                && let Err(error) = ensure_default_settings(&portable_dir.join("mods.ini"))
            {
                log_host(VISE_LOG_WARN, format!("VISF: {error}").as_bytes());
                return VISE_ERR_INTERNAL;
            }
            if bbc_mods::set_data_dir(portable_dir).is_err() {
                log_host(VISE_LOG_WARN, b"VISF data directory has already been configured");
                return VISE_ERR_INTERNAL;
            }
        }
        result => {
            let detail = match result {
                Ok(_) => "not a directory".to_owned(),
                Err(error) => error.to_string(),
            };
            log_host(VISE_LOG_WARN, format!("VISF cannot use {}: {detail}", portable_dir.display()).as_bytes());
            return VISE_ERR_INTERNAL;
        }
    }
    bbc_mods::host::set_detour(vise_detour);
    bbc_mods::host::set_chainable_detour(vise_detour_chainable);
    bbc_mods::host::set_vise_managed_hooks(true);

    if let Err(error) = init_logging() {
        let message = format!("VISF could not initialize visf.log: {error}");
        log_host(VISE_LOG_WARN, message.as_bytes());
    }

    if let Err(error) = init_language() {
        let message = format!("VISF could not load VISE language settings; using English: {error}");
        tracing::warn!("{message}");
        log_host(VISE_LOG_WARN, message.as_bytes());
    }

    tracing::info!(
        "VISF {} initializing through VISE (base={:#x}, build={build})",
        env!("CARGO_PKG_VERSION"),
        image.base_address
    );
    log_host(
        VISE_LOG_INFO,
        b"VISF: installing gameplay hooks through VISE",
    );
    let mut tick = Handle {
        id: 0,
        generation: 0,
    };
    let status = unsafe {
        register_tick(
            host.ctx,
            Some(on_vise_tick),
            std::ptr::null_mut(),
            &mut tick,
        )
    };
    if status != VISE_OK {
        return status;
    }
    *TICK_HANDLE
        .lock()
        .unwrap_or_else(|error| error.into_inner()) = Some(tick);
    let report = intimacy::install(image.base_address as usize);
    if !report.chained.is_empty() {
        let message = format!(
            "VISF coexistence: front-chained {} hook(s) ahead of foreign trampolines: {}",
            report.chained.len(),
            report.chained.join("; ")
        );
        tracing::info!("{message}");
        log_host(VISE_LOG_INFO, message.as_bytes());
    }
    if !report.degraded.is_empty() {
        let message = format!(
            "VISF coexistence: {} optional appearance hook(s) degraded, gameplay continues: {}",
            report.degraded.len(),
            report.degraded.join("; ")
        );
        tracing::warn!("{message}");
        log_host(VISE_LOG_WARN, message.as_bytes());
    }
    if !report.failures.is_empty() {
        let message = if report.total == 0 {
            format!("VISF hook preflight failed: {}", report.failures.join("; "))
        } else {
            format!(
                "VISF required hook installation incomplete ({}/{} hooks placed; {} required failure(s)); refusing partial initialization: {}",
                report.placed,
                report.total,
                report.failures.len(),
                report.failures.join("; ")
            )
        };
        return abort_plugin_init(&message);
    }
    if let Err(error) =
        bbc_mods::pause_entries::install_vise_text_lookup(image.base_address as usize)
    {
        let message = format!(
            "VISF could not install its optional VISE text lookup hook; gameplay remains enabled: {error}"
        );
        tracing::warn!("{message}");
        log_host(VISE_LOG_WARN, message.as_bytes());
    }
    SETTINGS_READY.store(true, Ordering::Release);
    tracing::info!("VISF gameplay hooks and VISE settings integration initialized");
    VISE_OK
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vise_plugin_init(host: *const HostApi, info: *mut PluginInfo) -> Status {
    if host.is_null() || info.is_null() {
        return VISE_ERR_INVALID_ARG;
    }

    let header = unsafe { std::ptr::read_unaligned(host.cast::<AbiHeader>()) };
    if header.size < std::mem::size_of::<HostApi>() as u32 {
        return VISE_ERR_ABI_MISMATCH;
    }

    unsafe { host_init(&*host, &mut *info) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vise_plugin_shutdown(_host: *const HostApi) {
    SETTINGS_READY.store(false, Ordering::Release);
    intimacy::shutdown();
    if let Some(host) = HOST.get() {
        stop_owned_choice_blur(host);
    }
    if let Err(status) = unregister_vise_tick() {
        let message = format!("VISF could not unregister its VISE tick (status {status})");
        tracing::error!("{message}");
        log_host(VISE_LOG_WARN, message.as_bytes());
    }
    if let Err(statuses) = unregister_vise_hooks() {
        let message = format!(
            "VISF could not unregister {} VISE hook(s) (status {})",
            statuses.len(),
            statuses[0]
        );
        tracing::error!("{message}");
        log_host(VISE_LOG_WARN, message.as_bytes());
    }
    if let Some(attachment) = MENU_ATTACHMENT
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .take()
    {
        let menu_name: Vec<u16> = "vise-menu.asi\0".encode_utf16().collect();
        if unsafe { GetModuleHandleW(menu_name.as_ptr()) } as usize == attachment.module {
            let api = unsafe { &*(attachment.api as *const MenuExtApi) };
            rollback_menu(api, attachment.submenu, &attachment.items);
        }
    }
    log_host(VISE_LOG_INFO, b"VISF VISE plugin session stopped");
}

#[cfg(test)]
mod tests {
    use super::{
        BlurAction, ChainedHook, ProtectFailure, choice_blur_action, ensure_default_settings,
        owns_chained_entry, plugin_dir_for_path, trampoline_shape, with_writable_code,
    };
    use std::path::{Path, PathBuf};

    #[test]
    fn resolves_plugin_and_shadow_copy_to_same_directory() {
        assert_eq!(
            plugin_dir_for_path(Path::new("runner/plugins/visf-vise.asi")).unwrap(),
            PathBuf::from("runner/plugins")
        );
        assert_eq!(
            plugin_dir_for_path(Path::new("runner/plugins/.vise-hot/visf-vise.123.asi")).unwrap(),
            PathBuf::from("runner/plugins")
        );
    }

    #[test]
    fn portable_defaults_do_not_overwrite_existing_settings() {
        let dir = std::env::temp_dir().join(format!("visf-portable-settings-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("mods.ini");
        ensure_default_settings(&path).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "");
        std::fs::write(&path, "intimacy.flirt=0\n").unwrap();
        ensure_default_settings(&path).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "intimacy.flirt=0\n");
        std::fs::remove_file(path).unwrap();
        assert!(ensure_default_settings(&dir).is_err());
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn choice_blur_only_owns_its_own_pause_look() {
        assert_eq!(choice_blur_action(false, false, false), BlurAction::None);
        // Dialog opens: start the world blur.
        assert_eq!(choice_blur_action(true, false, false), BlurAction::Play);
        assert_eq!(choice_blur_action(true, true, true), BlurAction::None);
        // VISE's own pause menu (or the title) already has the look: never take or stop it.
        assert_eq!(choice_blur_action(true, true, false), BlurAction::None);
        assert_eq!(choice_blur_action(false, true, false), BlurAction::None);
        // Only release a look this plugin started.
        assert_eq!(choice_blur_action(false, true, true), BlurAction::Stop);
        assert_eq!(choice_blur_action(false, false, true), BlurAction::None);
    }

    #[test]
    fn parse_pure_trampoline_accepts_known_chainable_shapes() {
        let target = 0x1400_0000usize;
        // VISE JumpHook: E9 rel32 -> target + 5 + 0x1234
        let mut vise = [0x90u8; 14];
        vise[0] = 0xE9;
        vise[1..5].copy_from_slice(&0x1234i32.to_le_bytes());
        assert_eq!(
            super::parse_pure_trampoline(target, &vise),
            Some((5, target + 5 + 0x1234))
        );

        // Modmee / Villain Wear / Kerosene: FF 25 00 00 00 00 <abs64>
        let mut ff25 = [0x90u8; 14];
        ff25[0..6].copy_from_slice(&[0xFF, 0x25, 0, 0, 0, 0]);
        ff25[6..14].copy_from_slice(&0x142A_BBCCu64.to_le_bytes());
        assert_eq!(
            super::parse_pure_trampoline(target, &ff25),
            Some((14, 0x142A_BBCC))
        );

        // movabs rax, imm64; jmp rax
        let mut movabs = [0x90u8; 14];
        movabs[0..2].copy_from_slice(&[0x48, 0xB8]);
        movabs[2..10].copy_from_slice(&0x1433_DDAAu64.to_le_bytes());
        movabs[10..12].copy_from_slice(&[0xFF, 0xE0]);
        assert_eq!(
            super::parse_pure_trampoline(target, &movabs),
            Some((12, 0x1433_DDAA))
        );
    }

    #[test]
    fn parse_pure_trampoline_rejects_ordinary_prologues() {
        let target = 0x1400_0000usize;
        // push r15; push r14; push r13; sub rsp, ... — ordinary game function
        let ordinary = [
            0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81,
        ];
        assert_eq!(super::parse_pure_trampoline(target, &ordinary), None);
        // E9 followed by a 0xCC hotpatch pad is still a valid 5-byte VISE jump.
        let mut padded = [0xCCu8; 14];
        padded[0] = 0xE9;
        padded[1..5].copy_from_slice(&(-5i32).to_le_bytes());
        assert_eq!(
            super::parse_pure_trampoline(target, &padded),
            Some((5, target))
        );
    }

    #[test]
    fn external_stub_page_is_executable_code() {
        let page = unsafe {
            super::VirtualAlloc(
                std::ptr::null_mut(),
                0x1000,
                super::MEM_COMMIT | super::MEM_RESERVE,
                super::PAGE_EXECUTE_READWRITE,
            )
        } as usize;
        assert_ne!(page, 0);
        assert!(unsafe { super::is_executable_code(page) });
        assert!(unsafe { super::is_executable_code(page + 0x20) });
        assert!(!unsafe { super::is_executable_code(&0u8 as *const u8 as usize) });
        unsafe { super::VirtualFree(page as *mut _, 0, super::MEM_RELEASE) };
    }

    #[test]
    fn with_writable_code_never_writes_when_protect_fails() {
        let mut ran = false;
        let result = unsafe { with_writable_code(0, 4, || ran = true) };
        assert_eq!(result, Err(ProtectFailure::Unprotect));
        assert!(!ran);
    }

    #[test]
    fn owns_chained_entry_only_accepts_our_jump() {
        let target = 0x1400_1000usize;
        let hook = 0x1425_0000usize;
        let entry = ChainedHook {
            target,
            hook,
            saved: [0x90; 14],
            saved_len: 5,
            trampoline: 0x1430_0000,
        };
        let mut ours = [0x90u8; 5];
        let rel = (hook as isize - (target + 5) as isize) as i32;
        ours[0] = 0xE9;
        ours[1..5].copy_from_slice(&rel.to_le_bytes());
        assert!(owns_chained_entry(&entry, &ours));

        // A foreign plugin overwrote the entry with its own jump: never restore over it.
        let mut foreign_ff25 = [0x90u8; 5];
        foreign_ff25[0..2].copy_from_slice(&[0xFF, 0x25]);
        assert!(!owns_chained_entry(&entry, &foreign_ff25));

        let mut foreign_e9 = ours;
        let foreign_rel = (0x1444_0000usize as isize - (target + 5) as isize) as i32;
        foreign_e9[1..5].copy_from_slice(&foreign_rel.to_le_bytes());
        assert!(!owns_chained_entry(&entry, &foreign_e9));
        assert!(!owns_chained_entry(&entry, &[0x90u8; 5]));
    }

    #[test]
    fn trampoline_shape_reports_the_foreign_jump_format() {
        let mut ff25 = [0x90u8; 14];
        ff25[0..2].copy_from_slice(&[0xFF, 0x25]);
        assert_eq!(trampoline_shape(&ff25, 14), "FF25 abs64");

        let mut movabs = [0x90u8; 14];
        movabs[0..2].copy_from_slice(&[0x48, 0xB8]);
        assert_eq!(trampoline_shape(&movabs, 12), "movabs/jmp rax");

        let mut e9 = [0x90u8; 14];
        e9[0] = 0xE9;
        assert_eq!(trampoline_shape(&e9, 5), "E9 rel32");
        assert_eq!(trampoline_shape(&[0x90; 14], 14), "unknown");
    }

    #[test]
    fn pause_look_native_hashes_match_the_title_build() {
        assert_eq!(super::PAUSE_LOOK_STACK_HASH, 0xF408_9660);
        assert_eq!(super::NATIVE_PLAY_ANIMPOSTFX_STACKHASH, 0x4750_A74C_6472_A2B3);
        assert_eq!(super::NATIVE_STOP_ANIMPOSTFX_STACKHASH, 0x0A91_EC79_125A_3413);
        assert_eq!(super::NATIVE_IS_ANIMPOSTFX_STACKHASH_PLAYING, 0x651F_95D8_1107_C58A);
    }
}