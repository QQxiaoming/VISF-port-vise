//! Text-label service for the VISE-managed text-lookup hook.
//!
//! VISF's in-game UI (WhatUp! / Contacts / Strangers / Fappages / Pester) serves its texts through
//! [`set_label`] and [`set_dynamic_label`]. The legacy pause-menu entry injection and native
//! Settings screen hooks were removed with the standalone payload.

use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

// `the text lookup` (labels of our entries). First 12 bytes, 0 RIP-relative.
const RVA_TEXT_LOOKUP: usize = 0x0375_D280;
const PROLOGUE_TEXT_LOOKUP: &[u8] = &[
    0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40, 0x45, 0x31, 0xC9, 0x31, 0xF6,
];

const HASH_MODS: u32 = 0xBEBE_0007;
static ORIG_TEXT_LOOKUP: AtomicUsize = AtomicUsize::new(0);

/// Texts mods serve through the game's own text lookup: their own label hashes, or a stock key a mod overrides for
/// a while (e.g. a prompt). Set with [`set_label`]; read without waiting by the lookup hook.
static LABELS: Mutex<Vec<(u32, &'static std::ffi::CStr)>> = Mutex::new(Vec::new());

/// Dynamic UTF-8 texts (e.g. live radio station / song / artist names), stored in a fixed static ring buffer so
/// pointers handed to the game's UI stay valid across many updates with zero heap leaks or use-after-free.
const DYN_RING_SLOTS: usize = 64;
const DYN_BUF_LEN: usize = 256;

struct DynRing {
    ring: Box<[[u8; DYN_BUF_LEN]; DYN_RING_SLOTS]>,
    next: usize,
    entries: Vec<(u32, *const c_char)>,
}

// SAFETY: pointers in `entries` always point into the leaked/heap-pinned `ring` buffer which lives for `'static`.
unsafe impl Send for DynRing {}

static DYN_LABELS: OnceLock<Mutex<DynRing>> = OnceLock::new();

fn dyn_labels() -> &'static Mutex<DynRing> {
    DYN_LABELS.get_or_init(|| {
        Mutex::new(DynRing {
            ring: Box::new([[0u8; DYN_BUF_LEN]; DYN_RING_SLOTS]),
            next: 0,
            entries: Vec::new(),
        })
    })
}

/// Serves a dynamic runtime UTF-8 string for `hash` (`None` removes the override). Truncates safely at UTF-8 char
/// boundaries to fit the 255-byte slot and strips interior NUL bytes.
pub fn set_dynamic_label(hash: u32, text: Option<&str>) {
    let mut d = dyn_labels().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = text {
        let cleaned: String = s.chars().filter(|&c| c != '\0').collect();
        let mut end = cleaned.len().min(DYN_BUF_LEN - 1);
        while end > 0 && !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        let bytes = &cleaned.as_bytes()[..end];
        // If this hash already points to identical bytes, avoid consuming a ring slot.
        if let Some(&(_, ptr)) = d.entries.iter().find(|(h, _)| *h == hash) {
            // SAFETY: `ptr` points into our NUL-terminated `ring` slot.
            let cur = unsafe { std::ffi::CStr::from_ptr(ptr) }.to_bytes();
            if cur == bytes {
                return;
            }
        }
        let slot = d.next;
        d.next = (d.next + 1) % DYN_RING_SLOTS;
        let buf = &mut d.ring[slot];
        buf[..bytes.len()].copy_from_slice(bytes);
        buf[bytes.len()] = 0;
        let ptr = buf.as_ptr() as *const c_char;
        d.entries.retain(|(h, _)| *h != hash);
        d.entries.push((hash, ptr));
    } else {
        d.entries.retain(|(h, _)| *h != hash);
    }
}

/// Serves `text` for the game text key `hash` (None stops serving it, the game's own text returns).
/// Needs the lookup hook installed (see [`install_vise_text_lookup`]).
pub fn set_label(hash: u32, text: Option<&'static std::ffi::CStr>) {
    let text = text.map(crate::vise::i18n::translate_cstr);
    let mut l = LABELS.lock().unwrap_or_else(|e| e.into_inner());
    l.retain(|(h, _)| *h != hash);
    if let Some(t) = text {
        l.push((hash, t));
    }
}

unsafe extern "system" fn hook_text_lookup(
    ctx: *mut c_void,
    hash: u32,
    flag: u32,
) -> *const c_char {
    if let Some(m) = DYN_LABELS.get()
        && let Ok(d) = m.try_lock()
        && let Some(&(_, ptr)) = d.entries.iter().find(|(h, _)| *h == hash)
    {
        return ptr;
    }
    if let Ok(l) = LABELS.try_lock()
        && let Some((_, t)) = l.iter().find(|(h, _)| *h == hash)
    {
        return t.as_ptr();
    }
    if hash == HASH_MODS {
        return crate::vise::i18n::translate_cstr(c"Mod Settings").as_ptr();
    }
    if let Some(text) = crate::vise::native_screen::text_for(hash) {
        return text;
    }
    type Orig = unsafe extern "system" fn(*mut c_void, u32, u32) -> *const c_char;
    let orig: Orig = unsafe { std::mem::transmute(ORIG_TEXT_LOOKUP.load(Ordering::Acquire)) };
    unsafe { orig(ctx, hash, flag) }
}

