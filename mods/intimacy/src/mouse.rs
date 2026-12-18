//! Standalone Win32 Raw Input mouse & scroll-wheel listener on a hidden `HWND_MESSAGE` thread.
//!
//! Receives raw relative hardware mouse deltas (`lLastX`, `lLastY`) and scroll-wheel detents
//! (`RI_MOUSE_WHEEL`) without touching `apps/larp`'s window procedure, so orbit camera mouse look
//! and wheel zoom work smoothly whether the game locks/re-centers the cursor or leaves it free.

use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, HWND_MESSAGE,
    MSG, PeekMessageW, PostThreadMessageW, RegisterClassW, TranslateMessage, UnregisterClassW,
    WNDCLASSW,
};

const WM_INPUT: u32 = 0x00FF;
const RID_INPUT: u32 = 0x1000_0003;
const RIDEV_INPUTSINK: u32 = 0x0000_0100;
const RIDEV_REMOVE: u32 = 0x0000_0001;
const WM_QUIT: u32 = 0x0012;
const PM_NOREMOVE: u32 = 0x0000;
const RIM_TYPEMOUSE: u32 = 0;
const MOUSE_MOVE_ABSOLUTE: u16 = 0x0001;
const RI_MOUSE_WHEEL: u16 = 0x0400;
const PAGE_READWRITE: u32 = 0x04;

#[repr(C)]
#[derive(Clone, Copy)]
struct RawInputDevice {
    us_usage_page: u16,
    us_usage: u16,
    dw_flags: u32,
    hwnd_target: HWND,
}

#[derive(Clone, Copy)]
struct RawInputRegistration {
    flags: u32,
    hwnd_target: usize,
}

#[repr(C)]
struct RawInputHeader {
    dw_type: u32,
    dw_size: u32,
    h_device: isize,
    w_param: usize,
}

/// Verified against Windows 10 SDK `WinUser.h` (`tagRAWMOUSE`, x64 ABI).
#[repr(C)]
struct RawMouse {
    us_flags: u16,
    _pad: u16,
    us_button_flags: u16,
    us_button_data: i16,
    ul_raw_buttons: u32,
    l_last_x: i32,
    l_last_y: i32,
    ul_extra_information: u32,
}

#[repr(C)]
struct RawInputMousePacket {
    header: RawInputHeader,
    mouse: RawMouse,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterRawInputDevices(
        devices: *const RawInputDevice,
        num_devices: u32,
        cb_size: u32,
    ) -> i32;
    fn GetRegisteredRawInputDevices(
        devices: *mut RawInputDevice,
        num_devices: *mut u32,
        cb_size: u32,
    ) -> u32;
    fn GetRawInputData(
        h_raw_input: isize,
        ui_command: u32,
        p_data: *mut c_void,
        pcb_size: *mut u32,
        cb_size_header: u32,
    ) -> u32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(module_name: *const u16) -> *mut c_void;
    fn VirtualProtect(
        addr: *const c_void,
        size: usize,
        new_protect: u32,
        old_protect: *mut u32,
    ) -> i32;
    fn GetCurrentThreadId() -> u32;
}

