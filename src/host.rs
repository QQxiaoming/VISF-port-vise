//! What the host launcher hands to the mods: its inline-detour helper (as in bbc-wardrobe) and
//! a writer for pointer slots in the mapped executable (vtable slots), done here with
//! `VirtualProtect`.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

/// The host's inline detour: patch `target` (whose first bytes must equal `entry`, with
/// `rip_rel` listing RIP-relative instruction offsets inside them) to jump to `hook`, and store a
/// trampoline to the original in `original`.
pub type DetourFn = fn(target: usize, entry: &[u8], rip_rel: &[usize], hook: usize, original: &AtomicUsize) -> Result<(), String>;

/// Optional chainable detour: like `DetourFn`, but only accepted when `target` already holds a
/// pure jump trampoline installed by another plugin. The host must chain *in front* of that
/// trampoline and point `original` at a trampoline reproducing the foreign jump, so both plugins
/// observe the call. Used for coexistence with Modmee / Villain Wear / AnimPoseBridge, whose
/// hook sites overlap ours and whose VISE `register_hook` API does not support chaining.
pub type ChainableDetourFn =
    fn(target: usize, hook: usize, original: &AtomicUsize) -> Result<(), String>;

static DETOUR: OnceLock<DetourFn> = OnceLock::new();
static CHAINABLE_DETOUR: OnceLock<ChainableDetourFn> = OnceLock::new();
static TITLE_TLS_INDEX: AtomicU32 = AtomicU32::new(u32::MAX);
static VISE_MANAGED_HOOKS: AtomicBool = AtomicBool::new(false);

/// Stores the host's detour helper (once; later calls keep the first).
pub fn set_detour(detour: DetourFn) {
    let _ = DETOUR.set(detour);
}

/// Marks hooks as owned by VISE, whose hook API deliberately does not support chaining.
/// Stores the host's chainable detour helper, if it supports coexistence front-chaining.
pub fn set_chainable_detour(detour: ChainableDetourFn) {
    let _ = CHAINABLE_DETOUR.set(detour);
}

/// Returns whether the host can chain in front of a foreign jump trampoline.
pub fn chainable_detour_available() -> bool {
    CHAINABLE_DETOUR.get().is_some()
}

pub fn set_vise_managed_hooks(enabled: bool) {
    VISE_MANAGED_HOOKS.store(enabled, Ordering::Release);
}

/// Returns whether hooks are being installed through VISE's managed hook API.
pub fn vise_managed_hooks() -> bool {
    VISE_MANAGED_HOOKS.load(Ordering::Acquire)
}

/// Stores the mapped title's TLS slot index (provided by `xinput1_4.dll` or `larp-loader`).
pub fn set_title_tls_index(index: u32) {
    TITLE_TLS_INDEX.store(index, Ordering::Release);
}

/// Returns the mapped title's TLS slot index, if provided by the host.
pub fn title_tls_index() -> Option<u32> {
    let idx = TITLE_TLS_INDEX.load(Ordering::Acquire);
    (idx != u32::MAX).then_some(idx)
}

/// Places an inline detour through the host's helper (see `set_detour`).
pub fn detour(target: usize, entry: &[u8], hook: usize, original: &AtomicUsize) -> Result<(), String> {
    detour_rip(target, entry, &[], hook, original)
}

/// Places an inline detour with optional RIP-relative displacement offsets inside `entry`.
pub fn detour_rip(
    target: usize,
    entry: &[u8],
    rip_rel: &[usize],
    hook: usize,
    original: &AtomicUsize,
) -> Result<(), String> {
    match DETOUR.get() {
        Some(d) => d(target, entry, rip_rel, hook, original),
        None => Err("no detour helper was given (bbc_mods::host::set_detour)".to_owned()),
    }
}

/// Installs a chainable detour in front of a foreign plugin's pure jump trampoline.
/// Fails cleanly when the host does not provide chainable support or the entry is not a trampoline.
pub fn detour_chainable(target: usize, hook: usize, original: &AtomicUsize) -> Result<(), String> {
    match CHAINABLE_DETOUR.get() {
        Some(d) => d(target, hook, original),
        None => Err("host has no chainable detour helper".to_owned()),
    }
}


/// Writes a pointer-sized slot at `addr` (read-only pages are unprotected for the write).
///
/// # Safety
/// `addr` must be a pointer slot inside the mapped executable, written before other threads use it.
pub unsafe fn write_slot(addr: usize, value: usize) -> Result<(), String> {
    use windows_sys::Win32::System::Memory::{PAGE_PROTECTION_FLAGS, PAGE_READWRITE, VirtualProtect};
    let mut old: PAGE_PROTECTION_FLAGS = 0;
    let size = std::mem::size_of::<usize>();
    if unsafe { VirtualProtect(addr as *const _, size, PAGE_READWRITE, &mut old) } == 0 {
        return Err(format!("VirtualProtect failed at {addr:#x}"));
    }
    unsafe { std::ptr::write_volatile(addr as *mut usize, value) };
    let mut ignored: PAGE_PROTECTION_FLAGS = 0;
    unsafe { VirtualProtect(addr as *const _, size, old, &mut ignored) };
    Ok(())
}
