//! What the VISE host hands to the plugin: its inline-detour helper.

use std::sync::OnceLock;
use std::sync::atomic::AtomicUsize;

/// The host's inline detour: patch `target` (whose first bytes must equal `entry`, with
/// `rip_rel` listing RIP-relative instruction offsets inside them) to jump to `hook`, and store a
/// trampoline to the original in `original`.
pub type DetourFn = fn(
    target: usize,
    entry: &[u8],
    rip_rel: &[usize],
    hook: usize,
    original: &AtomicUsize,
) -> Result<(), String>;

/// Optional chainable detour: like `DetourFn`, but only accepted when `target` already holds a
/// pure jump trampoline installed by another plugin. The host must chain *in front* of that
/// trampoline and point `original` at a trampoline reproducing the foreign jump, so both plugins
/// observe the call. Fallback for older VISE hosts whose `register_hook` cannot chain; VISE 1.2.2+
/// chains foreign detours natively in `register_hook`, which is always tried first.
pub type ChainableDetourFn =
    fn(target: usize, hook: usize, original: &AtomicUsize) -> Result<(), String>;

static DETOUR: OnceLock<DetourFn> = OnceLock::new();
static CHAINABLE_DETOUR: OnceLock<ChainableDetourFn> = OnceLock::new();

/// Stores the host's detour helper (once; later calls keep the first).
pub fn set_detour(detour: DetourFn) {
    let _ = DETOUR.set(detour);
}

/// Stores the host's chainable detour helper, if it supports coexistence front-chaining.
pub fn set_chainable_detour(detour: ChainableDetourFn) {
    let _ = CHAINABLE_DETOUR.set(detour);
}

/// Returns whether the host can chain in front of a foreign jump trampoline.
pub fn chainable_detour_available() -> bool {
    CHAINABLE_DETOUR.get().is_some()
}

/// Places an inline detour through the host's helper (see `set_detour`).
pub fn detour(
    target: usize,
    entry: &[u8],
    hook: usize,
    original: &AtomicUsize,
) -> Result<(), String> {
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
        None => Err("no detour helper was given (crate::vise::host::set_detour)".to_owned()),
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