static STARTED: AtomicBool = AtomicBool::new(false);
static THREAD_ID: AtomicU32 = AtomicU32::new(0);
static LISTENER_HWND: AtomicUsize = AtomicUsize::new(0);
static LISTENER_THREAD: Mutex<Option<std::thread::JoinHandle<()>>> = Mutex::new(None);
static HOST_IAT_SLOTS: Mutex<Vec<usize>> = Mutex::new(Vec::new());
static HOST_TAKEOVER_ENABLED: AtomicBool = AtomicBool::new(false);
static HOST_TAKEOVER_ACTIVE: AtomicBool = AtomicBool::new(false);
static HOST_REGISTRATION: Mutex<Option<RawInputRegistration>> = Mutex::new(None);
static HOST_TAKEOVER_WARNED: AtomicBool = AtomicBool::new(false);
static CAPTURE_ACTIVE: AtomicBool = AtomicBool::new(false);
static SETUP: AtomicU8 = AtomicU8::new(0);
static RAW_MOUSE_PACKETS: AtomicU64 = AtomicU64::new(0);
static RAW_MOUSE_ORBIT_PACKETS: AtomicU64 = AtomicU64::new(0);
static RAW_MOUSE_RELATIVE_PACKETS: AtomicU64 = AtomicU64::new(0);
static RAW_MOUSE_ABSOLUTE_PACKETS: AtomicU64 = AtomicU64::new(0);
static RAW_MOUSE_BUTTON_PACKETS: AtomicU64 = AtomicU64::new(0);
static RAW_MOUSE_WHEEL_PACKETS: AtomicU64 = AtomicU64::new(0);
static ACCUM_DX: AtomicI32 = AtomicI32::new(0);
static ACCUM_DY: AtomicI32 = AtomicI32::new(0);
static ACCUM_WHEEL: AtomicI32 = AtomicI32::new(0);
/// Always-on scroll wheel accumulator for KB+M `WheelUp` / `WheelDown` keybinds (even outside scenes).
static ACCUM_BIND_WHEEL: AtomicI32 = AtomicI32::new(0);
/// Always-on mouse movement/button activity latch for live KB+M vs Controller prompt icon switching.
static MOUSE_ACTIVE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RawInputSetup {
    ShareHost,
    OwnListener,
    TakeoverHostDuringCapture,
}

fn raw_input_setup(
    host_owns_raw_mouse: bool,
    vise_managed: bool,
    host_iat_tapped: bool,
) -> RawInputSetup {
    if !host_owns_raw_mouse {
        RawInputSetup::OwnListener
    } else if host_iat_tapped {
        RawInputSetup::ShareHost
    } else if vise_managed {
        RawInputSetup::TakeoverHostDuringCapture
    } else {
        RawInputSetup::OwnListener
    }
}
static ORIG_GET_RAW_INPUT_DATA: AtomicUsize = AtomicUsize::new(0);

#[inline]
fn record_mouse_packet(pkt: &RawInputMousePacket, orbit_capture: bool) {
    if pkt.header.dw_type != RIM_TYPEMOUSE {
        return;
    }
    RAW_MOUSE_PACKETS.fetch_add(1, Ordering::Relaxed);
    let m = &pkt.mouse;
    let wheel = if (m.us_button_flags & RI_MOUSE_WHEEL) != 0 && m.us_button_data != 0 {
        i32::from(m.us_button_data)
    } else {
        0
    };
    if (m.us_flags & MOUSE_MOVE_ABSOLUTE) != 0 {
        RAW_MOUSE_ABSOLUTE_PACKETS.fetch_add(1, Ordering::Relaxed);
    } else if m.l_last_x != 0 || m.l_last_y != 0 {
        RAW_MOUSE_RELATIVE_PACKETS.fetch_add(1, Ordering::Relaxed);
    }
    if m.us_button_flags != 0 {
        RAW_MOUSE_BUTTON_PACKETS.fetch_add(1, Ordering::Relaxed);
    }
    if wheel != 0 {
        RAW_MOUSE_WHEEL_PACKETS.fetch_add(1, Ordering::Relaxed);
    }
    if m.l_last_x != 0 || m.l_last_y != 0 || m.us_button_flags != 0 || wheel != 0 {
        MOUSE_ACTIVE.store(true, Ordering::Relaxed);
    }
    if wheel != 0 {
        ACCUM_BIND_WHEEL.fetch_add(wheel, Ordering::Relaxed);
    }
    if !orbit_capture {
        return;
    }
    if m.l_last_x != 0 || m.l_last_y != 0 || wheel != 0 {
        RAW_MOUSE_ORBIT_PACKETS.fetch_add(1, Ordering::Relaxed);
    }
    if (m.us_flags & MOUSE_MOVE_ABSOLUTE) == 0 {
        if m.l_last_x != 0 {
            ACCUM_DX.fetch_add(m.l_last_x, Ordering::Relaxed);
        }
        if m.l_last_y != 0 {
            ACCUM_DY.fetch_add(m.l_last_y, Ordering::Relaxed);
        }
    }
    if wheel != 0 {
        ACCUM_WHEEL.fetch_add(wheel, Ordering::Relaxed);
    }
}