/// Installs only the managed text-lookup hook needed by VISF's in-game UI.
pub fn install_vise_text_lookup(base: usize) -> Result<(), String> {
    let actual = unsafe {
        std::slice::from_raw_parts(
            (base + RVA_TEXT_LOOKUP) as *const u8,
            PROLOGUE_TEXT_LOOKUP.len(),
        )
    };
    if actual != PROLOGUE_TEXT_LOOKUP {
        return Err("text lookup entry bytes differ from supported build".to_owned());
    }
    crate::vise::host::detour(
        base + RVA_TEXT_LOOKUP,
        PROLOGUE_TEXT_LOOKUP,
        hook_text_lookup as *const () as usize,
        &ORIG_TEXT_LOOKUP,
    )
}

const VISE_PAUSE_ENTRY_FLAG_NONE: u32 = 0; // bundled in Pause Menu -> VISE Plugins
const VISE_PAUSE_ICON_DEFAULT: u32 = 0; // clone Settings stock icon (child 5)

pub(crate) type PauseSelectFn = unsafe extern "C" fn(*mut c_void, u64) -> i32;
type PauseCommandFn = unsafe extern "C" fn(*mut c_void, u64, *const c_void) -> i32;

/// `vise_pause_entry_desc_v1` (ABI 1.9 icon tail, 64 bytes).
#[repr(C)]
struct PauseEntryDesc {
    size: u32,
    flags: u32,
    label: super::StrView,
    on_select: Option<PauseSelectFn>,
    on_command: Option<PauseCommandFn>,
    user: *mut c_void,
    icon_kind: u32,
    icon_index: u32,
    icon_key: u64,
}

const _: () = {
    assert!(std::mem::size_of::<PauseEntryDesc>() == 64);
    assert!(std::mem::offset_of!(PauseEntryDesc, icon_kind) == 48);
    assert!(std::mem::offset_of!(PauseEntryDesc, icon_key) == 56);
};

/// Registers a Pause Menu -> VISE Plugins entry so players can open VISF's native
/// Settings page. `label` must stay valid for the life of the entry.
pub(crate) fn register_pause_entry(
    label: &'static std::ffi::CStr,
    on_select: PauseSelectFn,
) -> Option<super::Handle> {
    let (ctx, register, _) = super::pause_entry_api()?;
    let bytes = label.to_bytes();
    let desc = PauseEntryDesc {
        size: std::mem::size_of::<PauseEntryDesc>() as u32,
        flags: VISE_PAUSE_ENTRY_FLAG_NONE,
        label: super::StrView {
            data: bytes.as_ptr(),
            len: bytes.len(),
        },
        on_select: Some(on_select),
        on_command: None,
        user: std::ptr::null_mut(),
        icon_kind: VISE_PAUSE_ICON_DEFAULT,
        icon_index: 5,
        icon_key: 0,
    };
    type Register =
        unsafe extern "C" fn(*mut c_void, *const PauseEntryDesc, *mut super::Handle) -> i32;
    let register: Register = unsafe { std::mem::transmute(register) };
    let mut handle = super::Handle {
        id: 0,
        generation: 0,
    };
    let status = unsafe { register(ctx as *mut c_void, &desc, &mut handle) };
    (status == super::VISE_OK && handle.id != 0).then_some(handle)
}

pub(crate) fn unregister_pause_entry(handle: super::Handle) {
    let Some((ctx, _, unregister)) = super::pause_entry_api() else {
        return;
    };
    type Unregister = unsafe extern "C" fn(*mut c_void, super::Handle) -> i32;
    let unregister: Unregister = unsafe { std::mem::transmute(unregister) };
    let _ = unsafe { unregister(ctx as *mut c_void, handle) };
}

#[cfg(test)]
mod tests {
    use super::PauseEntryDesc;

    #[test]
    fn pause_entry_desc_matches_vise_abi() {
        assert_eq!(std::mem::size_of::<PauseEntryDesc>(), 64);
        assert_eq!(std::mem::offset_of!(PauseEntryDesc, size), 0);
        assert_eq!(std::mem::offset_of!(PauseEntryDesc, flags), 4);
        assert_eq!(std::mem::offset_of!(PauseEntryDesc, label), 8);
        assert_eq!(std::mem::offset_of!(PauseEntryDesc, on_select), 24);
        assert_eq!(std::mem::offset_of!(PauseEntryDesc, on_command), 32);
        assert_eq!(std::mem::offset_of!(PauseEntryDesc, user), 40);
        assert_eq!(std::mem::offset_of!(PauseEntryDesc, icon_kind), 48);
    }
}
