//! Text-hash lookup for the VISE-managed text hook (`pause_entries::install_vise_text_lookup`).
//!
//! Only the `0xBEBE_0xxx` label prefix is still needed by the VISE plugin; the former standalone
//! native Settings screen builder, its detours and dynamic text table were removed with the
//! standalone payload.

use std::ffi::c_char;

const HASH_PREFIX_MASK: u32 = 0xFFFF_F000;
const HASH_PREFIX: u32 = 0xBEBE_0000;
const HASH_GEN_BIT: u32 = 0x0800;
const HASH_TITLE_MODS: u32 = 0xBEBE_0009;

/// Our labels for `the text lookup` (called by `pause_entries`'s hook): every `0xBEBE_0xxx` hash.
pub(crate) fn text_for(hash: u32) -> Option<*const c_char> {
    ((hash & HASH_PREFIX_MASK) == HASH_PREFIX)
        .then(|| static_text(hash).unwrap_or(c"".as_ptr()))
}

fn static_text(hash: u32) -> Option<*const c_char> {
    match hash & !HASH_GEN_BIT {
        HASH_TITLE_MODS => Some(crate::i18n::translate_cstr(c"MOD SETTINGS").as_ptr()),
        _ => None,
    }
}