/// Returns the host's raw-input mouse registration, if one exists. Redirecting it would take
/// ownership away from the host's aiming thread, so VISE does that only while scene capture is on.
fn registered_raw_mouse() -> Option<RawInputRegistration> {
    let mut count: u32 = 0;
    let sz = std::mem::size_of::<RawInputDevice>() as u32;
    if unsafe { GetRegisteredRawInputDevices(std::ptr::null_mut(), &mut count, sz) } == u32::MAX {
        return None;
    }
    if count == 0 || count > 64 {
        return None;
    }
    let mut devs = vec![
        RawInputDevice {
            us_usage_page: 0,
            us_usage: 0,
            dw_flags: 0,
            hwnd_target: std::ptr::null_mut(),
        };
        count as usize
    ];
    let got = unsafe { GetRegisteredRawInputDevices(devs.as_mut_ptr(), &mut count, sz) };
    if got == u32::MAX {
        return None;
    }
    devs[..(got as usize).min(devs.len())]
        .iter()
        .find(|d| d.us_usage_page == 0x01 && d.us_usage == 0x02)
        .map(|device| RawInputRegistration {
            flags: device.dw_flags,
            hwnd_target: device.hwnd_target as usize,
        })
}

fn host_owns_raw_mouse() -> bool {
    registered_raw_mouse().is_some()
}

fn register_raw_mouse_target(hwnd_target: HWND, flags: u32) -> bool {
    let device = RawInputDevice {
        us_usage_page: 0x01,
        us_usage: 0x02,
        dw_flags: flags,
        hwnd_target,
    };
    unsafe {
        RegisterRawInputDevices(&device, 1, std::mem::size_of::<RawInputDevice>() as u32) != 0
    }
}

fn remove_raw_mouse_registration() -> bool {
    let device = RawInputDevice {
        us_usage_page: 0x01,
        us_usage: 0x02,
        dw_flags: RIDEV_REMOVE,
        hwnd_target: std::ptr::null_mut(),
    };
    unsafe {
        RegisterRawInputDevices(&device, 1, std::mem::size_of::<RawInputDevice>() as u32) != 0
    }
}

fn remove_host_takeover_registration() -> bool {
    let listener = LISTENER_HWND.load(Ordering::Acquire);
    if listener == 0
        || !registered_raw_mouse().is_some_and(|registration| registration.hwnd_target == listener)
    {
        return false;
    }
    remove_raw_mouse_registration()
}

fn take_over_host_raw_mouse() -> bool {
    if HOST_TAKEOVER_ACTIVE.load(Ordering::Acquire) {
        return true;
    }
    let listener = LISTENER_HWND.load(Ordering::Acquire);
    if listener == 0 {
        return false;
    }
    let mut original = HOST_REGISTRATION
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    if HOST_TAKEOVER_ACTIVE.load(Ordering::Acquire) {
        return true;
    }
    let Some(registration) = registered_raw_mouse() else {
        return false;
    };
    if !register_raw_mouse_target(listener as HWND, registration.flags | RIDEV_INPUTSINK) {
        return false;
    }
    *original = Some(registration);
    HOST_TAKEOVER_ACTIVE.store(true, Ordering::Release);
    HOST_TAKEOVER_WARNED.store(false, Ordering::Release);
    tracing::info!("intimacy: temporarily routing host raw mouse input to the scene camera");
    true
}

fn restore_host_raw_mouse() -> bool {
    let mut original = HOST_REGISTRATION
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let Some(registration) = *original else {
        HOST_TAKEOVER_ACTIVE.store(false, Ordering::Release);
        return true;
    };
    if !register_raw_mouse_target(registration.hwnd_target as HWND, registration.flags) {
        tracing::error!("intimacy: could not restore the host raw mouse registration");
        return false;
    }
    *original = None;
    HOST_TAKEOVER_ACTIVE.store(false, Ordering::Release);
    tracing::info!("intimacy: restored host raw mouse registration");
    true
}

unsafe fn cstr_eq(mut ptr: *const u8, expected: &[u8]) -> bool {
    for &b in expected {
        if unsafe { *ptr } != b {
            return false;
        }
        ptr = unsafe { ptr.add(1) };
    }
    unsafe { *ptr == 0 }
}

/// Reversible IAT tap on the host runner's `user32!GetRawInputData` slot.
/// It forwards the original call and lets VISF read raw mouse deltas when `CAPTURE_ACTIVE` is true
/// without calling `RegisterRawInputDevices` or disturbing the host's raw-input aiming thread.
unsafe fn patch_host_iat_get_raw_input_data() -> bool {
    let base = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
    if base == 0 || unsafe { (base as *const u16).read_unaligned() } != 0x5A4D {
        return false;
    }
    let pe_off = unsafe { ((base + 0x3C) as *const u32).read_unaligned() } as usize;
    if unsafe { ((base + pe_off) as *const u32).read_unaligned() } != 0x0000_4550 {
        return false;
    }
    if unsafe { ((base + pe_off + 24) as *const u16).read_unaligned() } != 0x020B {
        return false;
    }
    let imp_rva = unsafe { ((base + pe_off + 24 + 120) as *const u32).read_unaligned() } as usize;
    if imp_rva == 0 {
        return false;
    }

    let mut desc = base + imp_rva;
    let mut patched = false;
    loop {
        let orig_ft = unsafe { (desc as *const u32).read_unaligned() } as usize;
        let name_rva = unsafe { ((desc + 12) as *const u32).read_unaligned() } as usize;
        let ft = unsafe { ((desc + 16) as *const u32).read_unaligned() } as usize;
        if name_rva == 0 && ft == 0 {
            break;
        }
        if ft != 0 && orig_ft != 0 {
            let mut oft_p = base + orig_ft;
            let mut iat_p = base + ft;
            loop {
                let thunk = unsafe { (oft_p as *const u64).read_unaligned() };
                if thunk == 0 {
                    break;
                }
                if (thunk & (1u64 << 63)) == 0 {
                    let name_ptr = (base + thunk as usize + 2) as *const u8;
                    if unsafe { cstr_eq(name_ptr, b"GetRawInputData") } {
                        let slot = iat_p as *mut usize;
                        let orig = unsafe { slot.read() };
                        if orig != 0 && orig != (hook_get_raw_input_data as *const () as usize) {
                            let mut old = 0u32;
                            if unsafe { VirtualProtect(slot.cast(), 8, PAGE_READWRITE, &mut old) }
                                != 0
                            {
                                ORIG_GET_RAW_INPUT_DATA.store(orig, Ordering::Release);
                                unsafe {
                                    slot.write(hook_get_raw_input_data as *const () as usize)
                                };
                                HOST_IAT_SLOTS
                                    .lock()
                                    .unwrap_or_else(|error| error.into_inner())
                                    .push(slot as usize);
                                let mut ign = 0u32;
                                unsafe { VirtualProtect(slot.cast(), 8, old, &mut ign) };
                                patched = true;
                            }
                        }
                    }
                }
                oft_p += 8;
                iat_p += 8;
            }
        }
        desc += 20;
    }
    patched
}

unsafe extern "system" fn hook_get_raw_input_data(
    h_raw_input: isize,
    ui_command: u32,
    p_data: *mut c_void,
    pcb_size: *mut u32,
    cb_size_header: u32,
) -> u32 {
    type Orig = unsafe extern "system" fn(isize, u32, *mut c_void, *mut u32, u32) -> u32;
    let orig_ptr = ORIG_GET_RAW_INPUT_DATA.load(Ordering::Acquire);
    let orig: Orig = unsafe { std::mem::transmute(orig_ptr) };
    let ret = unsafe { orig(h_raw_input, ui_command, p_data, pcb_size, cb_size_header) };
    if ret != u32::MAX
        && ui_command == RID_INPUT
        && !p_data.is_null()
        && (ret as usize) >= std::mem::size_of::<RawInputMousePacket>()
    {
        let pkt = unsafe { (p_data as *const RawInputMousePacket).read_unaligned() };
        record_mouse_packet(&pkt, CAPTURE_ACTIVE.load(Ordering::Relaxed));
    }
    ret
}

/// Enables or disables accumulating raw mouse deltas (clears any queued deltas when turned off).
pub fn set_capture(on: bool) {
    let prev = CAPTURE_ACTIVE.swap(on, Ordering::Relaxed);
    if prev != on {
        tracing::info!(
            "intimacy[camera-diag]: raw capture {} (setup={}, started={}, listener_hwnd={:#x}, takeover_enabled={}, takeover_active={}, host_iat_slots={})",
            if on { "enabled" } else { "disabled" },
            raw_input_setup_name(SETUP.load(Ordering::Relaxed)),
            STARTED.load(Ordering::Acquire),
            LISTENER_HWND.load(Ordering::Acquire),
            HOST_TAKEOVER_ENABLED.load(Ordering::Acquire),
            HOST_TAKEOVER_ACTIVE.load(Ordering::Acquire),
            HOST_IAT_SLOTS
                .lock()
                .map(|slots| slots.len())
                .unwrap_or(0),
        );
    }
    if on && HOST_TAKEOVER_ENABLED.load(Ordering::Acquire) {
        if !HOST_TAKEOVER_ACTIVE.load(Ordering::Acquire) && !take_over_host_raw_mouse() {
            if LISTENER_HWND.load(Ordering::Acquire) != 0
                && !HOST_TAKEOVER_WARNED.swap(true, Ordering::AcqRel)
            {
                tracing::warn!(
                    "intimacy: could not route host raw mouse input to the scene camera"
                );
            }
        }
    } else if !on && HOST_TAKEOVER_ACTIVE.load(Ordering::Acquire) {
        let _ = restore_host_raw_mouse();
    }
    if !on || !prev {
        ACCUM_DX.store(0, Ordering::Relaxed);
        ACCUM_DY.store(0, Ordering::Relaxed);
        ACCUM_WHEEL.store(0, Ordering::Relaxed);
    }
}

/// Drains accumulated `(dx, dy, wheel_notches_120)` since the previous frame.
pub fn take_deltas() -> (i32, i32, i32) {
    let dx = ACCUM_DX.swap(0, Ordering::Relaxed);
    let dy = ACCUM_DY.swap(0, Ordering::Relaxed);
    let wh = ACCUM_WHEEL.swap(0, Ordering::Relaxed);
    (dx, dy, wh)
}

fn raw_input_setup_name(id: u8) -> &'static str {
    match id {
        1 => "share-host-IAT",
        2 => "own-listener",
        3 => "takeover-host-during-capture",
        _ => "not-started",
    }
}

pub fn diagnostic_snapshot() -> (&'static str, bool, bool, [u64; 6], bool) {
    (
        raw_input_setup_name(SETUP.load(Ordering::Relaxed)),
        CAPTURE_ACTIVE.load(Ordering::Acquire),
        HOST_TAKEOVER_ACTIVE.load(Ordering::Acquire),
        [
            RAW_MOUSE_PACKETS.load(Ordering::Relaxed),
            RAW_MOUSE_ORBIT_PACKETS.load(Ordering::Relaxed),
            RAW_MOUSE_RELATIVE_PACKETS.load(Ordering::Relaxed),
            RAW_MOUSE_ABSOLUTE_PACKETS.load(Ordering::Relaxed),
            RAW_MOUSE_BUTTON_PACKETS.load(Ordering::Relaxed),
            RAW_MOUSE_WHEEL_PACKETS.load(Ordering::Relaxed),
        ],
        STARTED.load(Ordering::Acquire),
    )
}

/// Drains raw scroll-wheel detents for `WheelUp` / `WheelDown` keybinds (call once per frame).
pub fn take_bind_wheel() -> i32 {
    ACCUM_BIND_WHEEL.swap(0, Ordering::Relaxed)
}

/// Returns true once if any raw mouse movement, click, or scroll occurred since last poll.
pub fn take_mouse_activity() -> bool {
    MOUSE_ACTIVE.swap(false, Ordering::Relaxed)
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_INPUT {
        let mut pkt: RawInputMousePacket = unsafe { std::mem::zeroed() };
        let mut sz = std::mem::size_of::<RawInputMousePacket>() as u32;
        let hdr_sz = std::mem::size_of::<RawInputHeader>() as u32;
        let ret = unsafe {
            GetRawInputData(
                lparam,
                RID_INPUT,
                (&mut pkt as *mut RawInputMousePacket).cast::<c_void>(),
                &mut sz,
                hdr_sz,
            )
        };
        if ret != u32::MAX {
            record_mouse_packet(&pkt, CAPTURE_ACTIVE.load(Ordering::Relaxed));
        }
        return 0;
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// Starts raw mouse delta capture for scene orbit camera:
/// - If the host launcher (e.g. VODKA) already owns Windows raw mouse input, taps its
///   `GetRawInputData` IAT slot reversibly, forwarding the original call without stealing raw mouse
///   ownership from host aiming.
/// - Under VISE, temporarily redirects the host's raw-input target during orbit capture if no
///   usable IAT slot is available, then restores the host registration when capture ends.
/// - Otherwise spawns the standalone `HWND_MESSAGE` raw-input listener thread.
pub fn start() {
    let mut listener = LISTENER_THREAD
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    if STARTED.swap(true, Ordering::AcqRel) {
        return;
    }
    let host_owns_mouse = host_owns_raw_mouse();
    let host_iat_tapped = host_owns_mouse && unsafe { patch_host_iat_get_raw_input_data() };
    let setup = raw_input_setup(
        host_owns_mouse,
        bbc_mods::host::vise_managed_hooks(),
        host_iat_tapped,
    );
    SETUP.store(
        match setup {
            RawInputSetup::ShareHost => 1,
            RawInputSetup::OwnListener => 2,
            RawInputSetup::TakeoverHostDuringCapture => 3,
        },
        Ordering::Release,
    );
    let register_on_start = match setup {
        RawInputSetup::ShareHost => {
            tracing::info!("intimacy: sharing host raw mouse input via GetRawInputData IAT tap");
            return;
        }
        RawInputSetup::OwnListener => true,
        RawInputSetup::TakeoverHostDuringCapture => {
            tracing::info!(
                "intimacy: VISE owns raw mouse input; will temporarily route it to VISF during orbit capture"
            );
            HOST_TAKEOVER_ENABLED.store(true, Ordering::Release);
            false
        }
    };
    HOST_TAKEOVER_ACTIVE.store(false, Ordering::Release);
    HOST_TAKEOVER_WARNED.store(false, Ordering::Release);
    match std::thread::Builder::new()
        .name("intimacy-mouse".into())
        .spawn(move || unsafe {
            let class_name: Vec<u16> = "IntimacyRawMouseSink\0".encode_utf16().collect();
            let mut queue_msg: MSG = std::mem::zeroed();
            PeekMessageW(&mut queue_msg, std::ptr::null_mut(), 0, 0, PM_NOREMOVE);
            THREAD_ID.store(GetCurrentThreadId(), Ordering::Release);

            let mut wc: WNDCLASSW = std::mem::zeroed();
            wc.lpfnWndProc = Some(wnd_proc);
            wc.lpszClassName = class_name.as_ptr();
            if RegisterClassW(&wc) == 0 {
                tracing::warn!("intimacy: RegisterClassW failed for raw mouse input");
                THREAD_ID.store(0, Ordering::Release);
                return;
            }

            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                std::ptr::null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            );
            if hwnd.is_null() {
                tracing::warn!(
                    "intimacy: CreateWindowExW(HWND_MESSAGE) failed for raw mouse input"
                );
                UnregisterClassW(class_name.as_ptr(), std::ptr::null_mut());
                THREAD_ID.store(0, Ordering::Release);
                return;
            }
            LISTENER_HWND.store(hwnd as usize, Ordering::Release);
            if register_on_start && !register_raw_mouse_target(hwnd, RIDEV_INPUTSINK) {
                tracing::warn!("intimacy: RegisterRawInputDevices(mouse) failed");
                LISTENER_HWND.store(0, Ordering::Release);
                DestroyWindow(hwnd);
                UnregisterClassW(class_name.as_ptr(), std::ptr::null_mut());
                THREAD_ID.store(0, Ordering::Release);
                return;
            }
            if register_on_start {
                tracing::info!("intimacy: raw mouse orbit & scroll-wheel listener active");
            } else {
                tracing::info!("intimacy: raw mouse listener ready for temporary VISE capture");
            }

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            if register_on_start {
                if !remove_raw_mouse_registration() {
                    tracing::warn!("intimacy: could not remove raw mouse listener registration");
                }
            }
            LISTENER_HWND.store(0, Ordering::Release);
            DestroyWindow(hwnd);
            UnregisterClassW(class_name.as_ptr(), std::ptr::null_mut());
            THREAD_ID.store(0, Ordering::Release);
        }) {
        Ok(handle) => *listener = Some(handle),
        Err(error) => {
            STARTED.store(false, Ordering::Release);
            HOST_TAKEOVER_ENABLED.store(false, Ordering::Release);
            tracing::warn!("intimacy: could not start raw mouse listener: {error}");
        }
    }
}

/// Stops the listener and removes any legacy host IAT tap before a VISE plugin unloads.
pub fn shutdown() {
    set_capture(false);
    if HOST_TAKEOVER_ACTIVE.load(Ordering::Acquire) {
        if remove_host_takeover_registration() {
            *HOST_REGISTRATION
                .lock()
                .unwrap_or_else(|error| error.into_inner()) = None;
            HOST_TAKEOVER_ACTIVE.store(false, Ordering::Release);
            tracing::error!(
                "intimacy: removed temporary raw mouse registration because the host registration could not be restored"
            );
        } else {
            tracing::error!(
                "intimacy: temporary raw mouse registration may still target the unloading listener"
            );
        }
    }
    HOST_TAKEOVER_ENABLED.store(false, Ordering::Release);
    let mut listener = LISTENER_THREAD
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let thread_id = THREAD_ID.load(Ordering::Acquire);
    if thread_id != 0 {
        unsafe {
            PostThreadMessageW(thread_id, WM_QUIT, 0, 0);
        }
    }
    if let Some(handle) = listener.take()
        && handle.join().is_err()
    {
        tracing::warn!("intimacy: raw mouse listener thread panicked during shutdown");
    }
    let slots = std::mem::take(
        &mut *HOST_IAT_SLOTS
            .lock()
            .unwrap_or_else(|error| error.into_inner()),
    );
    for slot in slots {
        let slot = slot as *mut usize;
        if unsafe { slot.read() } != hook_get_raw_input_data as *const () as usize {
            continue;
        }
        let mut old = 0u32;
        if unsafe { VirtualProtect(slot.cast(), 8, PAGE_READWRITE, &mut old) } != 0 {
            unsafe { slot.write(ORIG_GET_RAW_INPUT_DATA.load(Ordering::Acquire)) };
            let mut ignored = 0u32;
            unsafe { VirtualProtect(slot.cast(), 8, old, &mut ignored) };
        } else {
            tracing::warn!("intimacy: could not restore host GetRawInputData import");
        }
    }
    ORIG_GET_RAW_INPUT_DATA.store(0, Ordering::Release);
    CAPTURE_ACTIVE.store(false, Ordering::Release);
    STARTED.store(false, Ordering::Release);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_input_setup_selects_a_host_safe_capture_strategy() {
        assert_eq!(raw_input_setup(true, true, true), RawInputSetup::ShareHost);
        assert_eq!(
            raw_input_setup(true, true, false),
            RawInputSetup::TakeoverHostDuringCapture
        );
        assert_eq!(
            raw_input_setup(true, false, false),
            RawInputSetup::OwnListener
        );
        assert_eq!(
            raw_input_setup(false, true, false),
            RawInputSetup::OwnListener
        );
    }

    #[test]
    fn raw_input_abi_sizes_match_win64() {
        assert_eq!(std::mem::size_of::<RawInputHeader>(), 24);
        assert_eq!(std::mem::size_of::<RawMouse>(), 24);
        assert_eq!(std::mem::size_of::<RawInputMousePacket>(), 48);
    }
}
