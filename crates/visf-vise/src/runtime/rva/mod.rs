//! Verified RVAs, prologue byte checks, safe title memory reads, ped-pool iteration,
//! and model-record resolution for `game_scarlett_master.exe` (Xbox Series X 1.0.2.1).

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::util::math::{Vec3, unpack_world_pos};

pub static BASE: AtomicUsize = AtomicUsize::new(0);
static SPEECH_API_VERIFIED: AtomicBool = AtomicBool::new(false);

#[inline]
pub fn speech_api_verified() -> bool {
    SPEECH_API_VERIFIED.load(Ordering::Acquire)
}

mod prologues;
mod symbols;
use prologues::VERIFIED_PROLOGUES;
pub use symbols::*;
pub mod npc;
pub mod relationship;
pub use npc::{
    claim_as_mission_entity_locked, is_cop_engaged_locked, release_mission_entity_locked,
};
pub use relationship::boost_relationship_locked;

#[inline]
pub fn base() -> usize {
    BASE.load(Ordering::Acquire)
}

#[inline]
pub fn is_valid_ptr(addr: usize) -> bool {
    addr >= 0x1_0000 && addr < 0x0000_7FFF_FFFF_0000
}

#[inline]
pub unsafe fn rd<T: Copy>(addr: usize) -> Option<T> {
    if !is_valid_ptr(addr) {
        return None;
    }
    Some(unsafe { (addr as *const T).read_unaligned() })
}

#[inline]
pub unsafe fn wr<T: Copy>(addr: usize, val: T) {
    if is_valid_ptr(addr) {
        unsafe { (addr as *mut T).write_unaligned(val) };
    }
}

#[inline]
pub fn check_bytes(addr: usize, expected: &[u8]) -> bool {
    if !is_valid_ptr(addr) {
        return false;
    }
    let slice = unsafe { std::slice::from_raw_parts(addr as *const u8, expected.len()) };
    slice == expected
}

pub(crate) fn is_committed_exec(addr: usize, len: usize) -> bool {
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE, PAGE_EXECUTE_READ,
        PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_NOACCESS, VirtualQuery,
    };
    const EXEC_MASK: u32 =
        PAGE_EXECUTE | PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY;
    let Some(end) = addr.checked_add(len) else {
        return false;
    };
    if !is_valid_ptr(addr) {
        return false;
    }
    let mut mbi = std::mem::MaybeUninit::<MEMORY_BASIC_INFORMATION>::zeroed();
    let got = unsafe {
        VirtualQuery(
            addr as *const std::ffi::c_void,
            mbi.as_mut_ptr(),
            std::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
        )
    };
    if got == 0 {
        return false;
    }
    let mbi = unsafe { mbi.assume_init() };
    let region_end = (mbi.BaseAddress as usize).saturating_add(mbi.RegionSize);
    mbi.State == MEM_COMMIT
        && (mbi.Protect & (PAGE_GUARD | PAGE_NOACCESS)) == 0
        && (mbi.Protect & EXEC_MASK) != 0
        && region_end >= end
}

pub fn is_committed_read(addr: usize, len: usize) -> bool {
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE,
        PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_NOACCESS, PAGE_READONLY, PAGE_READWRITE,
        PAGE_WRITECOPY, VirtualQuery,
    };
    const READ_MASK: u32 = PAGE_READONLY
        | PAGE_READWRITE
        | PAGE_WRITECOPY
        | PAGE_EXECUTE_READ
        | PAGE_EXECUTE_READWRITE
        | PAGE_EXECUTE_WRITECOPY;
    let Some(end) = addr.checked_add(len) else {
        return false;
    };
    if !is_valid_ptr(addr) {
        return false;
    }
    let mut mbi = std::mem::MaybeUninit::<MEMORY_BASIC_INFORMATION>::zeroed();
    let got = unsafe {
        VirtualQuery(
            addr as *const std::ffi::c_void,
            mbi.as_mut_ptr(),
            std::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
        )
    };
    if got == 0 {
        return false;
    }
    let mbi = unsafe { mbi.assume_init() };
    let region_end = (mbi.BaseAddress as usize).saturating_add(mbi.RegionSize);
    mbi.State == MEM_COMMIT
        && (mbi.Protect & (PAGE_GUARD | PAGE_NOACCESS)) == 0
        && (mbi.Protect & READ_MASK) != 0
        && region_end >= end
}

/// Detects whether `addr` already holds a valid external detour placed by another mod or launcher
/// (e.g. `protagonist-swap-mod` on `ReqApply`, or `larp-amd` / `PalmHook` / `Viper` / `x3GPS` on
/// `Native::GET_GAME_TIMER`) so `verify_all_entries` accepts it and `crate::vise::host::detour` can
/// chain cleanly ahead of it instead of aborting VISF initialization.
pub fn detect_external_detour_kind(addr: usize) -> Option<(&'static str, usize)> {
    const ABS_JMP: [u8; 6] = [0xFF, 0x25, 0, 0, 0, 0];
    if !is_committed_exec(addr, 5) {
        return None;
    }
    let cur5 = unsafe { std::slice::from_raw_parts(addr as *const u8, 5) };
    // 1) 5-byte `E9 <rel32>` jump to committed executable memory.
    if cur5[0] == 0xE9 {
        let rel = i32::from_le_bytes([cur5[1], cur5[2], cur5[3], cur5[4]]);
        let dest = (addr + 5).wrapping_add_signed(rel as isize);
        if dest == addr || !is_committed_exec(dest, 1) {
            return None;
        }
        if is_committed_exec(dest, 14) {
            let hdr = unsafe { std::slice::from_raw_parts(dest as *const u8, 14) };
            if hdr[0..6] == ABS_JMP {
                let inner = u64::from_le_bytes(hdr[6..14].try_into().ok()?) as usize;
                if inner == dest || !is_committed_exec(inner, 1) {
                    return None;
                }
            }
        }
        return Some(("E9 rel32", dest));
    }
    // 2) `FF 25 00 00 00 00 <u64>` (14-byte abs indirect) or `FF 25 <rip32>` (6-byte RIP indirect).
    if cur5[0] == 0xFF && cur5[1] == 0x25 && is_committed_exec(addr, 6) {
        let cur6 = unsafe { std::slice::from_raw_parts(addr as *const u8, 6) };
        let disp = i32::from_le_bytes([cur6[2], cur6[3], cur6[4], cur6[5]]);
        if disp == 0 {
            if is_committed_exec(addr, 14) {
                let cur14 = unsafe { std::slice::from_raw_parts(addr as *const u8, 14) };
                let dest = u64::from_le_bytes(cur14[6..14].try_into().ok()?) as usize;
                if dest != addr && is_committed_exec(dest, 1) {
                    return Some(("FF25 abs", dest));
                }
            }
        } else {
            let slot_addr = (addr + 6).wrapping_add_signed(disp as isize);
            if is_committed_read(slot_addr, 8) {
                let dest = unsafe { (slot_addr as *const u64).read_unaligned() } as usize;
                if dest != addr && is_committed_exec(dest, 1) {
                    return Some(("FF25 rip", dest));
                }
            }
        }
    }
    // 3) 12-byte `48 B8 <u64> FF E0` (`mov rax, imm64; jmp rax`).
    if cur5[0] == 0x48 && cur5[1] == 0xB8 && is_committed_exec(addr, 12) {
        let cur12 = unsafe { std::slice::from_raw_parts(addr as *const u8, 12) };
        if cur12[10] == 0xFF && cur12[11] == 0xE0 {
            let dest = u64::from_le_bytes(cur12[2..10].try_into().ok()?) as usize;
            if dest != addr && is_committed_exec(dest, 1) {
                return Some(("mov rax; jmp rax", dest));
            }
        }
    }
    // 4) 2-byte `EB F9` hotpatch short jump back 5 bytes to `E9 <rel32>`.
    if cur5[0] == 0xEB && cur5[1] == 0xF9 {
        if let Some(jump_site) = addr.checked_sub(5)
            && is_committed_exec(jump_site, 5)
        {
            let pre5 = unsafe { std::slice::from_raw_parts(jump_site as *const u8, 5) };
            if pre5[0] == 0xE9 {
                let rel = i32::from_le_bytes([pre5[1], pre5[2], pre5[3], pre5[4]]);
                let dest = addr.wrapping_add_signed(rel as isize);
                if dest != addr && dest != jump_site && is_committed_exec(dest, 1) {
                    return Some(("EB F9 hotpatch", dest));
                }
            }
        }
    }
    None
}

/// Checks all required entry-byte signatures before installing any hook.
/// (`aud_speech_line_play_q` is checked separately because diagnostics builds of `apps/larp` may hook it.)
/// Build-signature preflight, skipping RVAs that another coexistence plugin may own.
/// Those entries are validated per-hook during installation (with optional front-chaining).
pub fn verify_all_entries_excluding(b: usize, excluded: &[usize]) -> Result<(), String> {
    let mut pristine_count = 0usize;
    let mut external_detours: Vec<(&str, usize, &str, usize)> = Vec::new();
    for &(name, rva, expected) in VERIFIED_PROLOGUES {
        if excluded.contains(&rva) {
            continue;
        }
        let addr = b + rva;
        if check_bytes(addr, expected) {
            pristine_count += 1;
        } else if let Some((kind, dest)) = detect_external_detour_kind(addr) {
            external_detours.push((name, rva, kind, dest));
        } else {
            let show_len = expected.len().min(16);
            let found = if is_committed_read(addr, show_len) {
                unsafe { std::slice::from_raw_parts(addr as *const u8, show_len) }.to_vec()
            } else {
                Vec::new()
            };
            return Err(format!(
                "{name} at +{rva:#x} prologue mismatch (found={found:02x?}, expected={:02x?})",
                &expected[..show_len]
            ));
        }
    }
    // Build-identity safety rail: even if an unrelated binary somehow contained valid jump
    // instructions, build 1.0.2.1 must still match exact pristine prologues on the vast majority
    // of the table.
    if pristine_count * 2 < VERIFIED_PROLOGUES.len() {
        return Err(format!(
            "too few pristine 1.0.2.1 prologues ({pristine_count}/{}, {} externally detoured)",
            VERIFIED_PROLOGUES.len(),
            external_detours.len()
        ));
    }
    for (name, rva, kind, dest) in external_detours {
        tracing::info!(
            "intimacy: {name} (+{rva:#x}) already externally detoured ({kind} -> {dest:#x}); will chain cleanly"
        );
    }
    SPEECH_API_VERIFIED.store(true, Ordering::Release);
    Ok(())
}

/// Resolves `CBaseModelInfo*` for a 64-bit `mm3_64` model key (e.g. `MANDY_MODEL_KEY`).
/// Resolves `(model_number, CBaseModelInfo*)` for a 64-bit `mm3_64` model key.
pub fn lookup_model(key: u64) -> Option<(u32, usize)> {
    let b = base();
    if b == 0 || key == 0 {
        return None;
    }
    unsafe {
        let buckets = u64::from(rd::<u32>(b + RVA_MAP_COUNT)?);
        if buckets == 0 {
            return None;
        }
        let bucket = b + RVA_MAP_BUCKETS + (key % buckets) as usize * BUCKET_STRIDE;
        let entries = (rd::<u32>(bucket + 4)? as usize).min(1 << 20);
        let keys = rd::<usize>(bucket + 8)?;
        let numbers = rd::<usize>(bucket + 0x18)?;
        let idx = (0..entries).find(|&i| rd::<u64>(keys + i * 8) == Some(key))?;
        let number = rd::<u32>(numbers + idx * 4)? & NO_MODEL;
        if number == NO_MODEL {
            return None;
        }
        let in_use = rd::<usize>(b + RVA_IN_USE)?;
        if (rd::<u8>(in_use + (number >> 3) as usize)? >> (number & 7)) & 1 == 0 {
            return None;
        }
        let records = rd::<usize>(b + RVA_RECORDS)?;
        let stride = rd::<u32>(b + RVA_STRIDE)? as usize;
        let record = rd::<usize>(records + number as usize * stride)?;
        (record != 0).then_some((number, record))
    }
}

/// Resolves `CBaseModelInfo*` for a 64-bit `mm3_64` model key (e.g. `MANDY_MODEL_KEY`).
pub fn lookup_model_record(key: u64) -> Option<usize> {
    lookup_model(key).map(|(_, rec)| rec)
}

/// Returns true if `ped` uses the given 64-bit `mm3_64` model key.
pub fn is_ped_model(ped: usize, key: u64) -> bool {
    let Some(rec) = lookup_model_record(key) else {
        return false;
    };
    unsafe { rd::<usize>(ped + ENT_MODEL_INFO_OFF) == Some(rec) }
}

/// Returns true if `ped` is `cs_mandy`.
pub fn is_mandy_ped(ped: usize) -> bool {
    is_ped_model(ped, MANDY_MODEL_KEY)
}

/// Which playable protagonist is currently controlled by the local player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveProtagonist {
    Jason,
    Lucia,
}

/// Returns true if `ped` is `player_one` (Jason).
pub fn is_jason_ped(ped: usize) -> bool {
    let Some(jason_rec) = lookup_model_record(JASON_MODEL_KEY) else {
        return false;
    };
    unsafe { rd::<usize>(ped + ENT_MODEL_INFO_OFF) == Some(jason_rec) }
}

/// Returns true if `ped` is `player_zero` (Lucia).
pub fn is_lucia_ped(ped: usize) -> bool {
    let Some(lucia_rec) = lookup_model_record(LUCIA_MODEL_KEY) else {
        return false;
    };
    unsafe { rd::<usize>(ped + ENT_MODEL_INFO_OFF) == Some(lucia_rec) }
}

/// Identifies the active playable protagonist (`Jason` or `Lucia`), or `None` if neither is active.
pub fn active_protagonist() -> Option<ActiveProtagonist> {
    let ped = local_player_ped()?;
    if is_jason_ped(ped) {
        Some(ActiveProtagonist::Jason)
    } else if is_lucia_ped(ped) {
        Some(ActiveProtagonist::Lucia)
    } else {
        None
    }
}

/// Resolves the model table index (`model_number`) for a live `CPed*` by matching its `CBaseModelInfo*`.
pub fn ped_model_number(ped: usize) -> Option<u32> {
    let b = base();
    if b == 0 || !is_valid_ptr(ped) {
        return None;
    }
    let want_rec = unsafe { rd::<usize>(ped + ENT_MODEL_INFO_OFF)? };
    if !is_valid_ptr(want_rec) {
        return None;
    }
    if let Some((num, rec)) = lookup_model(MANDY_MODEL_KEY) {
        if rec == want_rec {
            return Some(num);
        }
    }
    if let Some((num, rec)) = lookup_model(LUCIA_MODEL_KEY) {
        if rec == want_rec {
            return Some(num);
        }
    }
    if let Some((num, rec)) = lookup_model(JASON_MODEL_KEY) {
        if rec == want_rec {
            return Some(num);
        }
    }
    unsafe {
        let records = rd::<usize>(b + RVA_RECORDS)?;
        let stride = rd::<u32>(b + RVA_STRIDE)? as usize;
        let in_use = rd::<usize>(b + RVA_IN_USE)?;
        if stride == 0 || !is_valid_ptr(records) || !is_valid_ptr(in_use) {
            return None;
        }
        // Scan active model indices up to 32,768 (game has ~12,326 models).
        for num in 0..32_768u32 {
            if (rd::<u8>(in_use + (num >> 3) as usize)? >> (num & 7)) & 1 == 0 {
                continue;
            }
            if rd::<usize>(records + (num as usize) * stride) == Some(want_rec) {
                return Some(num);
            }
        }
    }
    None
}

/// Pure lookup in the C++ clothing item store (`0x140065FB0(0, item)`): returns true once `item`'s
/// wardrobe PRD0 file has finished streaming and is safe to pass to `RVA_PUT_PIECE`.
pub fn item_def_exists(item: u32) -> bool {
    let b = base();
    if b == 0 {
        return false;
    }
    unsafe {
        let f: extern "win64" fn(u8, u32) -> usize = std::mem::transmute(b + RVA_ITEM_DEF);
        f(0, item) != 0
    }
}

/// Submits one low-level look request and immediately balances the native request handle.
/// Gameplay callers must use the proven streaming-safe context in
/// `undress::hook_every_frame_stream`, after the original callback completes.
unsafe fn submit_load_look_request(b: usize, model_idx: u32, look: &mut [u8; 16], flags: u8) {
    let mut request = [0u8; 0x18];
    let load_look: unsafe extern "win64" fn(*mut u8, u32, *mut u8, u8) =
        unsafe { std::mem::transmute(b + RVA_LOAD_LOOK) };
    let release_request: unsafe extern "win64" fn(*mut u8) =
        unsafe { std::mem::transmute(b + RVA_LOAD_LOOK_REQUEST_DTOR) };
    unsafe {
        load_look(request.as_mut_ptr(), model_idx, look.as_mut_ptr(), flags);
        release_request(request.as_mut_ptr());
    }
}

/// Preloads the exact nude body/genital/nipple packs required by `target_ped`'s model.
/// This must only run from `undress::hook_every_frame_stream`, after the original callback.
///
/// Pack selection is intentionally targeted per character so Mandy (`is_mandy == true`) never loads
/// `packs.rpf@123e010` (whose `0x7f6cd8ad` `Base` variant overrides `@3a60010`'s `h3` normal map
/// `0x5091e86de6196bc3` with an unstreamed hash `0x40e7319fd21fc0a5`), while `@123e010` escorts
/// stream `@123e010` cleanly so their `v2`/`v4` genital variants (`0x9D90_363B` / `0xC152_FDC0`)
/// and exact skin-tone diffuses are resident.
pub fn preload_mandy_nude_files(
    target_ped: usize,
    is_mandy: bool,
    genitals_item: u32,
    need_stage_lingerie: bool,
) {
    let b = base();
    if b == 0 {
        return;
    }
    let Some(target_num) = ped_model_number(target_ped)
        .or_else(|| lookup_model(MANDY_MODEL_KEY).map(|(n, _)| n))
        .or_else(|| lookup_model(LUCIA_MODEL_KEY).map(|(n, _)| n))
    else {
        tracing::warn!("intimacy: could not resolve target model number for nude file preload");
        return;
    };
    let need_vicki = is_mandy
        || need_stage_lingerie
        || genitals_item == crate::people::undress::ITEM_GENITALS_VICKI_TAN;
    let need_vicki_genitals = genitals_item == crate::people::undress::ITEM_GENITALS_VICKI_TAN;
    let need_all_tones = !is_mandy
        && matches!(
            genitals_item,
            crate::people::undress::ITEM_GENITALS_LIGHT_CAU
                | crate::people::undress::ITEM_GENITALS_DEEP_BROWN
                | crate::people::undress::ITEM_GENITALS_OLIVE_LATINA
                | crate::people::undress::ITEM_GENITALS_FAIR_ASIAN
        );
    let need_mandy_tone = is_mandy
        || genitals_item == crate::people::undress::ITEM_GENITALS_LIGHT_CAU
        || need_all_tones;
    unsafe {
        let default_look: extern "win64" fn(*mut u8, u32, u32) =
            std::mem::transmute(b + RVA_DEFAULT_LOOK);
        let stream_pack = |label: &str, key: u64, max_looks: usize, also_onto_src: bool| {
            let Some((pack_num, pack_rec)) = lookup_model(key) else {
                return;
            };
            let filed = rd::<u32>(pack_rec + RECORD_WARDROBE_OFF).unwrap_or(0);
            let mut count = 0usize;
            let mut first = 0u32;
            while count < max_looks {
                let mut l = [0u8; 16];
                default_look(l.as_mut_ptr(), pack_num, count as u32);
                let id = u32::from_le_bytes([l[0], l[1], l[2], l[3]]);
                let under = u32::from_le_bytes([l[4], l[5], l[6], l[7]]);
                if (filed != 0 && under != filed) || (count > 0 && id == first) {
                    break;
                }
                if count == 0 {
                    first = id;
                }
                submit_load_look_request(b, target_num, &mut l, 1);
                if also_onto_src && pack_num != target_num {
                    submit_load_look_request(b, pack_num, &mut l, 1);
                }
                count += 1;
            }
            tracing::debug!(
                "intimacy: requested {label} ({count} looks) stream onto pack={pack_num} & target={target_num}"
            );
        };

        // 1) Lucia's looks on BOTH `lucia_num` and `target_num`: streams shared `bodygenitalsgen_fr1_008`
        //    mesh + normal map (`h3=0x5091e86de6196bc3`) + pubic hair `0x1058_a252`.
        if let Some((lucia_num, _)) = lookup_model(LUCIA_MODEL_KEY) {
            for idx in 0..4u32 {
                let mut look = [0u8; 16];
                default_look(look.as_mut_ptr(), lucia_num, idx);
                submit_load_look_request(b, lucia_num, &mut look, 1);
                if target_num != lucia_num {
                    submit_load_look_request(b, target_num, &mut look, 1);
                }
            }
            tracing::debug!(
                "intimacy: requested Lucia fr1 nude pieces stream onto lucia={lucia_num} & target={target_num}"
            );
        }

        // 2) Vicki's chest/stage pack (for Vicki + fallback areolas/nipples).
        if need_vicki {
            stream_pack(
                "Vicki chest pack (packs.rpf@3c74010)",
                VICKI_MODEL_KEY,
                128,
                false,
            );
        }

        // 3) Mandy's own looks (bikini pieces `0x662d_9bf7` + `0x191c_995c` when cycling Mandy outfits).
        if is_mandy {
            stream_pack(
                "Mandy bikini pack (packs.rpf@387e010)",
                MANDY_MODEL_KEY,
                32,
                true,
            );
        }

        // 4) Mandy-tone nude pack (`packs.rpf@3a60010`, `0x768f_20fb` nipples + `0x1ee1_efb2` Base):
        //    loaded BEFORE `@123e010` so `0x7f6cd8ad` `Base` keeps `h3=0x5091e86de6196bc3` if the
        //    C++ item store preserves first-registered entries.
        if need_mandy_tone {
            stream_pack(
                "Mandy-tone nude pack (packs.rpf@3a60010)",
                MANDY_TONE_MODEL_KEY,
                64,
                true,
            );
        }

        // 5) Universal 4-skin-tone `fr1` nude pack (`packs.rpf@123e010`) — ONLY for non-Mandy escorts,
        //    so its 16 full-nude looks stream `v2`/`v3`/`v4` genitals (`0x1ee1_efb2`, `0xcda1_a082`,
        //    `0x2b55_a578`, `0xf4e0_c036`) cleanly onto `target_num`.
        if need_all_tones {
            stream_pack(
                "all-tones fr1 (packs.rpf@123e010)",
                ALL_TONES_NUDE_MODEL_KEY,
                16,
                true,
            );
        }

        // 6) Vicki's bespoke tanned genitals (`packs.rpf@42a1010`, `0x0d0f_4c0d` Base).
        if need_vicki_genitals {
            stream_pack(
                "Vicki-tan genitals (packs.rpf@42a1010)",
                VICKI_GENITALS_MODEL_KEY,
                16,
                true,
            );
        }
    }
}

/// Streams the skin-tone-matched named `mr1` male nude pack (`cs_naked_john` / `cs_boobie_ike` /
/// `cs_omar_dawoud` / `cs_bert`, all inheriting shared `0xDC0F_0754` `bodygenitalsgen_mr1_000`
/// mesh + `MH_C_Penis*` bones + exact skin-tone diffuse textures) onto `target_ped`. This must
/// only run from `undress::hook_every_frame_stream`, after the original callback.
///
/// Uses the ordinary asynchronous streaming flag (`1`) for every look. The persistent `0x22`
/// request used by `CPedFactory::CreatePedDirect` can synchronously wait for streaming-worker
/// completion and deadlocks when this callback is already participating in a game-frame barrier.
/// Jason's Caucasian looks are intentionally never streamed onto non-Jason male NPCs.
pub fn preload_male_nude_files(target_ped: usize, genitals_item: u32) {
    let b = base();
    if b == 0 {
        return;
    }
    let Some(target_num) = ped_model_number(target_ped) else {
        tracing::warn!(
            "intimacy: could not resolve target model number for male nude file preload"
        );
        return;
    };
    unsafe {
        let default_look: extern "win64" fn(*mut u8, u32, u32) =
            std::mem::transmute(b + RVA_DEFAULT_LOOK);
        let stream_pack = |label: &str, key: u64, max_looks: usize, also_onto_src: bool| {
            let Some((pack_num, pack_rec)) = lookup_model(key) else {
                return;
            };
            let filed = rd::<u32>(pack_rec + RECORD_WARDROBE_OFF).unwrap_or(0);
            let mut count = 0usize;
            let mut first = 0u32;
            while count < max_looks {
                let mut l = [0u8; 16];
                default_look(l.as_mut_ptr(), pack_num, count as u32);
                let id = u32::from_le_bytes([l[0], l[1], l[2], l[3]]);
                let under = u32::from_le_bytes([l[4], l[5], l[6], l[7]]);
                if (filed != 0 && under != filed) || (count > 0 && id == first) {
                    break;
                }
                if count == 0 {
                    first = id;
                }
                submit_load_look_request(b, target_num, &mut l, 1);
                if also_onto_src && pack_num != target_num {
                    submit_load_look_request(b, pack_num, &mut l, 1);
                }
                count += 1;
            }
            tracing::info!(
                "intimacy: requested {label} ({count} looks, async) stream onto pack={pack_num} & target={target_num}"
            );
        };

        // Stream ONLY the matched skin-tone `0xDC0F_0754` male genital leaf pack onto `target_num`.
        let (label, key, max_looks) = match genitals_item {
            crate::people::undress::ITEM_MALE_GENITALS_BLK => (
                "Boobie-tone mr1 genitals (packs.rpf@3231010)",
                MALE_GEN_BLK_MODEL_KEY,
                18,
            ),
            crate::people::undress::ITEM_MALE_GENITALS_TAN => (
                "Omar-tone mr1 genitals (packs.rpf@39b3010)",
                MALE_GEN_TAN_MODEL_KEY,
                12,
            ),
            crate::people::undress::ITEM_MALE_GENITALS_FAIR => (
                "Bert-tone mr1 genitals (packs.rpf@31e0010)",
                MALE_GEN_FAIR_MODEL_KEY,
                8,
            ),
            _ => (
                "NakedJohn-tone mr1 genitals (packs.rpf@3947010)",
                MALE_GEN_CAU_MODEL_KEY,
                8,
            ),
        };
        stream_pack(label, key, max_looks, true);
    }
}

/// Current local player `CPed*`, or `None` during load/switch.
pub fn local_player_ped() -> Option<usize> {
    let b = base();
    if b == 0 {
        return None;
    }
    let p = unsafe { rd::<usize>(b + RVA_PLAYER_PED)? };
    is_valid_ptr(p).then_some(p)
}

/// Unpacks a `CPed*`'s world position.
pub fn entity_world_pos(ent: usize) -> Option<Vec3> {
    let raw = unsafe { rd::<[u32; 4]>(ent + ENT_POS_OFF)? };
    Some(unpack_world_pos(raw))
}

/// Reads an entity's generation-stamped 32-bit pool handle (`[ent + 0x9C]`), or `None` if invalid/zero.
pub fn entity_handle(ent: usize) -> Option<u32> {
    if !is_valid_ptr(ent) {
        return None;
    }
    let h = unsafe { rd::<u32>(ent + ENT_HANDLE_OFF)? };
    (h != 0).then_some(h)
}

/// Reads a `CPed*`'s forward heading (yaw in radians, matching `atan2(right.y, forward.y)`).
pub fn entity_yaw(ent: usize) -> f32 {
    unsafe {
        let ry = rd::<f32>(ent + ENT_RIGHT_OFF + 4).unwrap_or(0.0);
        let fy = rd::<f32>(ent + ENT_FWD_OFF + 4).unwrap_or(1.0);
        ry.atan2(fy)
    }
}

/// Walks the verified ped pool (`0x14ABB6918`, `helper-C.md` §1.2) and invokes `f(ped, pos, model_record)`
/// for every live ped (excluding `skip_ped`).
pub fn for_each_live_ped<F: FnMut(usize, Vec3, usize)>(skip_ped: usize, mut f: F) {
    let b = base();
    if b == 0 {
        return;
    }
    unsafe {
        let Some(pool) = rd::<usize>(b + RVA_PED_POOL) else {
            return;
        };
        if !is_valid_ptr(pool) {
            return;
        }
        let Some(items) = rd::<usize>(pool) else {
            return;
        };
        let Some(stride) = rd::<u32>(pool + 8) else {
            return;
        };
        let Some(count) = rd::<u32>(pool + 0x0C) else {
            return;
        };
        let Some(gen_ptr) = rd::<usize>(pool + 0x28) else {
            return;
        };
        let Some(mask) = rd::<u32>(pool + 0x30) else {
            return;
        };
        if !is_valid_ptr(items) || !is_valid_ptr(gen_ptr) || stride == 0 || count > 2048 {
            return;
        }
        for i in 0..(count as usize) {
            let Some(g) = rd::<u32>(gen_ptr + i * 4) else {
                break;
            };
            if (mask & !g) != 0 {
                continue;
            }
            let ped = items + i * (stride as usize);
            if ped == skip_ped || !is_valid_ptr(ped) {
                continue;
            }
            if rd::<u8>(ped + ENT_KIND_OFF) != Some(3) {
                continue;
            }
            let Some(pos) = entity_world_pos(ped) else {
                continue;
            };
            let model_rec = rd::<usize>(ped + ENT_MODEL_INFO_OFF).unwrap_or(0);
            f(ped, pos, model_rec);
        }
    }
}

/// Checks whether a previously captured `CPed*` pointer is still live in the ped pool.
pub fn is_ped_live(ped: usize) -> bool {
    let b = base();
    if b == 0 || !is_valid_ptr(ped) {
        return false;
    }
    unsafe {
        let Some(pool) = rd::<usize>(b + RVA_PED_POOL) else {
            return false;
        };
        let (Some(items), Some(stride), Some(count), Some(gen_ptr), Some(mask)) = (
            rd::<usize>(pool),
            rd::<u32>(pool + 8),
            rd::<u32>(pool + 0x0C),
            rd::<usize>(pool + 0x28),
            rd::<u32>(pool + 0x30),
        ) else {
            return false;
        };
        if !is_valid_ptr(items) || stride == 0 || ped < items {
            return false;
        }
        let off = ped - items;
        if off % (stride as usize) != 0 {
            return false;
        }
        let idx = off / (stride as usize);
        if idx >= (count as usize) {
            return false;
        }
        let Some(g) = rd::<u32>(gen_ptr + idx * 4) else {
            return false;
        };
        (mask & !g) == 0 && rd::<u8>(ped + ENT_KIND_OFF) == Some(3)
    }
}

/// Diagnostic stats returned by `for_each_live_object`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ObjectPoolStats {
    pub pool: usize,
    pub stride: u32,
    pub count: u32,
    pub live: usize,
}

/// Walks the verified `CObjectPool` (`0x14ABBE2E8`, `joaat("Object")`, stride `0x110`, `[obj + 0x30] == 4`)
/// and invokes `f(obj, pos)` for every live dynamic `CObject` prop.
/// Note: `fwBasePool::Init` (`0x1416CBEF4`) uses mask `0x1FFFF` (up to 131,071 slots).
pub fn for_each_live_object<F: FnMut(usize, Vec3)>(mut f: F) -> ObjectPoolStats {
    let mut stats = ObjectPoolStats::default();
    let b = base();
    if b == 0 {
        return stats;
    }
    unsafe {
        let Some(pool) = rd::<usize>(b + RVA_OBJECT_POOL) else {
            return stats;
        };
        stats.pool = pool;
        if !is_valid_ptr(pool) {
            return stats;
        }
        let Some(items) = rd::<usize>(pool) else {
            return stats;
        };
        let Some(stride) = rd::<u32>(pool + 8) else {
            return stats;
        };
        let Some(count) = rd::<u32>(pool + 0x0C) else {
            return stats;
        };
        let Some(gen_ptr) = rd::<usize>(pool + 0x28) else {
            return stats;
        };
        let Some(mask) = rd::<u32>(pool + 0x30) else {
            return stats;
        };
        stats.stride = stride;
        stats.count = count;
        if !is_valid_ptr(items) || !is_valid_ptr(gen_ptr) || stride == 0 || count > 0x20000 {
            return stats;
        }
        for i in 0..(count as usize) {
            let Some(g) = rd::<u32>(gen_ptr + i * 4) else {
                break;
            };
            if (mask & !g) != 0 {
                continue;
            }
            let obj = items + i * (stride as usize);
            if !is_valid_ptr(obj) {
                continue;
            }
            if rd::<u8>(obj + ENT_KIND_OFF) != Some(4) {
                continue;
            }
            stats.live += 1;
            let Some(pos) = entity_world_pos(obj) else {
                continue;
            };
            f(obj, pos);
        }
    }
    stats
}

/// Returns true if a live `CEntity*` has `IS_VISIBLE` (`[ent + 0x34] & 1`) set.
#[inline]
pub fn entity_is_visible(ent: usize) -> bool {
    if !is_valid_ptr(ent) {
        return false;
    }
    unsafe { (rd::<u32>(ent + ENT_FLAGS_OFF).unwrap_or(0) & 1) != 0 }
}

/// Reads an entity's full world orientation basis `(right, fwd, up, pos)` from `+0x40..+0x7C`.
pub fn entity_basis_and_pos(ent: usize) -> Option<(Vec3, Vec3, Vec3, Vec3)> {
    let pos = entity_world_pos(ent)?;
    unsafe {
        let r = rd::<[f32; 3]>(ent + ENT_RIGHT_OFF)?;
        let f = rd::<[f32; 3]>(ent + ENT_FWD_OFF)?;
        let u = rd::<[f32; 3]>(ent + ENT_UP_OFF)?;
        let right = Vec3::new(r[0], r[1], r[2]);
        let fwd = Vec3::new(f[0], f[1], f[2]);
        let up = Vec3::new(u[0], u[1], u[2]);
        let ok = right.x.is_finite()
            && right.y.is_finite()
            && right.z.is_finite()
            && fwd.x.is_finite()
            && fwd.y.is_finite()
            && fwd.z.is_finite()
            && up.x.is_finite()
            && up.y.is_finite()
            && up.z.is_finite()
            && right.len_sq() > 0.25
            && fwd.len_sq() > 0.25
            && up.len_sq() > 0.25;
        ok.then_some((right, fwd, up, pos))
    }
}

/// Reads a live entity's `(key64, bb_min, bb_max)` directly from its `CBaseModelInfo*` (`[ent + 0x20]`).
pub fn entity_model_key64_and_aabb(ent: usize) -> Option<(u64, Vec3, Vec3)> {
    if !is_valid_ptr(ent) {
        return None;
    }
    unsafe {
        let mi = rd::<usize>(ent + ENT_MODEL_INFO_OFF)?;
        if !is_valid_ptr(mi) {
            return None;
        }
        let key64 = rd::<u64>(mi + MI_KEY64_OFF)?;
        if key64 == 0 {
            return None;
        }
        let bmin = rd::<[f32; 3]>(mi + MI_BB_MIN_OFF)?;
        let bmax = rd::<[f32; 3]>(mi + MI_BB_MAX_OFF)?;
        let min = Vec3::new(bmin[0], bmin[1], bmin[2]);
        let max = Vec3::new(bmax[0], bmax[1], bmax[2]);
        let valid = min.x.is_finite()
            && min.y.is_finite()
            && min.z.is_finite()
            && max.x.is_finite()
            && max.y.is_finite()
            && max.z.is_finite()
            && max.x > min.x
            && max.y > min.y
            && max.z > min.z;
        valid.then_some((key64, min, max))
    }
}

/// Walks the verified `CBuildingPool` (`0x14A9EC938`, `joaat("Building")`, stride `0xE0`, `[bldg + 0x30] == 1`)
/// and invokes `f(bldg, pos)` for every live static `CBuilding` entity (including interior MLO furniture).
pub fn for_each_live_building<F: FnMut(usize, Vec3)>(mut f: F) -> ObjectPoolStats {
    let mut stats = ObjectPoolStats::default();
    let b = base();
    if b == 0 {
        return stats;
    }
    unsafe {
        let Some(pool) = rd::<usize>(b + RVA_BUILDING_POOL) else {
            return stats;
        };
        stats.pool = pool;
        if !is_valid_ptr(pool) {
            return stats;
        }
        let Some(items) = rd::<usize>(pool) else {
            return stats;
        };
        let Some(stride) = rd::<u32>(pool + 8) else {
            return stats;
        };
        let Some(count) = rd::<u32>(pool + 0x0C) else {
            return stats;
        };
        let Some(gen_ptr) = rd::<usize>(pool + 0x28) else {
            return stats;
        };
        let Some(mask) = rd::<u32>(pool + 0x30) else {
            return stats;
        };
        stats.stride = stride;
        stats.count = count;
        if !is_valid_ptr(items) || !is_valid_ptr(gen_ptr) || stride == 0 || count > 0x20000 {
            return stats;
        }
        for i in 0..(count as usize) {
            let Some(g) = rd::<u32>(gen_ptr + i * 4) else {
                break;
            };
            if (mask & !g) != 0 {
                continue;
            }
            let bldg = items + i * (stride as usize);
            if !is_valid_ptr(bldg) {
                continue;
            }
            if rd::<u8>(bldg + ENT_KIND_OFF) != Some(1) {
                continue;
            }
            stats.live += 1;
            let Some(pos) = entity_world_pos(bldg) else {
                continue;
            };
            f(bldg, pos);
        }
    }
    stats
}

/// Walks the verified `CVehiclePool` (`0x14ABBE8C8`, `[veh + 0x30] == 2`, same `fwBasePool` layout)
/// and invokes `f(veh, pos)` for every live `CVehicle`.
pub fn for_each_live_vehicle<F: FnMut(usize, Vec3)>(mut f: F) {
    let b = base();
    if b == 0 {
        return;
    }
    unsafe {
        let Some(pool) = rd::<usize>(b + RVA_VEHICLE_POOL) else {
            return;
        };
        if !is_valid_ptr(pool) {
            return;
        }
        let Some(items) = rd::<usize>(pool) else {
            return;
        };
        let Some(stride) = rd::<u32>(pool + 8) else {
            return;
        };
        let Some(count) = rd::<u32>(pool + 0x0C) else {
            return;
        };
        let Some(gen_ptr) = rd::<usize>(pool + 0x28) else {
            return;
        };
        let Some(mask) = rd::<u32>(pool + 0x30) else {
            return;
        };
        if !is_valid_ptr(items) || !is_valid_ptr(gen_ptr) || stride == 0 || count > 2048 {
            return;
        }
        for i in 0..(count as usize) {
            let Some(g) = rd::<u32>(gen_ptr + i * 4) else {
                break;
            };
            if (mask & !g) != 0 {
                continue;
            }
            let veh = items + i * (stride as usize);
            if !is_valid_ptr(veh) {
                continue;
            }
            if rd::<u8>(veh + ENT_KIND_OFF) != Some(2) {
                continue;
            }
            let Some(pos) = entity_world_pos(veh) else {
                continue;
            };
            f(veh, pos);
        }
    }
}

/// Returns the exact real seat count of a live `CVehicle*` (`CVehicle::GetNumSeats` `0x1450E1770`,
/// reading `[CVehicleModelInfo + 0x83C]`: e.g. `2` for a 2-door coupe or single-cab pickup,
/// `4` for a 4-door sedan / SUV / crew-cab pickup). Pure read-only lookup, safe on any thread.
pub fn vehicle_num_seats(veh: usize) -> Option<u32> {
    let b = base();
    if b == 0 || !is_vehicle_live(veh) {
        return None;
    }
    let addr = b + RVA_VEH_GET_NUM_SEATS;
    if !check_bytes(addr, ENTRY_VEH_GET_NUM_SEATS) && detect_external_detour_kind(addr).is_none() {
        return None;
    }
    let f: unsafe extern "system" fn(usize) -> u32 =
        unsafe { std::mem::transmute(b + RVA_VEH_GET_NUM_SEATS) };
    Some(unsafe { f(veh) })
}

/// Checks whether a previously captured `CVehicle*` pointer is still live in `CVehiclePool` (`0x14ABBE8C8`).
pub fn is_vehicle_live(veh: usize) -> bool {
    let b = base();
    if b == 0 || !is_valid_ptr(veh) {
        return false;
    }
    unsafe {
        let Some(pool) = rd::<usize>(b + RVA_VEHICLE_POOL) else {
            return false;
        };
        let (Some(items), Some(stride), Some(count), Some(gen_ptr), Some(mask)) = (
            rd::<usize>(pool),
            rd::<u32>(pool + 8),
            rd::<u32>(pool + 0x0C),
            rd::<usize>(pool + 0x28),
            rd::<u32>(pool + 0x30),
        ) else {
            return false;
        };
        if !is_valid_ptr(items) || stride == 0 || veh < items {
            return false;
        }
        let off = veh - items;
        if off % (stride as usize) != 0 {
            return false;
        }
        let idx = off / (stride as usize);
        if idx >= (count as usize) {
            return false;
        }
        let Some(g) = rd::<u32>(gen_ptr + idx * 4) else {
            return false;
        };
        (mask & !g) == 0 && rd::<u8>(veh + ENT_KIND_OFF) == Some(2)
    }
}

/// Checks whether a previously captured `CObject*` pointer is still live in `CObjectPool` (`0x14ABBE2E8`).
pub fn is_object_live(obj: usize) -> bool {
    let b = base();
    if b == 0 || !is_valid_ptr(obj) {
        return false;
    }
    unsafe {
        let Some(pool) = rd::<usize>(b + RVA_OBJECT_POOL) else {
            return false;
        };
        let (Some(items), Some(stride), Some(count), Some(gen_ptr), Some(mask)) = (
            rd::<usize>(pool),
            rd::<u32>(pool + 8),
            rd::<u32>(pool + 0x0C),
            rd::<usize>(pool + 0x28),
            rd::<u32>(pool + 0x30),
        ) else {
            return false;
        };
        if !is_valid_ptr(items) || stride == 0 || obj < items {
            return false;
        }
        let off = obj - items;
        if off % (stride as usize) != 0 {
            return false;
        }
        let idx = off / (stride as usize);
        if idx >= (count as usize) {
            return false;
        }
        let Some(g) = rd::<u32>(gen_ptr + idx * 4) else {
            return false;
        };
        (mask & !g) == 0 && rd::<u8>(obj + ENT_KIND_OFF) == Some(4)
    }
}

/// Finds Mandy (`cs_mandy`) within `max_dist` meters of `origin`.
pub fn find_mandy_near(player: usize, origin: Vec3, max_dist: f32) -> Option<(usize, Vec3)> {
    let mandy_rec = lookup_model_record(MANDY_MODEL_KEY)?;
    let mut best: Option<(usize, Vec3, f32)> = None;
    for_each_live_ped(player, |ped, pos, rec| {
        if rec == mandy_rec {
            let d = pos.dist(origin);
            if d <= max_dist && best.map_or(true, |b| d < b.2) {
                best = Some((ped, pos, d));
            }
        }
    });
    best.map(|(p, pos, _)| (p, pos))
}

/// Finds the nearest live non-player ped within `max_dist` meters of `origin` (for debug/replay hotkey).
pub fn find_nearest_ped(player: usize, origin: Vec3, max_dist: f32) -> Option<(usize, Vec3)> {
    let mut best: Option<(usize, Vec3, f32)> = None;
    for_each_live_ped(player, |ped, pos, _| {
        let d = pos.dist(origin);
        if d <= max_dist && best.map_or(true, |b| d < b.2) {
            best = Some((ped, pos, d));
        }
    });
    best.map(|(p, pos, _)| (p, pos))
}

/// Calls `GetEntitySkeleton(ent) -> crSkeleton*` (`0x144E258A0`).
pub fn entity_skeleton(ent: usize) -> Option<usize> {
    let b = base();
    if b == 0 || !is_valid_ptr(ent) {
        return None;
    }
    let f: unsafe extern "C" fn(usize) -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_ENTITY_SKELETON) };
    let skel = unsafe { f(ent) };
    is_valid_ptr(skel).then_some(skel)
}

/// Calls `crSkeleton::GetBoneIndexFromTag(skel, tag, &mut out) -> bool` (`0x1400746E0`).
pub fn bone_index_from_tag(skel: usize, tag: u32) -> Option<i32> {
    let b = base();
    if b == 0 || !is_valid_ptr(skel) {
        return None;
    }
    let f: unsafe extern "C" fn(usize, u32, *mut i32) -> u8 =
        unsafe { std::mem::transmute(b + RVA_GET_BONE_IDX_FROM_TAG) };
    let mut idx = -1i32;
    let ok = unsafe { f(skel, tag, &mut idx) };
    (ok != 0 && idx >= 0).then_some(idx)
}

/// Calls `GetEntityBonePosition(ent, tag, &mut out) -> u8` (`0x140AAA700`).
pub fn entity_bone_world_pos(ent: usize, tag: u32) -> Option<Vec3> {
    let b = base();
    if b == 0 || !is_valid_ptr(ent) {
        return None;
    }
    #[repr(align(16))]
    struct Aligned4([f32; 4]);
    let mut out = Aligned4([0.0; 4]);
    let f: unsafe extern "C" fn(usize, u32, *mut [f32; 4]) -> u8 =
        unsafe { std::mem::transmute(b + RVA_GET_ENTITY_BONE_POS) };
    let ok = unsafe { f(ent, tag, &mut out.0) };
    (ok != 0).then_some(Vec3::new(out.0[0], out.0[1], out.0[2]))
}

#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EntityRef16(pub [u64; 2]);

/// Converts a live `CPed*` into its 16-byte script `EntityRef16` (`0x1402A6520`, mode = 2).
/// Caller must run on the script thread while holding `RVA_NATIVES_LOCK`.
pub unsafe fn entity_to_ref16_locked(ped: usize) -> Option<EntityRef16> {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return None;
    }
    let mut r = EntityRef16::default();
    let f: unsafe extern "system" fn(usize, *mut EntityRef16, u32) =
        unsafe { std::mem::transmute(b + RVA_ENTITY_TO_REF16) };
    unsafe { f(ped, &mut r, 2) };
    (r.0[0] != 0 || r.0[1] != 0).then_some(r)
}

/// Returns the entity currently selected by the title's native player-interaction system.
/// Caller must run on the script thread while holding `RVA_NATIVES_LOCK`.
pub unsafe fn player_interaction_target_ref_locked() -> Option<EntityRef16> {
    let b = base();
    if b == 0 {
        return None;
    }
    let mut target = EntityRef16::default();
    let f: unsafe extern "win64" fn(u8, *mut EntityRef16, u8, u8) -> u8 =
        unsafe { std::mem::transmute(b + RVA_GET_PLAYER_INTERACTION_TARGET_ENTITY) };
    let found = unsafe { f(0, &mut target, 0, 0) } != 0;
    (found && target != EntityRef16::default()).then_some(target)
}

/// Resolves the native 16-byte interaction target reference directly to its live `CPed*`.
/// This avoids reconstructing references for every pooled ped and then matching them back by value.
pub unsafe fn player_interaction_target_ped_locked() -> Option<usize> {
    let b = base();
    let target = unsafe { player_interaction_target_ref_locked() }?;
    let resolve: unsafe extern "win64" fn(*const EntityRef16) -> usize =
        unsafe { std::mem::transmute(b + 0x0526_E340) };
    let ped = unsafe { resolve(&target) };
    (is_valid_ptr(ped) && is_ped_live(ped)).then_some(ped)
}

/// Immediately flushes primary, secondary, and locomotion tasks on `ped` (`CLEAR_PED_TASKS_IMMEDIATELY` `0x144AA4B50`).
pub unsafe fn clear_ped_tasks_immediately_locked(ped: usize) {
    let b = base();
    if b == 0 {
        return;
    }
    let Some(r) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return;
    };
    let f: unsafe extern "system" fn(*const EntityRef16) =
        unsafe { std::mem::transmute(b + RVA_CLEAR_PED_TASKS_IMM) };
    unsafe { f(&r) };
}

/// Gracefully aborts `CPed*`'s primary and/or secondary tasks via the game's real
/// `TASK::CLEAR_PED_TASKS` (`0x044F_74C0`, wrapper `0x1444BD540`, hash `0x73B08EDD443F0130`).
/// Unlike `CLEAR_PED_TASKS_IMMEDIATELY` (`0x01C9_7670`), this uses `MakeAbortable` + graceful quit
/// instead of calling `aiTaskTree::DeleteTask` / freeing `CTask*` mid-frame. Must hold `RVA_NATIVES_LOCK`.
pub unsafe fn clear_ped_tasks_primary_locked(
    ped: usize,
    clear_non_temp_events: bool,
    clear_primary: bool,
    clear_secondary: bool,
    reset_motion: bool,
) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return false;
    }
    let Some(r) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, u8, u8, u8, u8) =
        unsafe { std::mem::transmute(b + RVA_CLEAR_PED_TASKS_PRIMARY) };
    unsafe {
        f(
            &r,
            u8::from(clear_non_temp_events),
            u8::from(clear_primary),
            u8::from(clear_secondary),
            u8::from(reset_motion),
        );
    }
    true
}

/// Clears `CPed*`'s active secondary task tree via `TASK::CLEAR_PED_SECONDARY_TASK`
/// (`0x044F_75D0`, wrapper `0x1444BD4D0`, hash `0x06DF28F8E8931309`). Must hold `RVA_NATIVES_LOCK`.
pub unsafe fn clear_ped_tasks_real_locked(ped: usize) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return false;
    }
    let f: unsafe extern "win64" fn(usize) =
        unsafe { std::mem::transmute(b + RVA_CLEAR_PED_TASKS) };
    unsafe { f(ped) };
    true
}

/// Immediately flushes `CPed*`'s active `CTaskScriptedAnimation` / primary task tree and resets
/// locomotion back to idle via the game's real `TASK::CLEAR_PED_TASKS_IMMEDIATELY` (`0x01C9_7670`,
/// wrapper `0x1444BD5C0` -> `0x141C97B40` + `MOTIONSTATE_IDLE`). Must hold `RVA_NATIVES_LOCK`.
pub unsafe fn clear_ped_tasks_immediately_real_locked(ped: usize, force_idle_motion: bool) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return false;
    }
    let Some(r) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, u8, u8) =
        unsafe { std::mem::transmute(b + RVA_CLEAR_PED_TASKS_IMM_REAL) };
    unsafe { f(&r, 0, u8::from(force_idle_motion)) };
    true
}

/// Cleanly stops a running `TASK_SCRIPTED_ANIMATION` matching `(dict_hash, clip_hash)` on `ped`
/// via the game's real `TASK::STOP_ANIM_TASK` (`0x044E_C5A0`). Must hold `RVA_NATIVES_LOCK`.
pub unsafe fn stop_anim_task_locked(
    ped: usize,
    dict_hash: u32,
    clip_hash: u32,
    blend_out_delta: f32,
) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || dict_hash == 0 || clip_hash == 0 {
        return false;
    }
    let Some(r) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, u32, u32, f32) =
        unsafe { std::mem::transmute(b + RVA_STOP_ANIM_TASK) };
    unsafe { f(&r, dict_hash, clip_hash, blend_out_delta) };
    true
}

/// Freezes or unfreezes `ped`'s physics collider (`FREEZE_ENTITY_POSITION` `0x143C32630`).
pub unsafe fn freeze_entity_locked(ped: usize, freeze: bool) {
    let b = base();
    if b == 0 {
        return;
    }
    let Some(r) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return;
    };
    let f: unsafe extern "system" fn(*const EntityRef16, u8) =
        unsafe { std::mem::transmute(b + RVA_FREEZE_ENTITY) };
    unsafe { f(&r, u8::from(freeze)) };
}

/// Freezes or unfreezes a live `CVehicle*` (`EntityPtrToRef16` `0x1402A6520` + `FREEZE_ENTITY_POSITION` `0x143C32630`,
/// verified to handle `entity_kind == 2` at `0x143C32686`/`0x143C32762`).
/// Caller must run on the main script thread (`tid == 0`) while holding `RVA_NATIVES_LOCK`.
pub unsafe fn freeze_vehicle_locked(veh: usize, freeze: bool) {
    let b = base();
    if b == 0 || !is_vehicle_live(veh) {
        return;
    }
    let mut r = EntityRef16::default();
    let to_ref: unsafe extern "system" fn(usize, *mut EntityRef16, u32) =
        unsafe { std::mem::transmute(b + RVA_ENTITY_TO_REF16) };
    unsafe { to_ref(veh, &mut r, 2) };
    if r.0[0] == 0 && r.0[1] == 0 {
        return;
    }
    let f: unsafe extern "system" fn(*const EntityRef16, u8) =
        unsafe { std::mem::transmute(b + RVA_FREEZE_ENTITY) };
    unsafe { f(&r, u8::from(freeze)) };
}

/// Synchronous native in-game physics raycast (`0x144B9C030` / `0x14141ABE0` -> `0x140411760`).
/// Casts a segment from `start` to `end` against live `PHLEVEL` geometry matching `include_flags`
/// (`WORLD_PROBE_FLAGS_MAP = 0x4` or `WORLD_PROBE_FLAGS_MAP_AND_PROPS = 0x2084`) and returns
/// the first hit world position `(x, y, z)` if struck.
pub fn probe_world_ray(start: Vec3, end: Vec3, include_flags: u64) -> Option<Vec3> {
    let b = base();
    if b == 0
        || !start.x.is_finite()
        || !start.y.is_finite()
        || !start.z.is_finite()
        || !end.x.is_finite()
        || !end.y.is_finite()
        || !end.z.is_finite()
    {
        return None;
    }
    #[repr(C, align(16))]
    struct ProbeDesc([u8; 0x520]);
    #[repr(C, align(16))]
    struct ProbeHit([u8; 0x40]);
    #[repr(C, align(16))]
    struct AlignedVec4([f32; 4]);

    let mut desc = ProbeDesc([0u8; 0x520]);
    let mut hit = ProbeHit([0u8; 0x40]);
    let s4 = AlignedVec4([start.x, start.y, start.z, 0.0]);
    let e4 = AlignedVec4([end.x, end.y, end.z, 0.0]);

    let ctor: unsafe extern "win64" fn(*mut u8) =
        unsafe { std::mem::transmute(b + RVA_WORLD_PROBE_CTOR) };
    let get_probe: unsafe extern "win64" fn(*mut u8) -> *mut u8 =
        unsafe { std::mem::transmute(b + RVA_WORLD_PROBE_GET) };
    let set_se: unsafe extern "win64" fn(*mut u8, *const AlignedVec4, *const AlignedVec4) =
        unsafe { std::mem::transmute(b + RVA_WORLD_PROBE_SET_SE) };
    let set_res: unsafe extern "win64" fn(*mut u8, *mut u8, u32, u32) =
        unsafe { std::mem::transmute(b + RVA_WORLD_PROBE_SET_RES) };
    let submit: unsafe extern "win64" fn(*mut u8, u64, u64, u64) -> i32 =
        unsafe { std::mem::transmute(b + RVA_WORLD_PROBE_SUBMIT) };

    unsafe {
        // Exact `phIntersection` sentinel init verified at `0x144B9C0A7..0x144B9C0C0`:
        // `[hit+0x00..0x20] = 0`, `[hit+0x20] = 0xFFFFFFFF_00000000`, `[hit+0x28] = 0xFFFF`.
        std::ptr::write_unaligned(
            hit.0.as_mut_ptr().add(0x20) as *mut u64,
            0xFFFF_FFFF_0000_0000u64,
        );
        std::ptr::write_unaligned(hit.0.as_mut_ptr().add(0x28) as *mut u16, 0xFFFFu16);

        ctor(desc.0.as_mut_ptr());
        let probe = get_probe(desc.0.as_mut_ptr());
        set_se(probe, &s4, &e4);
        set_res(probe, hit.0.as_mut_ptr(), 1, 0);
        let hits = submit(
            desc.0.as_mut_ptr(),
            include_flags,
            WORLD_PROBE_TYPE_FLAGS,
            0,
        );
        if hits == 0 {
            return None;
        }
        let hx = std::ptr::read_unaligned(hit.0.as_ptr() as *const f32);
        let hy = std::ptr::read_unaligned(hit.0.as_ptr().add(4) as *const f32);
        let hz = std::ptr::read_unaligned(hit.0.as_ptr().add(8) as *const f32);
        if hx.is_finite() && hy.is_finite() && hz.is_finite() {
            Some(Vec3::new(hx, hy, hz))
        } else {
            None
        }
    }
}

/// Probes vertically downward from `(x, y, ref_standing_z + 0.30)` to `ref_standing_z - 1.75`
/// against the game's physical floor & furniture surfaces (`0x2084`, fallback `0x4`) to find the
/// exact physical surface Z underneath the actors (floor, deck, bed mattress, couch cushion).
pub fn probe_surface_z(x: f32, y: f32, ref_standing_z: f32) -> Option<f32> {
    let start = Vec3::new(x, y, ref_standing_z + 0.30);
    let end = Vec3::new(x, y, ref_standing_z - 1.75);
    let hit = probe_world_ray(start, end, WORLD_PROBE_FLAGS_MAP_AND_PROPS)
        .or_else(|| probe_world_ray(start, end, WORLD_PROBE_FLAGS_MAP))?;
    // Sanity window: standing ped center is ~0.95 m above floor, so any real floor/bed surface
    // under the ped lies within `[ref_standing_z - 1.65, ref_standing_z + 0.25]`.
    if hit.z >= ref_standing_z - 1.65 && hit.z <= ref_standing_z + 0.25 {
        Some(hit.z)
    } else {
        None
    }
}

/// Calls native `GetInteriorAtCoords(const Vec4*) -> i32` (`0x14196E550`).
/// Returns `0` when exterior/unloaded or a positive `CInteriorProxy` handle when inside an interior.
pub fn get_interior_at_coords(pos: Vec3) -> i32 {
    let b = base();
    if b == 0 || !pos.x.is_finite() || !pos.y.is_finite() || !pos.z.is_finite() {
        return 0;
    }
    #[repr(C, align(16))]
    struct AlignedVec4([f32; 4]);
    let f: unsafe extern "win64" fn(*const AlignedVec4) -> i32 =
        unsafe { std::mem::transmute(b + RVA_GET_INTERIOR_AT_COORDS) };
    let v = AlignedVec4([pos.x, pos.y, pos.z, 0.0]);
    unsafe { f(&v) }
}

/// Resolves a live `CInteriorProxy*` from its handle via `CInteriorProxy::sm_Pool` (`0x09E5_76C8`).
pub fn interior_proxy_from_handle(handle: i32) -> Option<usize> {
    if handle <= 0 {
        return None;
    }
    let b = base();
    if b == 0 {
        return None;
    }
    unsafe {
        let pool = rd::<usize>(b + RVA_INTERIOR_PROXY_POOL)?;
        if !is_valid_ptr(pool) {
            return None;
        }
        let storage = rd::<usize>(pool)?;
        let stride = rd::<u32>(pool + 0x08)? as usize;
        let count = rd::<u32>(pool + 0x0C)? as usize;
        let flags_ptr = rd::<usize>(pool + 0x28)?;
        let live_mask = rd::<u32>(pool + 0x30)?;
        let idx = ((handle as u32) >> 8) as usize;
        if idx >= count || !is_valid_ptr(storage) || !is_valid_ptr(flags_ptr) {
            return None;
        }
        let fl = rd::<u32>(flags_ptr + idx * 4)?;
        if (!fl & live_mask) != 0 {
            return None;
        }
        let gen_bits = ((handle as u32) << 24) ^ fl;
        if (gen_bits & 0x7F00_0000) != 0 {
            return None;
        }
        Some(storage + idx * stride)
    }
}

/// Reads `(arch_key, bbox_min, bbox_max)` from a live `CInteriorProxy` handle.
pub fn interior_proxy_info(handle: i32) -> Option<(u64, Vec3, Vec3)> {
    let proxy = interior_proxy_from_handle(handle)?;
    unsafe {
        let arch_key = rd::<u64>(proxy + PROXY_ARCH_KEY_OFF)?;
        let bmin = rd::<[f32; 3]>(proxy + PROXY_BBOX_MIN_OFF)?;
        let bmax = rd::<[f32; 3]>(proxy + PROXY_BBOX_MAX_OFF)?;
        if bmin.iter().all(|v| v.is_finite()) && bmax.iter().all(|v| v.is_finite()) {
            Some((
                arch_key,
                Vec3::new(bmin[0], bmin[1], bmin[2]),
                Vec3::new(bmax[0], bmax[1], bmax[2]),
            ))
        } else {
            None
        }
    }
}

/// Probes vertically downward at `(x, y)` from `ref_z + 0.50` down to `ref_z - 2.20` against static
/// world/interior geometry (`WORLD_PROBE_FLAGS_MAP`) and returns a safe standing ped position
/// `(x, y, floor_z + 0.95)` only if solid floor exists on the same floor (`[ref_z - 1.80, ref_z + 0.35]`)
/// and there is no solid ceiling/wall blocking the ped torso at `floor_z + 0.40 .. floor_z + 1.65`.
pub fn probe_floor_stand_pos(x: f32, y: f32, ref_z: f32) -> Option<Vec3> {
    probe_clear_floor(x, y, ref_z).map(|floor| Vec3::new(x, y, floor.z + 0.95))
}

pub(crate) fn probe_clear_floor(x: f32, y: f32, ref_z: f32) -> Option<Vec3> {
    let hit = probe_world_ray(
        Vec3::new(x, y, ref_z + 0.50),
        Vec3::new(x, y, ref_z - 2.20),
        WORLD_PROBE_FLAGS_MAP,
    )?;
    if hit.z < ref_z - 1.80 || hit.z > ref_z + 0.35 {
        return None;
    }
    // Verify clear torso/headroom above the floor against map AND furniture/props so we never
    // spawn a companion overlapping a bed, couch, table, pillar, or low ceiling.
    let headroom_blocked = probe_world_ray(
        Vec3::new(x, y, hit.z + 0.35),
        Vec3::new(x, y, hit.z + 1.65),
        WORLD_PROBE_FLAGS_MAP_AND_PROPS,
    )
    .is_some();
    if headroom_blocked {
        return None;
    }
    Some(hit)
}

/// Scans `CDoorSystemData::sm_Pool` (`0x07C2_2DF0`) for real live doors on the same floor as
/// `origin` (`|door.z - origin.z| <= max_dz`, horizontal distance `<= max_xy`).
/// Returns `(door_pos, door_fwd, is_locked)` sorted by 2D distance ascending.
pub fn scan_same_floor_doors(origin: Vec3, max_xy: f32, max_dz: f32) -> Vec<(Vec3, Vec3, bool)> {
    let mut out = Vec::new();
    let b = base();
    if b == 0 || !origin.x.is_finite() || !origin.y.is_finite() || !origin.z.is_finite() {
        return out;
    }
    let get_door_ent: unsafe extern "win64" fn(u32) -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_DOOR_ENTITY) };
    unsafe {
        let Some(pool) = rd::<usize>(b + RVA_DOOR_SYSTEM_POOL) else {
            return out;
        };
        if !is_valid_ptr(pool) {
            return out;
        }
        let Some(storage) = rd::<usize>(pool) else {
            return out;
        };
        let Some(stride) = rd::<u32>(pool + 0x08).map(|s| s as usize) else {
            return out;
        };
        let Some(count) = rd::<u32>(pool + 0x0C).map(|c| (c as usize).min(16384)) else {
            return out;
        };
        let Some(flags_ptr) = rd::<usize>(pool + 0x28) else {
            return out;
        };
        let Some(live_mask) = rd::<u32>(pool + 0x30) else {
            return out;
        };
        if !is_valid_ptr(storage) || !is_valid_ptr(flags_ptr) || stride < 0x40 {
            return out;
        }
        for i in 0..count {
            let Some(fl) = rd::<u32>(flags_ptr + i * 4) else {
                continue;
            };
            if (!fl & live_mask) != 0 {
                continue;
            }
            let door_data = storage + i * stride;
            let Some(ent_id) = rd::<u32>(door_data + DOOR_ENTITY_ID_OFF) else {
                continue;
            };
            if ent_id == 0x1_FFFF {
                continue;
            }
            let ent = get_door_ent(ent_id);
            if !is_valid_ptr(ent) {
                continue;
            }
            let Some(dpos) = entity_world_pos(ent) else {
                continue;
            };
            if (dpos.z - origin.z).abs() > max_dz || dpos.dist_2d(origin) > max_xy {
                continue;
            }
            let fwd_raw = rd::<[f32; 3]>(ent + ENT_FWD_OFF).unwrap_or([0.0, 1.0, 0.0]);
            let fwd = Vec3::new(fwd_raw[0], fwd_raw[1], 0.0).normalize();
            let flags = rd::<u32>(door_data + DOOR_FLAGS_OFF).unwrap_or(0);
            let locked = (flags & DOOR_LOCK_MASK) != 0;
            out.push((dpos, fwd, locked));
        }
    }
    out.sort_by(|a, b| a.0.dist_2d(origin).total_cmp(&b.0.dist_2d(origin)));
    out
}

/// Refines a candidate scene anchor `(pos, yaw)` against the game's real physics world boundaries:
/// 1. Snaps vertical anchor height cleanly to `surface_z + 0.96` (measured by downward `WorldProbe`)
///    so actors never sink below decks/floors when a partner is still on stairs.
/// 2. Casts 8 radial horizontal probes at knee (`+0.35 m`) and waist (`+0.78 m`) heights against
///    walls and furniture (`0x2084`), gently pushing the anchor away from any nearby obstacle
///    (up to `0.65 m`, re-verified with a clear path + solid floor check so we never push off a deck
///    or through a wall).
pub fn adjust_anchor_for_boundaries(pos: Vec3, yaw: f32) -> Vec3 {
    const STANDING_CENTER_ABOVE_FLOOR: f32 = 0.96;
    const PROBE_RADIUS: f32 = 0.85;
    const MAX_PUSH_M: f32 = 0.65;

    let Some(surface_z) = probe_surface_z(pos.x, pos.y, pos.z) else {
        return pos;
    };
    let mut best_x = pos.x;
    let mut best_y = pos.y;
    let mut best_surface_z = surface_z;

    let mut push_x = 0.0f32;
    let mut push_y = 0.0f32;
    let mut hit_count = 0u32;
    for k in 0..8 {
        let ang = yaw + (k as f32) * (std::f32::consts::FRAC_PI_4);
        let dx = ang.cos();
        let dy = ang.sin();
        let mut closest = PROBE_RADIUS;
        for &h in &[0.35f32, 0.78f32] {
            let s = Vec3::new(pos.x, pos.y, surface_z + h);
            let e = Vec3::new(
                pos.x + dx * PROBE_RADIUS,
                pos.y + dy * PROBE_RADIUS,
                surface_z + h,
            );
            if let Some(hit) = probe_world_ray(s, e, WORLD_PROBE_FLAGS_MAP_AND_PROPS) {
                let d = ((hit.x - pos.x).powi(2) + (hit.y - pos.y).powi(2)).sqrt();
                if d < closest {
                    closest = d;
                }
            }
        }
        if closest < PROBE_RADIUS {
            hit_count += 1;
            let pen = PROBE_RADIUS - closest;
            push_x -= dx * pen;
            push_y -= dy * pen;
        }
    }

    let push_len = (push_x * push_x + push_y * push_y).sqrt();
    if push_len > 0.04 {
        let scale = push_len.min(MAX_PUSH_M) / push_len;
        let cand_x = pos.x + push_x * scale;
        let cand_y = pos.y + push_y * scale;
        // Verify clear path to candidate AND solid same-level floor underneath candidate.
        let path_clear = probe_world_ray(
            Vec3::new(pos.x, pos.y, surface_z + 0.55),
            Vec3::new(cand_x, cand_y, surface_z + 0.55),
            WORLD_PROBE_FLAGS_MAP_AND_PROPS,
        )
        .is_none();
        if path_clear {
            if let Some(cand_surf) = probe_surface_z(cand_x, cand_y, pos.z) {
                if (cand_surf - surface_z).abs() <= 0.35 {
                    best_x = cand_x;
                    best_y = cand_y;
                    best_surface_z = cand_surf;
                }
            }
        }
    }

    let out = Vec3::new(best_x, best_y, best_surface_z + STANDING_CENTER_ABOVE_FLOOR);
    tracing::info!(
        "intimacy[boundary]: in=({:.2},{:.2},{:.2}) surface_z={:.2}->{:.2} hits={hit_count} shift=({:+.2},{:+.2}) -> anchor=({:.2},{:.2},{:.2})",
        pos.x,
        pos.y,
        pos.z,
        surface_z,
        best_surface_z,
        best_x - pos.x,
        best_y - pos.y,
        out.x,
        out.y,
        out.z,
    );
    out
}

/// Enables or disables `ped`'s collision capsule (`SET_ENTITY_COLLISION` direct `0x1420833E0`).
pub unsafe fn set_entity_collision_locked(ped: usize, enable: bool) {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return;
    }
    let f: unsafe extern "system" fn(usize, u8, u8, u8) =
        unsafe { std::mem::transmute(b + RVA_SET_ENTITY_COLLISION) };
    unsafe { f(ped, u8::from(enable), 0, 1) };
}

/// Hides or restores a live `CObject*` (and any attached children such as a hinged box lid)
/// using the game's real `CEntity::SetIsVisibleForModule` (`0x140B19CC0`, module bit 15).
/// Caller holds `RVA_NATIVES_LOCK`.
pub unsafe fn set_object_visible_locked(obj: usize, visible: bool) {
    let b = base();
    if b == 0 || !is_object_live(obj) {
        return;
    }
    const INTIMACY_VIS_MODULE_BIT: u32 = 15;
    let f: unsafe extern "system" fn(usize, u32, u8, u8) =
        unsafe { std::mem::transmute(b + RVA_SET_ENTITY_VISIBLE_MODULE) };
    unsafe { f(obj, INTIMACY_VIS_MODULE_BIT, u8::from(visible), 1) };
}

/// Hides or restores a live `CPed*` via the same verified `CEntity::SetIsVisibleForModule`
/// (`0x140B19CC0`, module bit 15) used for objects. Caller holds `RVA_NATIVES_LOCK`.
pub unsafe fn set_ped_visible_locked(ped: usize, visible: bool) {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return;
    }
    const INTIMACY_VIS_MODULE_BIT: u32 = 15;
    let f: unsafe extern "system" fn(usize, u32, u8, u8) =
        unsafe { std::mem::transmute(b + RVA_SET_ENTITY_VISIBLE_MODULE) };
    unsafe { f(ped, INTIMACY_VIS_MODULE_BIT, u8::from(visible), 1) };
}

/// Teleports `ped`'s physics & world transform cleanly to `(pos, yaw_rad)` (`SET_ENTITY_COORDS` `0x141B74350`).
/// Passes `arg4 = 1` (`keepTasks`: skips `0x141C97B40` / `CLEAR_PED_TASKS`, preventing task-tree teardown
/// races & preserving Mandy's Pipework `CAnimScene` task) and `arg5 = 1` (`keepAttached`: skips `0x1453ECC10`).
pub unsafe fn set_entity_coords_locked(ped: usize, pos: Vec3, yaw_rad: f32) {
    let b = base();
    if b == 0 {
        return;
    }
    let Some(r) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return;
    };
    #[repr(C, align(16))]
    struct Coords4([f32; 4]);
    let coords = Coords4([pos.x, pos.y, pos.z, 0.0]);
    let f: unsafe extern "system" fn(*const EntityRef16, *const Coords4, f32, u8, u8, f32) =
        unsafe { std::mem::transmute(b + RVA_SET_ENTITY_COORDS) };
    unsafe { f(&r, &coords, yaw_rad, 1, 1, 0.0) };
}

/// Fades the screen smoothly to solid black (`camInterface::FadeOut`, `0x143DDC280`).
/// Pass `hold_black = true` so the screen remains black until `cam_fade_in_locked` is called.
/// Must be called on the script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn cam_fade_out_locked(duration_ms: u32, hold_black: bool) {
    let b = base();
    if b == 0 {
        return;
    }
    let f: unsafe extern "system" fn(u32, u8) =
        unsafe { std::mem::transmute(b + RVA_CAM_FADE_OUT) };
    unsafe { f(duration_ms, u8::from(hold_black)) };
}

/// Fades the screen smoothly back in from black (`camInterface::FadeIn`, `0x145B6DA90`).
/// Must be called on the script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn cam_fade_in_locked(duration_ms: u32) {
    let b = base();
    if b == 0 {
        return;
    }
    let f: unsafe extern "system" fn(u32) = unsafe { std::mem::transmute(b + RVA_CAM_FADE_IN) };
    unsafe { f(duration_ms) };
}

/// Returns `true` when the screen has finished fading out to solid black (`camInterface::IsFadedOut`, `0x144F862F0`).
/// Must be called on the script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn cam_is_faded_out_locked() -> bool {
    let b = base();
    if b == 0 {
        return false;
    }
    let f: unsafe extern "system" fn() -> u8 =
        unsafe { std::mem::transmute(b + RVA_CAM_IS_FADED_OUT) };
    unsafe { f() != 0 }
}

/// Returns `true` when the player is intentionally in First Person view (either native mode `2`
/// or the 4th-slot `first-person` mod view `[ctl + 0xD9] == 1`).
pub fn is_first_person_view_active() -> bool {
    let b = base();
    if b == 0 {
        return false;
    }
    let f: unsafe extern "system" fn() -> usize =
        unsafe { std::mem::transmute(b + RVA_TRY_GET_VIEW_MODE_CTL) };
    let ctl = unsafe { f() };
    if !is_valid_ptr(ctl) {
        return false;
    }
    let mode = unsafe { rd::<u32>(ctl + 0x98) }.unwrap_or(0);
    let slot4 = unsafe { rd::<u8>(ctl + 0xD9) }.unwrap_or(0);
    mode == 2 || slot4 == 1
}

#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct AlignedCamVec4([f32; 4]);

/// Reads the live gameplay camera's `(world_pos, forward, fov_deg)` from `g_camGameplayDirector + 0x180`.
pub fn gameplay_cam_frame() -> Option<(Vec3, Vec3, f32)> {
    let b = base();
    if b == 0 {
        return None;
    }
    let dir = unsafe { rd::<usize>(b + RVA_CAM_GAMEPLAY_DIRECTOR) }?;
    if !is_valid_ptr(dir) {
        return None;
    }
    let frame = dir + 0x180;
    let raw_pos = unsafe { rd::<[u32; 4]>(frame + 0x30) }?;
    let raw_fwd = unsafe { rd::<[f32; 3]>(frame + 0x10) }?;
    let fov = unsafe { rd::<f32>(frame + 0x50) }?;
    let pos = crate::util::math::unpack_world_pos(raw_pos);
    let fwd = Vec3::new(raw_fwd[0], raw_fwd[1], raw_fwd[2]);
    if !pos.x.is_finite()
        || !pos.y.is_finite()
        || !pos.z.is_finite()
        || !fwd.x.is_finite()
        || !fwd.y.is_finite()
        || !fwd.z.is_finite()
        || !fov.is_finite()
    {
        return None;
    }
    Some((pos, fwd, fov))
}

/// Returns `true` if script camera handle `cam_id` still exists (`0x143CE3B70`).
pub unsafe fn script_cam_exists_locked(cam_id: i32) -> bool {
    if cam_id < 0 {
        return false;
    }
    let b = base();
    if b == 0 {
        return false;
    }
    let f: extern "win64" fn(i32) -> u8 = unsafe { std::mem::transmute(b + RVA_DOES_CAM_EXIST) };
    f(cam_id) != 0
}

/// Creates a native `DEFAULT_SCRIPTED_CAMERA` (`0x0192_86A9`) owned by `camScriptDirector`.
pub unsafe fn script_cam_create_locked() -> i32 {
    let b = base();
    if b == 0 {
        return -1;
    }
    let get_dir: extern "win64" fn() -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_SCRIPT_DIRECTOR) };
    let dir = get_dir();
    if !is_valid_ptr(dir) {
        return -1;
    }
    let create_fn: extern "win64" fn(usize, u32) -> i32 =
        unsafe { std::mem::transmute(b + RVA_CAM_CREATE) };
    let id = create_fn(dir, CAM_META_DEFAULT_SCRIPTED);
    if id >= 0 && unsafe { script_cam_exists_locked(id) } {
        id
    } else {
        -1
    }
}

/// Updates a native `DEFAULT_SCRIPTED_CAMERA`'s position, look-at coordinate, FOV, and near clip.
pub unsafe fn script_cam_configure_locked(
    cam_id: i32,
    pos: Vec3,
    look_at: Vec3,
    fov_deg: f32,
    near_clip: f32,
) {
    let b = base();
    if b == 0 || cam_id < 0 {
        return;
    }
    let p = AlignedCamVec4([pos.x, pos.y, pos.z, 0.0]);
    let l = AlignedCamVec4([look_at.x, look_at.y, look_at.z, 0.0]);
    let set_coord: extern "win64" fn(i32, *const AlignedCamVec4, u8) =
        unsafe { std::mem::transmute(b + RVA_SET_CAM_COORD) };
    let set_fov: extern "win64" fn(i32, f32) = unsafe { std::mem::transmute(b + RVA_SET_CAM_FOV) };
    let set_near: extern "win64" fn(i32, f32) =
        unsafe { std::mem::transmute(b + RVA_SET_CAM_NEAR_CLIP) };
    let point_at: extern "win64" fn(i32, *const AlignedCamVec4) =
        unsafe { std::mem::transmute(b + RVA_POINT_CAM_AT_COORD) };
    set_coord(cam_id, &p, 1);
    set_fov(cam_id, fov_deg);
    set_near(cam_id, near_clip);
    point_at(cam_id, &l);
}

/// Activates or deactivates a native `camScriptedCamera` (`SET_CAM_ACTIVE`, `0x143CDEA40`).
pub unsafe fn script_cam_set_active_locked(cam_id: i32, active: bool) {
    let b = base();
    if b == 0 || cam_id < 0 {
        return;
    }
    let f: extern "win64" fn(i32, u8) = unsafe { std::mem::transmute(b + RVA_SET_CAM_ACTIVE) };
    f(cam_id, u8::from(active));
}

/// Hands rendering to or from `camScriptDirector` (`RENDER_SCRIPT_CAMS`, `0x145B7EB50`).
pub unsafe fn script_cam_render_locked(render: bool, ease: bool, ease_time_ms: i32) {
    let b = base();
    if b == 0 {
        return;
    }
    let f: extern "win64" fn(u8, u8, i32, u8, u8, i32) =
        unsafe { std::mem::transmute(b + RVA_RENDER_SCRIPT_CAMS) };
    f(u8::from(render), u8::from(ease), ease_time_ms, 1, 0, 0);
}

/// Destroys a native `camScriptedCamera` owned by `camScriptDirector` (`0x145A73450`).
pub unsafe fn script_cam_destroy_locked(cam_id: i32) {
    if cam_id < 0 || !unsafe { script_cam_exists_locked(cam_id) } {
        return;
    }
    let b = base();
    if b == 0 {
        return;
    }
    let get_dir: extern "win64" fn() -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_SCRIPT_DIRECTOR) };
    let dir = get_dir();
    if !is_valid_ptr(dir) {
        return;
    }
    let deact: extern "win64" fn(usize, i32) =
        unsafe { std::mem::transmute(b + RVA_CAM_DEACTIVATE) };
    deact(dir, cam_id);
}

/// Returns `CProgressionMgr*` via `GetMissionProgressionMgr()` (`0x140203E00`) once the game world
/// (`local_player_ped`) and progression root singleton (`[b + 0x0A92_2F98]`) are both live.
pub fn get_progression_mgr() -> Option<usize> {
    let b = base();
    if b == 0 || local_player_ped().is_none() {
        return None;
    }
    let root = unsafe { rd::<usize>(b + RVA_PROGRESSION_ROOT_PTR)? };
    if !is_valid_ptr(root) {
        return None;
    }
    let f: unsafe extern "win64" fn() -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_PROGRESSION_MGR) };
    let mgr = unsafe { f() };
    is_valid_ptr(mgr).then_some(mgr)
}

/// Returns true if Pipework (`COM_KBOS_NEIGHB`, `0xC851_3199`) has been completed in the active savegame,
/// queried directly through the game's native `uiUnlockEvaluatorMission::Evaluate(0, 0xC851_3199)` (`0x14238E4C0`).
pub fn is_pipework_completed() -> bool {
    let b = base();
    if b == 0 || get_progression_mgr().is_none() {
        return false;
    }
    let eval: unsafe extern "win64" fn(usize, u32) -> u8 =
        unsafe { std::mem::transmute(b + RVA_MISSION_UNLOCK_EVAL) };
    unsafe { eval(0, MISSION_HASH_PIPEWORK) != 0 }
}

/// Returns true if a story mission is currently active.
/// PROBE BUILD: temporarily returns `false` while `probe_mission_candidates()` logs live free-roam
/// vs mission values (`[CProgressionMgr + 0x64/+0x68]` were proven to hold chapter/flow hashes
/// `0x5b5eeffe`/`0x25350e5c` in free-roam, NOT active mission hashes).
pub fn is_on_mission() -> bool {
    false
}

/// Read-only check whether the game's native `cellphone` `UIApp` (`0xC44A_10D7`) is currently active.
/// Verified against `IsUIAppActive` (`0x14006E5D0` -> `0x14555BDF0` -> `0x145229600`):
/// `add rcx, 0x18; movzx ecx, byte [rcx + 0x22]; cmp cl, 2; sete al` -> `byte [app + 0x3A] == 2`.
pub fn is_cellphone_active() -> bool {
    let b = base();
    if b == 0 {
        return false;
    }
    let Some(mgr) = (unsafe { rd::<usize>(b + RVA_UIAPP_MGR_PTR) }).filter(|&p| is_valid_ptr(p))
    else {
        return false;
    };
    let Some(entries) = (unsafe { rd::<usize>(mgr + 0x20) }).filter(|&p| is_valid_ptr(p)) else {
        return false;
    };
    let count = unsafe { rd::<u16>(mgr + 0x28).unwrap_or(0) }.min(64) as usize;
    for i in 0..count {
        if unsafe { rd::<u32>(entries + i * 16) } == Some(CELLPHONE_APP_HASH) {
            if let Some(app) =
                (unsafe { rd::<usize>(entries + i * 16 + 8) }).filter(|&p| is_valid_ptr(p))
            {
                return unsafe { rd::<u8>(app + 0x3A) } == Some(2);
            }
        }
    }
    false
}

/// Queues a native `cellphone` UIApp state transition (`UIAPPS::REQUEST_UIAPP_TRANSITION_BY_HASH`, `0x1444D0A50`).
pub fn request_cellphone_transition(trans_hash: u32) -> bool {
    let b = base();
    if b == 0 {
        return false;
    }
    let f: unsafe extern "win64" fn(u32, u32) -> u8 =
        unsafe { std::mem::transmute(b + RVA_REQUEST_UIAPP_TRANSITION) };
    unsafe { f(CELLPHONE_APP_HASH, trans_hash) != 0 }
}

/// Plays the game's authentic smartphone SMS chime (`Text_Alert` on `Phone_SoundSet_Default`) via
/// `PlaySoundFrontend` (`0x1443DD870`).
pub fn play_text_alert_sound() {
    let b = base();
    if b == 0 {
        return;
    }
    unsafe {
        let hash32: unsafe extern "win64" fn(u32, *const i8) -> u32 =
            std::mem::transmute(b + RVA_HASH32_NS);
        let play: unsafe extern "win64" fn(u32, *const i8, u32) =
            std::mem::transmute(b + RVA_PLAY_SOUND_FRONTEND);
        let sound_hash = hash32(0, c"Text_Alert".as_ptr());
        play(sound_hash, c"Phone_SoundSet_Default".as_ptr(), 0);
    }
}

// ============================================================================
// Milestone 3 Engine Helpers (Model Streaming, World Ped Spawn/Destroy,
// Ped Alive/Vehicle Queries, Native AI Tasks, Native Blips & GPS Route)
// ============================================================================

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct AlignedVec4(pub [f32; 4]);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Mat34V {
    pub right: [f32; 4],
    pub fwd: [f32; 4],
    pub up: [f32; 4],
    pub pos: [f32; 4],
}

impl Mat34V {
    /// Builds a clean upright the Xbox title world matrix (`+Y` forward at `yaw = 0`, matching `entity_yaw` / `atan2(-fwd.x, fwd.y)`).
    pub fn from_pos_yaw(pos: Vec3, yaw: f32) -> Self {
        let s = yaw.sin();
        let c = yaw.cos();
        Self {
            right: [c, s, 0.0, 0.0],
            fwd: [-s, c, 0.0, 0.0],
            up: [0.0, 0.0, 1.0, 0.0],
            pos: [pos.x, pos.y, pos.z, 0.0],
        }
    }
}

/// Pinned 2-stage TLS-free streaming handle for a single ped model (e.g. `MANDY_MODEL_KEY`).
#[repr(C, align(16))]
pub struct PinnedPedModelReq {
    ityp_req: [u8; 0x20],
    stage1_issued: bool,
    drawable_req: u32,
    drawable_issued: bool,
}

impl PinnedPedModelReq {
    pub fn new_boxed() -> Box<Self> {
        let mut b = Box::new(Self {
            ityp_req: [0u8; 0x20],
            stage1_issued: false,
            drawable_req: 0,
            drawable_issued: false,
        });
        unsafe {
            std::ptr::write_unaligned(b.ityp_req.as_mut_ptr().add(0x08) as *mut u16, 1u16);
        }
        b
    }

    /// Advances Stage 1 (`CModelRequest::Request`) -> Stage 2 (`strModelRequest::Request`, `flags=0x16`)
    /// and returns `Some(model_idx)` once `CModelInfo::HasLoaded(model_idx)` reports the ped model is ready in VRAM.
    pub unsafe fn poll_ready_locked(&mut self, mm64: u64) -> Option<u32> {
        let b = base();
        if b == 0 || mm64 == 0 {
            return None;
        }
        if !self.stage1_issued {
            let req_fn: unsafe extern "win64" fn(*mut u8, u64) -> u8 =
                unsafe { std::mem::transmute(b + RVA_MODEL_REQ_REQUEST) };
            let ok = unsafe { req_fn(self.ityp_req.as_mut_ptr(), mm64) != 0 };
            self.stage1_issued = true;
            tracing::info!("intimacy[stream]: Stage1 CModelRequest(mm64={mm64:#018x}) -> ok={ok}");
        }
        let (model_idx, _mi) = lookup_model(mm64)?;
        if !self.drawable_issued {
            let is_req_fn: unsafe extern "win64" fn(*const u32) -> u8 =
                unsafe { std::mem::transmute(b + RVA_STR_REQ_HAS_LOADED) };
            if unsafe { is_req_fn(&self.drawable_req) } == 0 {
                let zero_u32: u32 = 0;
                let zero_u128: [u8; 16] = [0u8; 16];
                let str_req_fn: unsafe extern "win64" fn(
                    *mut u32,
                    *const u32,
                    usize,
                    *const u32,
                    u8,
                    u8,
                    u8,
                    *const [u8; 16],
                ) = unsafe { std::mem::transmute(b + RVA_STR_REQ_MODEL) };
                unsafe {
                    str_req_fn(
                        &mut self.drawable_req,
                        &model_idx,
                        b + RVA_STR_REQ_TAG,
                        &zero_u32,
                        0x16,
                        1,
                        0,
                        &zero_u128,
                    );
                }
            }
            self.drawable_issued = true;
            tracing::info!(
                "intimacy[stream]: Stage2 StrReqModel(mm64={mm64:#018x}, idx={model_idx}) -> handle={:#06x}",
                self.drawable_req
            );
        }
        let has_loaded: unsafe extern "win64" fn(u32) -> u8 =
            unsafe { std::mem::transmute(b + RVA_MODEL_HAS_LOADED) };
        if unsafe { has_loaded(model_idx) } != 0 {
            Some(model_idx)
        } else {
            None
        }
    }

    /// Cleanly releases both Stage 2 and Stage 1 streaming refs (safe to call even if never issued).
    pub unsafe fn release_locked(&mut self) {
        let b = base();
        if b == 0 {
            return;
        }
        if self.drawable_issued {
            let rel2: unsafe extern "win64" fn(*mut u32) =
                unsafe { std::mem::transmute(b + RVA_STR_REQ_RELEASE) };
            unsafe { rel2(&mut self.drawable_req) };
            self.drawable_req = 0;
            self.drawable_issued = false;
        }
        if self.stage1_issued {
            let rel1: unsafe extern "win64" fn(*mut u8) =
                unsafe { std::mem::transmute(b + RVA_MODEL_REQ_RELEASE) };
            unsafe { rel1(self.ityp_req.as_mut_ptr()) };
            self.ityp_req = [0u8; 0x20];
            unsafe {
                std::ptr::write_unaligned(self.ityp_req.as_mut_ptr().add(0x08) as *mut u16, 1u16);
            }
            self.stage1_issued = false;
        }
    }
}

/// Scans `model_idx`'s native look table (`0x145B56120` -> `0x141D6FCE0`) for the look entry whose
/// `outfit_store_id` (`+0x04`) or `look_id` (`+0x00`) matches `want_outfit_id` (scanning up to 512
/// entries so large stage-dancer pools such as Malena's 168-outfit pool are covered completely),
/// and builds its exact 12-byte `CPedCreateParams` look descriptor via `RVA_DEFAULT_LOOK` (`0x145B56080`).
pub fn find_model_look_by_outfit(model_idx: u32, want_outfit_id: u32) -> Option<[u8; 12]> {
    let b = base();
    if b == 0 || (model_idx & NO_MODEL) == NO_MODEL {
        return None;
    }
    let get_entry: unsafe extern "win64" fn(u32, u32) -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_MODEL_LOOK_ENTRY) };

    let mut found_idx: Option<u32> = None;
    let mut total_entries = 0u32;
    let mut summary = String::new();
    for idx in 0..512u32 {
        let entry = unsafe { get_entry(model_idx, idx) };
        if !is_valid_ptr(entry) {
            break;
        }
        total_entries += 1;
        let look_id = unsafe { rd::<u32>(entry) }.unwrap_or(0);
        let outfit_id = unsafe { rd::<u32>(entry + 4) }.unwrap_or(0);
        if idx < 12 {
            if !summary.is_empty() {
                summary.push_str(", ");
            }
            summary.push_str(&format!(
                "#{idx}:look={look_id:#010x}/outfit={outfit_id:#010x}"
            ));
        }
        if (outfit_id == want_outfit_id || look_id == want_outfit_id) && found_idx.is_none() {
            found_idx = Some(idx);
        }
    }
    tracing::info!(
        "intimacy[look]: model_idx={model_idx} want_outfit={want_outfit_id:#010x} matched={found_idx:?} total={total_entries} sample=[{summary}]"
    );
    let idx = found_idx?;
    default_model_look(model_idx, idx)
}

/// Builds the 12-byte `CPedCreateParams` look descriptor for `look_idx` on `model_idx` via
/// `RVA_DEFAULT_LOOK` (`0x145B56080`), returning `None` if the look ID is zero.
pub fn default_model_look(model_idx: u32, look_idx: u32) -> Option<[u8; 12]> {
    let b = base();
    if b == 0 || (model_idx & NO_MODEL) == NO_MODEL {
        return None;
    }
    let build_look: unsafe extern "win64" fn(*mut u8, u32, u32) =
        unsafe { std::mem::transmute(b + RVA_DEFAULT_LOOK) };
    let mut buf = [0u8; 16];
    unsafe { build_look(buf.as_mut_ptr(), model_idx, look_idx) };
    let mut out = [0u8; 12];
    out.copy_from_slice(&buf[..12]);
    let out_id = u32::from_le_bytes([out[0], out[1], out[2], out[3]]);
    (out_id != 0).then_some(out)
}

/// Checks whether a 12-byte look descriptor is already resident in VRAM (`HasLookLoaded` `0x14032AC60`).
pub fn has_look_loaded(model_idx: u32, look12: &[u8; 12]) -> bool {
    let b = base();
    if b == 0 || (model_idx & NO_MODEL) == NO_MODEL {
        return false;
    }
    let f: unsafe extern "win64" fn(u32, *const u8, u8) -> u8 =
        unsafe { std::mem::transmute(b + RVA_HAS_LOOK_LOADED) };
    unsafe { f(model_idx, look12.as_ptr(), 0) != 0 }
}

/// Submits one look load using the proven asynchronous flag (`1`) from the streaming-safe
/// main-thread tick (`undress::hook_every_frame_stream` `0x140C4CE10`). Returns the resolved
/// 12-byte look descriptor. `0x22` (ped-factory persistent mode) can wait on the streaming worker
/// from a game-frame callback and deadlock title-main, so it is never used here.
pub fn load_look_on_stream_thread(model_idx: u32, look12: [u8; 12]) -> [u8; 12] {
    let b = base();
    if b == 0 || (model_idx & NO_MODEL) == NO_MODEL {
        return look12;
    }
    let mut look16 = [0u8; 16];
    look16[..12].copy_from_slice(&look12);
    unsafe { submit_load_look_request(b, model_idx, &mut look16, 1) };
    let mut resolved = [0u8; 12];
    resolved.copy_from_slice(&look16[..12]);
    resolved
}

/// Attaches (if absent) the game's native `CEntityPromptNameComponent` (ECS slot `0x6a`) onto `ped` and writes
/// `label_hash` at `+0x20` so lock-on HUD prompts display e.g. `"MANDY"` (`0x2CF6_1041`) instead of `"LOCAL"`.
/// Verified against `0x142FF4F50` -> `0x1430454B0` -> `0x142751110` / `0x141A5CAE0`.
/// Call on the script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn set_ped_prompt_name_hash_locked(ped: usize, label_hash: u32) -> bool {
    let b = base();
    if b == 0 || label_hash == 0 || !is_ped_live(ped) {
        return false;
    }
    let Some(handle) = (unsafe { rd::<u32>(ped + 0x9C) }) else {
        return false;
    };
    let get_comp: unsafe extern "win64" fn(u32) -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_ENTITY_PROMPT_NAME_COMP) };
    let mut comp = unsafe { get_comp(handle) };
    if !is_valid_ptr(comp) {
        let mgr_va = b + RVA_ENTITY_PROMPT_NAME_MGR;
        let mgr_vtable = unsafe { rd::<usize>(mgr_va) }.unwrap_or(0);
        let pool_ptr = unsafe { rd::<usize>(b + RVA_ENTITY_PROMPT_NAME_POOL) }.unwrap_or(0);
        if !is_valid_ptr(mgr_vtable) || !is_valid_ptr(pool_ptr) {
            tracing::warn!(
                "intimacy[name]: CEntityPromptNameComponent pool/mgr not ready (vtable={mgr_vtable:#x}, pool={pool_ptr:#x})"
            );
            return false;
        }
        let add_comp: unsafe extern "win64" fn(usize, usize, u32, usize) -> usize =
            unsafe { std::mem::transmute(b + RVA_ADD_ENTITY_PROMPT_NAME_COMP) };
        comp = unsafe { add_comp(mgr_va, ped, handle, 0) };
        if !is_valid_ptr(comp) {
            comp = unsafe { get_comp(handle) };
        }
    }
    if !is_valid_ptr(comp) {
        tracing::warn!(
            "intimacy[name]: failed to attach CEntityPromptNameComponent on ped={ped:#x} handle={handle:#x}"
        );
        return false;
    }
    unsafe {
        std::ptr::write_unaligned((comp + 0x20) as *mut u32, label_hash);
    }
    tracing::info!(
        "intimacy[name]: set CEntityPromptNameComponent @ {comp:#x} [+0x20]={label_hash:#010x} on ped={ped:#x}"
    );
    true
}

/// Spawns a live world-space `CPed*` via `CPedCreateParams::Init` (`0x1409AC2E0`) ->
/// `CPedFactory::CreatePedDirect` (`0x143B6A750`, `[params+8] = 0x22`, optional explicit 12-byte look descriptor
/// in `[params+0x54..0x60]` or stock default look if `None`) -> `CPed::PostSpawnInit(ped, 0, 0)` (`0x14128AC60`).
/// 100% TLS-free; call on script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn spawn_world_ped_stock_locked(
    model_idx: u32,
    pos: Vec3,
    yaw: f32,
    look12: Option<[u8; 12]>,
) -> Option<usize> {
    let b = base();
    if b == 0
        || (model_idx & NO_MODEL) == NO_MODEL
        || !pos.x.is_finite()
        || !pos.y.is_finite()
        || !pos.z.is_finite()
    {
        return None;
    }
    if let Some(look12) = look12
        && !has_look_loaded(model_idx, &look12)
    {
        tracing::warn!(
            "intimacy[spawn]: refusing unloaded look {:#010x} for model_idx={model_idx}",
            u32::from_le_bytes([look12[0], look12[1], look12[2], look12[3]])
        );
        return None;
    }
    #[repr(C, align(16))]
    struct PedCreateParamsBuf([u8; 0x180]);
    let mut params = PedCreateParamsBuf([0u8; 0x180]);
    let mat = Mat34V::from_pos_yaw(pos, yaw);

    let init_fn: unsafe extern "win64" fn(*mut u8, *const u32, *const Mat34V) =
        unsafe { std::mem::transmute(b + RVA_PED_CREATE_PARAMS_INIT) };
    let create_fn: unsafe extern "win64" fn(*mut u8) -> usize =
        unsafe { std::mem::transmute(b + RVA_PED_CREATE_DIRECT) };
    let post_init: unsafe extern "win64" fn(usize, u32, u32) =
        unsafe { std::mem::transmute(b + RVA_PED_POST_SPAWN_INIT) };

    unsafe {
        init_fn(params.0.as_mut_ptr(), &model_idx, &mat);
        let p = params.0.as_mut_ptr();
        // Exact SP ped params verified at `0x144BF0083..0x144BF00B3` & `0x144C0CC00`,
        // with `byte [params+8] = 0x22` verified at `0x143B6A757` to apply `[params+0x54..0x60]` (or default look if 0).
        std::ptr::write_unaligned(p as *mut u16, 1u16);
        std::ptr::write_unaligned(p.add(0x04) as *mut u32, 7u32);
        if let Some(look12) = look12 {
            *p.add(0x08) = 0x22;
            std::ptr::copy_nonoverlapping(look12.as_ptr(), p.add(0x54), 12);
        } else {
            // Native ped factories use mode 0x06 for the stock model look. This avoids
            // CreatePedDirect's explicit-look 0x22 fallback and therefore never calls LoadLook.
            *p.add(0x08) = 0x06;
        }
        *p.add(0x60) = 0;
        std::ptr::write_unaligned(p.add(0x61) as *mut u32, 0x0101_0101u32);
        *p.add(0x69) = 1;
        *p.add(0x6D) = 1;
        *p.add(0x73) = 1;

        let ped = create_fn(p);
        if !is_valid_ptr(ped) || !is_ped_live(ped) {
            return None;
        }
        post_init(ped, 0, 0);
        Some(ped)
    }
}

/// Lock-free, double-delete-safe `CEntity::QueueDestroy(entity)` (`0x1409EA7E0`). Works on `CPed`, `CVehicle`, `CObject`.
/// Defense-in-depth: refuses to destroy the current `local_player_ped()` under any circumstance.
pub unsafe fn queue_destroy_entity_locked(ent: usize) -> bool {
    let b = base();
    if b == 0 || !is_valid_ptr(ent) || local_player_ped() == Some(ent) {
        return false;
    }
    let orig = crate::people::undress::ORIG_QUEUE_DESTROY_ENTITY
        .load(std::sync::atomic::Ordering::Acquire);
    let target = if orig != 0 {
        orig
    } else {
        b + RVA_QUEUE_DESTROY_ENTITY
    };
    let f: unsafe extern "win64" fn(usize) -> u8 = unsafe { std::mem::transmute(target) };
    unsafe { f(ent) != 0 }
}

/// Read-only, 100% TLS-free check whether `ped` is dead or dying (`0x144E23920`).
pub fn is_ped_dead_or_dying(ped: usize) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return true;
    }
    let Some(ped_ref) = (unsafe { rd::<u32>(ped + ENT_HANDLE_OFF) }) else {
        return true;
    };
    let f: unsafe extern "win64" fn(u32) -> u8 =
        unsafe { std::mem::transmute(b + RVA_IS_PED_DEAD_OR_DYING) };
    unsafe { f(ped_ref) != 0 }
}

/// Read-only, 100% TLS-free lookup of the `CVehicle*` `ped` is currently seated inside (`0x144DD7510`), or `None` if on foot.
pub fn ped_current_vehicle(ped: usize) -> Option<usize> {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return None;
    }
    let ped_ref = unsafe { rd::<u32>(ped + ENT_HANDLE_OFF)? };
    let f: unsafe extern "win64" fn(u32) -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_PED_VEHICLE) };
    let veh = unsafe { f(ped_ref) };
    (is_valid_ptr(veh) && is_vehicle_live(veh)).then_some(veh)
}

/// Converts any live `CEntity*` (`CPed*` or `CVehicle*`) into its 16-byte script `EntityRef16` (`0x1402A6520`, mode = 2).
pub unsafe fn entity_ptr_to_ref16_locked(ent: usize) -> Option<EntityRef16> {
    let b = base();
    if b == 0 || !is_valid_ptr(ent) {
        return None;
    }
    let mut r = EntityRef16::default();
    let f: unsafe extern "system" fn(usize, *mut EntityRef16, u32) =
        unsafe { std::mem::transmute(b + RVA_ENTITY_TO_REF16) };
    unsafe { f(ent, &mut r, 2) };
    (r.0[0] != 0 || r.0[1] != 0).then_some(r)
}

/// 16-byte the Xbox title script `GroupId` handle returned by `PED::GET_PED_GROUP_INDEX` (`0x145E8F3B0`)
/// and accepted by `SET_PED_AS_GROUP_MEMBER`, `SET_GROUP_SEPARATION_RANGE`, `SET_GROUP_FORMATION`,
/// `SET_PED_NEVER_LEAVES_GROUP`, and `IS_PED_IN_GROUP_OF`.
#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupId16(pub [u64; 2]);

impl GroupId16 {
    #[inline]
    pub fn is_valid(&self) -> bool {
        self.0[0] != 0 || self.0[1] != 0
    }
}

/// Resolves `ped`'s native 16-byte `GroupId16` via `PED::GET_PED_GROUP_INDEX` (`0x145E8F3B0`).
/// Called on the player ped (`Jason`), returns his permanent `PLAYER_GROUP` (`[group + 0x1260] == 6`).
/// Must run on script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn get_ped_group_index_locked(ped: usize) -> Option<GroupId16> {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return None;
    }
    let mut gid = GroupId16::default();
    let f: unsafe extern "win64" fn(*mut GroupId16, usize) =
        unsafe { std::mem::transmute(b + RVA_GET_PED_GROUP_INDEX) };
    unsafe { f(&mut gid, ped) };
    gid.is_valid().then_some(gid)
}

/// Sets `CPedGroup->m_fMaxSeparation` (`+0x101C`) via `PED::SET_GROUP_SEPARATION_RANGE` (`0x144BE2E40`).
/// Must be called before `set_ped_as_group_member_locked` if the follower is farther than the default
/// separation range, because `SET_PED_AS_GROUP_MEMBER` checks `IsWithinSeparationRange` (`0x144151920`).
/// Must run on script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn set_group_separation_range_locked(group: &GroupId16, range: f32) -> bool {
    let b = base();
    if b == 0 || !group.is_valid() || !range.is_finite() || range <= 0.0 {
        return false;
    }
    let f: unsafe extern "win64" fn(*const GroupId16, f32) =
        unsafe { std::mem::transmute(b + RVA_SET_GROUP_SEPARATION_RANGE) };
    unsafe { f(group, range) };
    true
}

/// Sets the group's formation enum via `PED::SET_GROUP_FORMATION` (`0x144BE2E90`, `0` = default).
/// Must run on script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn set_group_formation_locked(group: &GroupId16, formation_type: i32) -> bool {
    let b = base();
    if b == 0 || !group.is_valid() {
        return false;
    }
    let f: unsafe extern "win64" fn(*const GroupId16, i32) =
        unsafe { std::mem::transmute(b + RVA_SET_GROUP_FORMATION) };
    unsafe { f(group, formation_type) };
    true
}

/// Adds `ped` as a follower in `group` via `PED::SET_PED_AS_GROUP_MEMBER` (`0x144BE21E0`).
/// Links `ped` into the game's native `CPedGroupIntelligence` (`CTaskFollowLeaderInFormation` + vehicle sync).
/// Must run on script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn set_ped_as_group_member_locked(ped: usize, group: &GroupId16) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || !group.is_valid() {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, *const GroupId16) =
        unsafe { std::mem::transmute(b + RVA_SET_PED_AS_GROUP_MEMBER) };
    unsafe { f(&ped_ref, group) };
    true
}

/// Toggles bit `0x1C` (`PED_CONFIG_FLAG_NeverLeavesGroup`) on `ped` via `PED::SET_PED_NEVER_LEAVES_GROUP` (`0x144BE1A70`).
/// Must run on script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn set_ped_never_leaves_group_locked(
    ped: usize,
    group: &GroupId16,
    toggle: bool,
) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || !group.is_valid() {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, *const GroupId16, u8) =
        unsafe { std::mem::transmute(b + RVA_SET_PED_NEVER_LEAVES_GROUP) };
    unsafe { f(&ped_ref, group, u8::from(toggle)) };
    true
}

/// Checks whether `ped` is currently a member of `group` via `PED::IS_PED_IN_GROUP_OF` (`0x144BE7A90`).
/// `check_leader = false` checks follower membership only; `true` also matches if `ped` is leader.
/// Must run on script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn is_ped_in_group_of_locked(ped: usize, group: &GroupId16, check_leader: bool) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || !group.is_valid() {
        return false;
    }
    let f: unsafe extern "win64" fn(usize, *const GroupId16, u8) -> u8 =
        unsafe { std::mem::transmute(b + RVA_IS_PED_IN_GROUP_OF) };
    unsafe { f(ped, group, u8::from(check_leader)) != 0 }
}

/// Removes `ped` from its current `CPedGroup` via `PED::REMOVE_PED_FROM_GROUP` (`0x144BE5690`).
/// Must run on script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn remove_ped_from_group_locked(ped: usize) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16) =
        unsafe { std::mem::transmute(b + RVA_REMOVE_PED_FROM_GROUP) };
    unsafe { f(&ped_ref) };
    true
}

/// Reads `ped`'s current `CRelationshipGroup` hash via `GET_REL_GROUP` (`0x144FC0450`, `+0x10`).
pub fn ped_relationship_group_hash(ped: usize) -> Option<u32> {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return None;
    }
    let f: unsafe extern "win64" fn(usize) -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_REL_GROUP) };
    let grp = unsafe { f(ped) };
    if !is_valid_ptr(grp) {
        return None;
    }
    unsafe { rd::<u32>(grp + 0x10) }
}

/// Sets `ped`'s current (and optionally default) `CRelationshipGroup` via `0x141742AA0`.
/// Verified against the game's `CPedGroup` companion setup (`0x1439A702C..0x1439A7039`).
/// Must run on script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn set_ped_relationship_group_hash_locked(
    ped: usize,
    rel_hash: u32,
    set_default: bool,
) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || rel_hash == 0 {
        return false;
    }
    let f: unsafe extern "win64" fn(usize, *const u32, u8) =
        unsafe { std::mem::transmute(b + RVA_SET_PED_REL_GROUP_HASH) };
    unsafe { f(ped, &rel_hash, u8::from(set_default)) };
    true
}

/// Sets or clears a `CPedConfigFlag` bit on `ped` via `0x141267370`.
/// Must run on script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn set_ped_config_flag_locked(ped: usize, flag_id: u32, enable: bool) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return false;
    }
    let f: unsafe extern "win64" fn(usize, u32, u8) =
        unsafe { std::mem::transmute(b + RVA_SET_PED_CONFIG_FLAG) };
    unsafe { f(ped, flag_id, u8::from(enable)) };
    true
}

/// Enables or disables persistent blocking of ambient non-temporary events (fleeing, panic,
/// shock witness reactions, 911/filming phone pulls) on `ped` via the game's verified
/// `CPedEventBlockingComponent::SetBlocking` (`0x140439150`, slot `source = 1`, `duration = -1.0`),
/// flushing queued non-temporary events first (`0x1409C4A90`) just like `0x144BDFF80`.
/// Preserves `CPedGroup` follow & vehicle-boarding AI. Must run on script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn set_ped_blocking_non_temp_events_locked(ped: usize, block: bool) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || local_player_ped() == Some(ped) {
        return false;
    }
    let Some(handle) = (unsafe { rd::<u32>(ped + ENT_HANDLE_OFF) }) else {
        return false;
    };
    if block {
        let get_intel: unsafe extern "win64" fn(u32) -> usize =
            unsafe { std::mem::transmute(b + RVA_GET_PED_INTEL_EVENTS) };
        let intel = unsafe { get_intel(handle) };
        if is_valid_ptr(intel) {
            let clear_ev: unsafe extern "win64" fn(usize, u32, u32) =
                unsafe { std::mem::transmute(b + RVA_CLEAR_PED_NON_TEMP_EVENTS) };
            unsafe { clear_ev(intel, 0, 0) };
        }
    }
    let get_blk: unsafe extern "win64" fn(u32) -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_PED_EVENT_BLOCKING_COMP) };
    let comp = unsafe { get_blk(handle) };
    if !is_valid_ptr(comp) {
        return false;
    }
    let set_blk: unsafe extern "win64" fn(usize, u8, u32, f32, u8) =
        unsafe { std::mem::transmute(b + RVA_SET_PED_EVENT_BLOCKING) };
    unsafe { set_blk(comp, u8::from(block), 1, -1.0, 0) };
    true
}

/// Applies the game's full native companion treatment to `ped`:
/// 1) `REL_PLAYER_ALLY` (`0xA448_EF1C`) relationship group (both current + default),
/// 2) `PED_CONFIG_FLAG_PLAYER_ALLY_COMPANION` (`222`), matching `0x1439A702C..0x1439A704E`,
/// 3) persistent `BlockNonTemporaryEvents` (`source = 1`, infinite duration) so companions never
///    flee, panic, or pull out phones to record/call 911 around the player.
/// Returns `(rel_before, rel_after, block_ok)` for runtime log verification.
pub unsafe fn configure_companion_ped_locked(
    ped: usize,
    enable_event_block: bool,
) -> (u32, u32, bool) {
    let before = ped_relationship_group_hash(ped).unwrap_or(0);
    unsafe {
        let _ = set_ped_relationship_group_hash_locked(ped, REL_PLAYER_ALLY_HASH, true);
        let _ = set_ped_config_flag_locked(ped, PED_CONFIG_FLAG_PLAYER_ALLY_COMPANION, true);
    }
    let block_ok = unsafe { set_ped_blocking_non_temp_events_locked(ped, enable_event_block) };
    let after = ped_relationship_group_hash(ped).unwrap_or(0);
    (before, after, block_ok)
}

/// Reverses `configure_companion_ped_locked` when a companion/flirted world ped is dismissed:
/// 1) clears `PED_CONFIG_FLAG_PLAYER_ALLY_COMPANION` (`222`),
/// 2) clears persistent `BlockNonTemporaryEvents` so normal ambient AI resumes,
/// 3) restores `ped`'s original `CRelationshipGroup` (both current & default) if known.
/// Must run on script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn unconfigure_companion_ped_locked(ped: usize, restore_rel_hash: Option<u32>) {
    if !is_ped_live(ped) || local_player_ped() == Some(ped) {
        return;
    }
    unsafe {
        let _ = set_ped_config_flag_locked(ped, PED_CONFIG_FLAG_PLAYER_ALLY_COMPANION, false);
        let _ = set_ped_blocking_non_temp_events_locked(ped, false);
        if let Some(rel) = restore_rel_hash.filter(|&h| h != 0 && h != REL_PLAYER_ALLY_HASH) {
            let _ = set_ped_relationship_group_hash_locked(ped, rel, true);
        }
    }
}

/// Applies the game's native Taxi/RydeMe neutral driver treatment (`d2601e252151e04b`) to a street escort
/// client: `REL_GROUP_TAXI_DRIVER` (`0x52F3_C299`, neutral to gangs & civilians and non-hostile to Lucia)
/// + persistent `BlockNonTemporaryEvents(true)` so neither the client nor nearby neighborhood gang NPCs
/// aggro when driving into a secluded area.
pub unsafe fn configure_escort_client_ped_locked(
    ped: usize,
    enable_event_block: bool,
) -> (u32, u32, bool) {
    let before = ped_relationship_group_hash(ped).unwrap_or(0);
    unsafe {
        let _ = set_ped_relationship_group_hash_locked(ped, REL_GROUP_TAXI_DRIVER, true);
    }
    let block_ok = unsafe { set_ped_blocking_non_temp_events_locked(ped, enable_event_block) };
    let after = ped_relationship_group_hash(ped).unwrap_or(0);
    (before, after, block_ok)
}

/// Read-only check whether `ped` currently has an active primary task of `task_id`
/// (e.g. `TASK_ID_CONTROL_MOVEMENT = 0x108`), using the exact engine lookup verified at `0x144A980C0`:
/// `GetPedIntelligence(handle)` (`0x144DA10F0`) -> `[intel + 0x650]` -> `FindTaskActiveByType(tree, task_id, 3)` (`0x144F3EA60`).
pub fn is_ped_task_active(ped: usize, task_id: u32) -> bool {
    is_ped_task_active_in_slots(ped, task_id, 3..4)
}

/// Checks all six primary task-tree slots, including tasks not issued by a script.
pub fn is_ped_task_active_in_primary_tree(ped: usize, task_id: u32) -> bool {
    is_ped_task_active_in_slots(ped, task_id, 0..6)
}

/// Reads active `CTaskScriptedAnimation` dict/clip hashes from all six primary task-tree slots.
/// The `+0x70/+0x74` fields are verified for title 1.0.2.1 in VISE's animation-task ABI audit.
/// Must run on the script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn active_scripted_anim_hashes_locked(ped: usize) -> Option<Vec<(u32, u32)>> {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return None;
    }
    let handle = unsafe { rd::<u32>(ped + ENT_HANDLE_OFF)? };
    let get_intel: unsafe extern "win64" fn(u32) -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_PED_INTELLIGENCE) };
    let intel = unsafe { get_intel(handle) };
    if !is_valid_ptr(intel) {
        return None;
    }
    let tree = unsafe { rd::<usize>(intel + 0x650) }.filter(|&p| is_valid_ptr(p))?;
    let find_task: unsafe extern "win64" fn(usize, u32, u32) -> usize =
        unsafe { std::mem::transmute(b + RVA_FIND_TASK_ACTIVE_BY_TYPE) };
    let mut animations = Vec::new();
    for slot in 0..6 {
        let task = unsafe { find_task(tree, TASK_ID_SCRIPTED_ANIM, slot) };
        if !is_valid_ptr(task) {
            continue;
        }
        let task_type = unsafe { rd::<u32>(task + 0xD0) };
        if !task_type.is_some_and(|id| id & 0x7FF == TASK_ID_SCRIPTED_ANIM & 0x7FF) {
            continue;
        }
        let dict_hash = unsafe { rd::<u32>(task + 0x70)? };
        let clip_hash = unsafe { rd::<u32>(task + 0x74)? };
        if dict_hash != 0 && clip_hash != 0 && !animations.contains(&(dict_hash, clip_hash)) {
            animations.push((dict_hash, clip_hash));
        }
    }
    Some(animations)
}

fn is_ped_task_active_in_slots(ped: usize, task_id: u32, slots: std::ops::Range<u32>) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return false;
    }
    let Some(handle) = (unsafe { rd::<u32>(ped + ENT_HANDLE_OFF) }) else {
        return false;
    };
    let get_intel: unsafe extern "win64" fn(u32) -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_PED_INTELLIGENCE) };
    let intel = unsafe { get_intel(handle) };
    if !is_valid_ptr(intel) {
        return false;
    }
    let Some(tree) = (unsafe { rd::<usize>(intel + 0x650) }).filter(|&p| is_valid_ptr(p)) else {
        return false;
    };
    let find_task: unsafe extern "win64" fn(usize, u32, u32) -> usize =
        unsafe { std::mem::transmute(b + RVA_FIND_TASK_ACTIVE_BY_TYPE) };
    slots.into_iter().any(|slot| {
        let task = unsafe { find_task(tree, task_id, slot) };
        is_valid_ptr(task)
            && unsafe { rd::<u32>(task + 0xD0) }.is_some_and(|id| id & 0x7FF == task_id & 0x7FF)
    })
}

/// Tasks `ped` to pathfind along the game's navmesh to `coord` via verified native
/// `TASK_FOLLOW_NAV_MESH_TO_COORD` (`0x1444E80A0`, wrapper `0x1444C5780`, hash `0xB18F2271E4EB8ABE`, `tid=0x41`).
/// Routes cleanly around walls, furniture, doorways, and up/down stairs.
/// `timeout_ms` must be `-1` (infinite) or `> 0`; pass `DEFAULT_NAVMESH_FINAL_HEADING` (`40000.0`) for default heading.
/// Must run on script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn task_follow_nav_mesh_to_coord_locked(
    ped: usize,
    coord: Vec3,
    move_speed: f32,
    timeout_ms: i32,
    stopping_range: f32,
    final_heading: f32,
) -> bool {
    let b = base();
    if b == 0
        || !is_ped_live(ped)
        || !coord.x.is_finite()
        || !coord.y.is_finite()
        || !coord.z.is_finite()
    {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    #[repr(C, align(16))]
    struct NavMeshCoordParams {
        coord: [f32; 4],
        move_speed: f32,
        timeout_ms: i32,
        stopping_range: f32,
        final_heading: f32,
    }
    let params = NavMeshCoordParams {
        coord: [coord.x, coord.y, coord.z, 0.0],
        move_speed,
        timeout_ms: if timeout_ms == 0 { -1 } else { timeout_ms },
        stopping_range: stopping_range.max(0.25),
        final_heading,
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, *const NavMeshCoordParams) =
        unsafe { std::mem::transmute(b + RVA_TASK_FOLLOW_NAV_MESH_TO_COORD) };
    unsafe { f(&ped_ref, &params) };
    true
}

/// Tasks `ped` to wander naturally along navmesh sidewalks & streets via verified native
/// `TASK_WANDER_STANDARD` (`0x1444D4DC0`, wrapper `0x1444CA840`, hash `0x503859E25F493741`).
/// Pass `heading = DEFAULT_NAVMESH_FINAL_HEADING` (`40000.0`) and `flags = 0` for natural strolling.
/// Must run on script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn task_wander_standard_locked(ped: usize, heading: f32, flags: u32) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, f32, u32) =
        unsafe { std::mem::transmute(b + RVA_TASK_WANDER_STANDARD) };
    unsafe { f(&ped_ref, heading, flags) };
    true
}

/// Tasks `ped` to enter `veh` (e.g. `seat = 0` front passenger, `-1` driver, `timeout_ms = 20_000`,
/// `move_speed = 1.0`, `flags = 0x41`) via the game's real `TASK::TASK_ENTER_VEHICLE` (`0x145803700`,
/// wrapper `0x144BFA020`, `tid = 0x30`, verified from Taxi/RydeMe `d2601e252151e04b`).
/// Must run on the script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn task_enter_vehicle_locked(
    ped: usize,
    veh: usize,
    timeout_ms: i32,
    seat: i32,
    move_speed: f32,
    flags: u32,
) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || !is_vehicle_live(veh) {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let Some(veh_ref) = (unsafe { entity_ptr_to_ref16_locked(veh) }) else {
        return false;
    };
    // `0x1458037DC` rejects `timeout <= 0 && timeout != -1`; normalize 0 or invalid negatives to -1.
    let safe_timeout = if timeout_ms <= 0 { -1 } else { timeout_ms };
    let f: unsafe extern "win64" fn(*const EntityRef16, *const EntityRef16, i32, i32, f32, u32) =
        unsafe { std::mem::transmute(b + RVA_TASK_ENTER_VEHICLE) };
    unsafe { f(&ped_ref, &veh_ref, safe_timeout, seat, move_speed, flags) };
    true
}

/// Sets a `CVehicleLockComponent` bitflag (`0x0214_6120`, wrapper `0x4bf95f0`).
/// Taxi/RydeMe sets `flag_id = 44 (0x2C), enabled = true` for passenger-ride boarding.
pub unsafe fn set_vehicle_lock_flag_locked(veh: usize, flag_id: u32, enabled: bool) -> bool {
    let b = base();
    if b == 0 || !is_vehicle_live(veh) {
        return false;
    }
    let Some(veh_ref) = (unsafe { entity_ptr_to_ref16_locked(veh) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, u32, u8) =
        unsafe { std::mem::transmute(b + RVA_SET_VEH_LOCK_FLAG) };
    unsafe { f(&veh_ref, flag_id, u8::from(enabled)) };
    true
}

/// Sets or clears `SET_VEHICLE_EXCLUSIVE_DRIVER(veh, driver, slot)` (`0x04A9_D860`, wrapper `0x4a931d0`).
/// Pass `driver = None` to clear the exclusive driver slot on cleanup.
pub unsafe fn set_vehicle_exclusive_driver_locked(
    veh: usize,
    driver: Option<usize>,
    slot: u32,
) -> bool {
    let b = base();
    if b == 0 || !is_vehicle_live(veh) || slot > 1 {
        return false;
    }
    let Some(veh_ref) = (unsafe { entity_ptr_to_ref16_locked(veh) }) else {
        return false;
    };
    let drv_ref = match driver {
        Some(ped) if is_ped_live(ped) => match unsafe { entity_to_ref16_locked(ped) } {
            Some(r) => r,
            None => return false,
        },
        _ => EntityRef16([0, 0]),
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, *const EntityRef16, u32) =
        unsafe { std::mem::transmute(b + RVA_SET_VEH_EXCLUSIVE_DRIVER) };
    unsafe { f(&veh_ref, &drv_ref, slot) };
    true
}

/// Sets `SET_VEHICLE_INDIVIDUAL_DOORS_LOCKED(veh, door, lock_state)` (`0x05E8_B5C0`, wrapper `0x4a93910`).
/// `door`: `0` driver, `1` front passenger, `2` rear left, `3` rear right. `lock_state`: `1` unlocked, `2` locked.
pub unsafe fn set_vehicle_individual_door_lock_locked(
    veh: usize,
    door: u32,
    lock_state: u32,
) -> bool {
    let b = base();
    if b == 0 || !is_vehicle_live(veh) {
        return false;
    }
    let Some(veh_ref) = (unsafe { entity_ptr_to_ref16_locked(veh) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, u32, u32) =
        unsafe { std::mem::transmute(b + RVA_SET_VEH_INDIVIDUAL_DOOR_LOCK) };
    unsafe { f(&veh_ref, door, lock_state) };
    true
}

/// Sets the Taxi/RydeMe player passenger-ride option flag (`0x0214_46D0`, wrapper `0x4bd8e60`,
/// called as `(player, 3, 1, 1)` in `d2601e252151e04b` `0x3d4dff`).
pub unsafe fn set_ped_passenger_opt_locked(ped: usize, bit: u32, enabled: bool, slot: u8) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, u32, u8, u8) =
        unsafe { std::mem::transmute(b + RVA_SET_PED_PASSENGER_OPT) };
    unsafe { f(&ped_ref, bit, u8::from(enabled), slot) };
    true
}

/// Tasks `ped` to exit `veh` (`flags = 0` normal exit) via verified native `TASK_LEAVE_VEHICLE`
/// (`0x1444E1EA0` -> `0x1444E1F00`, `tid=0x35`, called by `0x1444C74A0` & `TASK_EVERYONE_LEAVE_VEHICLE` `0x1444E9827`).
/// The implementation expands bits 0..31 into the task's native option bitset at `0x145803C00`;
/// bit `0x10` is the force/warp exit path used by VISF only after ordinary exit retries fail.
pub unsafe fn task_leave_vehicle_locked(ped: usize, veh: usize, flags: u32) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || !is_vehicle_live(veh) {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let Some(veh_ref) = (unsafe { entity_ptr_to_ref16_locked(veh) }) else {
        return false;
    };
    let zero_pos = AlignedVec4([0.0; 4]);
    let f: unsafe extern "win64" fn(
        *const EntityRef16,
        *const EntityRef16,
        u32,
        *const AlignedVec4,
        u64,
        u32,
    ) = unsafe { std::mem::transmute(b + RVA_TASK_LEAVE_VEHICLE) };
    unsafe { f(&ped_ref, &veh_ref, flags, &zero_pos, 0, 0) };
    true
}

/// Creates a live native in-game coordinate blip via `CBlipManager::Create` (`0x00C1_C150`), sets sprite & label.
/// Returns the native `blip_id` (`!= 0` on success). Must run on script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn create_native_blip_at_coords_locked(
    pos: Vec3,
    style_hash: u32,
    sprite_hash: u32,
    label: &str,
) -> i32 {
    let b = base();
    if b == 0 || !pos.x.is_finite() || !pos.y.is_finite() || !pos.z.is_finite() || style_hash == 0 {
        return 0;
    }
    unsafe {
        let get_mgr: unsafe extern "win64" fn() -> usize =
            std::mem::transmute(b + RVA_BLIP_GET_MGR);
        let mgr = get_mgr();
        if !is_valid_ptr(mgr) {
            return 0;
        }
        let alloc: unsafe extern "win64" fn(usize) -> usize =
            std::mem::transmute(b + RVA_GAME_ALLOC);
        let coord_src = alloc(0x20);
        if !is_valid_ptr(coord_src) {
            return 0;
        }
        wr::<usize>(coord_src, b + RVA_BLIP_COORD_SRC_VTABLE);
        wr::<u16>(coord_src + 0x08, 0x0168);
        wr::<[f32; 4]>(coord_src + 0x10, [pos.x, pos.y, pos.z, 0.0]);

        let mut holder = coord_src;
        let create_fn: unsafe extern "win64" fn(usize, u32, *mut usize) -> usize =
            std::mem::transmute(b + RVA_BLIP_CREATE);
        let cblip = create_fn(mgr, style_hash, &mut holder);

        if is_valid_ptr(holder) {
            if let Some(vt) = rd::<usize>(holder) {
                if let Some(dtor) = rd::<usize>(vt + 0x20) {
                    if is_valid_ptr(dtor) {
                        let dtor_fn: unsafe extern "win64" fn(usize, u32) =
                            std::mem::transmute(dtor);
                        dtor_fn(holder, 1);
                    }
                }
            }
        }
        if !is_valid_ptr(cblip) {
            return 0;
        }
        let blip_id = rd::<i32>(cblip + 0x140).unwrap_or(0);
        if blip_id == 0 {
            return 0;
        }
        if sprite_hash != 0 {
            let set_sprite: unsafe extern "win64" fn(usize, u32, u8) =
                std::mem::transmute(b + RVA_BLIP_SET_SPRITE);
            set_sprite(cblip, sprite_hash, 1);
        }
        if !label.is_empty() {
            let localized_label = crate::vise::i18n::translate_owned(label);
            if let Ok(clabel) = std::ffi::CString::new(localized_label.replace('\0', "")) {
                #[repr(C, align(16))]
                struct BlipNameBuf([u8; 0x30]);
                let mut buf = BlipNameBuf([0u8; 0x30]);
                let make_str: unsafe extern "win64" fn(*mut u8, *const i8, u8) =
                    std::mem::transmute(b + RVA_BLIP_MAKE_STR);
                let set_name: unsafe extern "win64" fn(usize, *const u8) =
                    std::mem::transmute(b + RVA_BLIP_SET_NAME);
                let free_str: unsafe extern "win64" fn(*mut u8) =
                    std::mem::transmute(b + RVA_BLIP_FREE_STR);
                make_str(buf.0.as_mut_ptr(), clabel.as_ptr(), 1);
                set_name(cblip, buf.0.as_ptr());
                free_str(buf.0.as_mut_ptr());
            }
        }
        blip_id
    }
}

/// Updates an existing native in-game coordinate blip (`0x044E_F2D0`).
pub unsafe fn set_native_blip_coords_locked(blip_id: i32, pos: Vec3) {
    let b = base();
    if b == 0 || blip_id == 0 || !pos.x.is_finite() || !pos.y.is_finite() || !pos.z.is_finite() {
        return;
    }
    let v = AlignedVec4([pos.x, pos.y, pos.z, 0.0]);
    let f: unsafe extern "win64" fn(i32, *const AlignedVec4) =
        unsafe { std::mem::transmute(b + RVA_BLIP_SET_COORDS) };
    unsafe { f(blip_id, &v) };
}

/// Applies a modifier hash (e.g. `0x17A6_64B2` GPS route highlight) to a native blip (`0x00C1_BB10`).
pub unsafe fn add_native_blip_modifier_locked(blip_id: i32, modifier_hash: u32) {
    let b = base();
    if b == 0 || blip_id == 0 || modifier_hash == 0 {
        return;
    }
    unsafe {
        let get_blip: unsafe extern "win64" fn(i32) -> usize =
            std::mem::transmute(b + RVA_BLIP_FROM_HANDLE);
        let cblip = get_blip(blip_id);
        if !is_valid_ptr(cblip) {
            return;
        }
        let add_mod: unsafe extern "win64" fn(usize, u32) =
            std::mem::transmute(b + RVA_BLIP_ADD_MODIFIER);
        add_mod(cblip, modifier_hash);
    }
}

/// Sets or clears the game's native minimap GPS focus blip (`0x022D_DFD0`, pass `0` to clear).
pub unsafe fn set_native_gps_blip_locked(blip_id: i32) {
    let b = base();
    if b == 0 {
        return;
    }
    let Some(gps_mgr) = (unsafe { rd::<usize>(b + RVA_GPS_MGR_PTR) }) else {
        return;
    };
    if !is_valid_ptr(gps_mgr) {
        return;
    }
    let f: unsafe extern "win64" fn(usize, i32) =
        unsafe { std::mem::transmute(b + RVA_GPS_SET_BLIP) };
    unsafe { f(gps_mgr, blip_id) };
}

/// Activates the game's native Slot 1 GPS road route onto a live `blip_id` (`MAP::SET_BLIP_ROUTE` `0x02D1_EC70`).
pub unsafe fn set_native_blip_route_locked(blip_id: i32) -> bool {
    let b = base();
    if b == 0 || blip_id == 0 {
        return false;
    }
    let f: unsafe extern "win64" fn(*const i32, u32) =
        unsafe { std::mem::transmute(b + RVA_MAP_SET_BLIP_ROUTE) };
    unsafe { f(&blip_id, GPS_ROUTE_COLOR_MISSION) };
    true
}

/// Clears the game's Slot 1 GPS road route (`CGpsManager::ClearRoute(mgr, 1)` `0x02A7_8F40`).
pub unsafe fn clear_native_blip_route_locked() {
    let b = base();
    if b == 0 {
        return;
    }
    let Some(mgr) = (unsafe { rd::<usize>(b + RVA_GPS_ROUTE_MGR_PTR) }) else {
        return;
    };
    if !is_valid_ptr(mgr) {
        return;
    }
    let f: unsafe extern "win64" fn(usize, i32) =
        unsafe { std::mem::transmute(b + RVA_GPS_CLEAR_ROUTE) };
    unsafe { f(mgr, 1) };
}

/// Destroys a native in-game blip cleanly (`CBlipManager::Destroy` `0x001F_13D0`).
pub unsafe fn remove_native_blip_locked(blip_id: i32) {
    let b = base();
    if b == 0 || blip_id == 0 {
        return;
    }
    unsafe {
        let get_mgr: unsafe extern "win64" fn() -> usize =
            std::mem::transmute(b + RVA_BLIP_GET_MGR);
        let mgr = get_mgr();
        if !is_valid_ptr(mgr) {
            return;
        }
        let destroy: unsafe extern "win64" fn(usize, i32, u8) =
            std::mem::transmute(b + RVA_BLIP_DESTROY);
        destroy(mgr, blip_id, 0);
    }
}

// ============================================================================
// Real the Xbox title Player Cash Inspection & Deduction (`CInventory::RemoveItemAutoResolve`)
// ============================================================================

/// Snapshot of the local player's real spendable the Xbox title Green Wallet cash (`0x96F2_DE61`) and total cash.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LiveCashSnapshot {
    pub total: i64,
    pub is_sp_inv: bool,
    pub sp_96f2: i64,
}

/// Outcome of requesting a real the Xbox title `CInventory::RemoveItemAutoResolve` cash spend.
#[derive(Clone, Copy, Debug)]
pub struct CashDeductResult {
    pub before: LiveCashSnapshot,
    pub after_immediate: LiveCashSnapshot,
    pub deducted_usd: i64,
    pub op_id: u32,
}

/// Computes the exact dollar amount to remove from the player's wallet, clamping cleanly to available
/// spendable Green Wallet cash so the wallet never goes negative.
#[inline]
pub fn compute_cash_deduction(rate_usd: u32, wallet_cash: i64) -> i64 {
    if rate_usd == 0 || wallet_cash <= 0 {
        0
    } else {
        (rate_usd as i64).min(wallet_cash)
    }
}

unsafe fn get_ped_or_local_inventory_locked(ped: usize) -> Option<usize> {
    let b = base();
    if b == 0 || !is_valid_ptr(ped) {
        return None;
    }
    let handle = unsafe { rd::<u32>(ped + ENT_HANDLE_OFF)? };
    let get_ped_inv: unsafe extern "win64" fn(u32) -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_PED_INVENTORY) };
    let mut inv = unsafe { get_ped_inv(handle) };
    if !is_valid_ptr(inv) {
        let get_local_inv: unsafe extern "win64" fn() -> usize =
            unsafe { std::mem::transmute(b + RVA_GET_LOCAL_INVENTORY) };
        inv = unsafe { get_local_inv() };
    }
    is_valid_ptr(inv).then_some(inv)
}

unsafe fn item_def_mgr_find_locked(item_hash: u32) -> Option<usize> {
    let b = base();
    if b == 0 || item_hash == 0 {
        return None;
    }
    let db = unsafe { rd::<usize>(b + RVA_ITEM_DEF_DB_PTR)? };
    if !is_valid_ptr(db) {
        return None;
    }
    let find_fn: unsafe extern "win64" fn(usize, u32) -> usize =
        unsafe { std::mem::transmute(b + RVA_ITEM_DEF_MGR_FIND) };
    let def = unsafe { find_fn(db, item_hash) };
    is_valid_ptr(def).then_some(def)
}

/// Reads the local player's real spendable the Xbox title cash balances (`0x00B7_CA30`, `0x00B7_CB20`,
/// `0x00B1_EF00`). Must be called on the script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn snapshot_player_cash_locked() -> Option<LiveCashSnapshot> {
    let b = base();
    if b == 0 {
        return None;
    }
    let inv = local_player_ped()
        .and_then(|ped| unsafe { get_ped_or_local_inventory_locked(ped) })
        .or_else(|| {
            let get_inv: unsafe extern "win64" fn() -> usize =
                unsafe { std::mem::transmute(b + RVA_GET_LOCAL_INVENTORY) };
            let p = unsafe { get_inv() };
            is_valid_ptr(p).then_some(p)
        })?;
    let get_total: unsafe extern "win64" fn() -> i64 =
        unsafe { std::mem::transmute(b + RVA_GET_TOTAL_CASH) };
    let is_sp_fn: unsafe extern "win64" fn(usize) -> u8 =
        unsafe { std::mem::transmute(b + RVA_IS_SP_CURRENCY_INV) };
    let get_bal: unsafe extern "win64" fn(usize, u32, u32) -> i64 =
        unsafe { std::mem::transmute(b + RVA_GET_CURRENCY_BALANCE) };
    Some(LiveCashSnapshot {
        total: unsafe { get_total() },
        is_sp_inv: unsafe { is_sp_fn(inv) } != 0,
        sp_96f2: unsafe { get_bal(inv, HASH_CURRENCY_CAT, HASH_SP_CASH_96F2) },
    })
}

/// Fires the game's native HUD cash refresh (`0x05B7_6B10` + `0x05A8_20C0`) so the top-right cash
/// counter reflects the updated wallet balance immediately. Script thread only.
pub unsafe fn refresh_native_hud_cash_locked() {
    let b = base();
    if b == 0 {
        return;
    }
    let refresh_all: unsafe extern "win64" fn() =
        unsafe { std::mem::transmute(b + RVA_HUD_REFRESH_ALL_CASH) };
    unsafe { refresh_all() };
    if let Some(inv) =
        local_player_ped().and_then(|ped| unsafe { get_ped_or_local_inventory_locked(ped) })
    {
        let sync_hud: unsafe extern "win64" fn(usize) =
            unsafe { std::mem::transmute(b + RVA_HUD_SYNC_CASH) };
        unsafe { sync_hud(inv) };
    }
}

/// Removes up to `amount_usd` of real spendable cash from Jason's the Xbox title Green Wallet (`0x96F2_DE61`)
/// via Rockstar's native `CInventory::RemoveItemAutoResolve` (`0x02EC_18F0`), clamping cleanly to
/// available wallet cash and refreshing the native HUD.
/// Must be called on the script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn remove_player_cash_locked(amount_usd: u32) -> Option<CashDeductResult> {
    let b = base();
    if b == 0 || amount_usd == 0 {
        return None;
    }
    let ped = local_player_ped()?;
    let before = unsafe { snapshot_player_cash_locked()? };
    let deduct = compute_cash_deduction(amount_usd, before.sp_96f2);
    if deduct <= 0 {
        tracing::info!(
            "intimacy[cash]: skipping deduction of ${amount_usd} — Wallet_96F2DE61=${} (total=${}, is_sp={})",
            before.sp_96f2,
            before.total,
            before.is_sp_inv
        );
        return Some(CashDeductResult {
            before,
            after_immediate: before,
            deducted_usd: 0,
            op_id: 0,
        });
    }
    let Some(_) = (unsafe { item_def_mgr_find_locked(HASH_CURRENCY_CAT) }) else {
        tracing::warn!(
            "intimacy[cash]: g_ItemDefDB lookup failed for HASH_CURRENCY_CAT (0x{HASH_CURRENCY_CAT:08X})"
        );
        return None;
    };
    let inv = unsafe { get_ped_or_local_inventory_locked(ped)? };
    let mut out_op_id: u32 = 0;
    let flag: u8 = 0;
    let remove_auto: unsafe extern "win64" fn(
        usize,
        *mut u32,
        u32,
        i64,
        u32,
        u32,
        *const u8,
        u32,
        u32,
        u32,
        usize,
    ) = unsafe { std::mem::transmute(b + RVA_INV_REMOVE_ITEM_AUTO) };
    unsafe {
        remove_auto(
            inv,
            &mut out_op_id,
            HASH_CURRENCY_CAT,
            deduct,
            INV_REMOVE_CONTAINER_FILTER,
            INV_REMOVE_REASON_SPEND,
            &flag,
            0,
            0,
            0,
            0,
        );
        refresh_native_hud_cash_locked();
    }
    let after_immediate = unsafe { snapshot_player_cash_locked() }.unwrap_or(before);
    tracing::info!(
        "intimacy[cash]: RemoveItemAutoResolve(0x02EC_18F0) inv={inv:#x} req=${amount_usd} deduct=${deduct} op_id=0x{out_op_id:08X} Wallet {} -> {} total {} -> {} is_sp={}",
        before.sp_96f2,
        after_immediate.sp_96f2,
        before.total,
        after_immediate.total,
        before.is_sp_inv,
    );
    Some(CashDeductResult {
        before,
        after_immediate,
        deducted_usd: deduct,
        op_id: out_op_id,
    })
}

// ============================================================================
// Native Per-Frame Gameplay Control Lock (`CControl::Update` -> `CControlInputMap::DisableAll`)
// Verified directly from `CControl::Update` (`0x142232FF0`), `CControl::DisableAllInputs`
// (`0x142233910`), `CControlInputMap::DisableAll` (`0x140008E10`), and `EnableInput` (`0x141ACAC90`).
// ============================================================================

/// `CControlMgr::UpdateIdleCheck()` (`0x14085EA30`, called at `0x14085E819` right after
/// `CControl::Update()` `0x142232FF0` and VODKA/LARP's `native_actions` hook finish — BEFORE
/// Weapon Wheel, Cellphone, HUD, Camera, Movement, or `scrThread` read any input!).
pub const RVA_CONTROL_UPDATE: usize = 0x0085_EA30;
pub const ENTRY_CONTROL_UPDATE: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x38];

/// `g_Control.m_InputMap` (`0x14AB778D0 + 0x2C0 = 0x14AB77B90`, verified at `0x1422330EC`).
const RVA_G_CONTROL_INPUT_MAP: usize = 0x0AB7_7B90;

const RVA_GET_MAIN_CONTROL: usize = 0x00A3_35D0;
const ENTRY_GET_MAIN_CONTROL: &[u8] = &[0x85, 0xC9, 0x75, 0x07, 0x31, 0xC9, 0xE9, 0x15, 0x00, 0x00];

const RVA_CTRL_DISABLE_ALL: usize = 0x0000_8E10;
const ENTRY_CTRL_DISABLE_ALL: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20,
];

const RVA_CTRL_ENABLE_INPUT: usize = 0x01AC_AC90;
const ENTRY_CTRL_ENABLE_INPUT: &[u8] = &[
    0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x8D, 0x71, 0x08,
];

const RVA_CTRL_MUTEX_LOCK: usize = 0x0000_4B40;
const RVA_CTRL_MUTEX_UNLOCK: usize = 0x04D9_DAB0;

const RVA_CTRL_GET_ENTRY: usize = 0x0501_BDD0;
const ENTRY_CTRL_GET_ENTRY: &[u8] = &[0x66, 0x45, 0x85, 0xC0, 0x48, 0x89, 0xC8, 0x0F, 0x95, 0xC1];

const RVA_NATIVE_IS_CONTROL_PRESSED: usize = 0x00B1_AFB0;
const ENTRY_NATIVE_IS_CONTROL_PRESSED: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40];

const RVA_CTRL_DISABLE_INNER: usize = 0x0198_C900;
const ENTRY_CTRL_DISABLE_INNER: &[u8] =
    &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x89, 0xCE];

const RVA_CTRL_HASH_TO_INPUT: usize = 0x00B1_B050;
const ENTRY_CTRL_HASH_TO_INPUT: &[u8] =
    &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x48];

const RVA_TIMER_PAUSE_COUNTS: usize = 0x0744_62F0;

/// Rockstar's full control-disable reason bitmask (`0x46 | 1`, verified at `0x1408788CB` & `0x142233121`).
const CTRL_DISABLE_ALL_REASON: u32 = 0x47;

/// The only inputs allowed through while a VISE choice group owns the picture. The first four
/// hashes are exactly VISE's `gameui_group_control_actions` (`game_ui_runtime.hpp:1149`), i.e.
/// choice slots 1..4; the last two keep Pause Menu available.
const CHOICE_CONTEXT_ALLOWLIST: &[&str] = &[
    "INPUT_CONTEXT_A",
    "INPUT_CONTEXT_X",
    "INPUT_CONTEXT_Y",
    "INPUT_CONTEXT_B",
    "INPUT_FRONTEND_PAUSE",
    "INPUT_FRONTEND_PAUSE_ALTERNATE",
];

/// True when the game's `fwTimer` has any active pause request (Pause Menu, Map, Mod Settings, etc.).
/// Verified directly in `fwTimer::Update` (`0x1422264FB` / `0x142226571`).
pub fn is_game_paused() -> bool {
    let b = base();
    b != 0 && unsafe { rd::<u64>(b + RVA_TIMER_PAUSE_COUNTS) }.unwrap_or(0) != 0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlLockMode {
    /// Active VISF scene: lock ALL 600+ inputs in `g_Control` via `CControlInputMap::DisableAll`
    /// (`0x140008E10`), then immediately re-enable ONLY `INPUT_FRONTEND_PAUSE` (+ alternate) so
    /// Start/Esc always opens Pause Menu. Automatically yields when `is_game_paused()`.
    FullScene,
    /// VISE target prompt owns the context control for this frame; prevent the same action from
    /// also reaching the title's vehicle/pickup/context gameplay paths.
    TargetedPerson,
    /// A native VISE `group_show` choice dialog is open. Its A/X/Y/B prompts are drawn by the
    /// game, but VISF reads the matching keyboard keycaps itself. Freeze ALL gameplay inputs on
    /// `g_Control` (the input-side equivalent of the old modal's `fwTimer` pause token), then
    /// hand back only `INPUT_CONTEXT_A/X/Y/B` (the group prompts) and Pause Menu. We cannot use
    /// the native pause token here: it stops `scrThread`, and VISE's `script_tick_detour` /
    /// `register_tick` lives on that thread, so `group_show`/`group_close` would never run.
    ChoiceDialog,
}

static LOGGED_SCENE_LOCK: AtomicBool = AtomicBool::new(false);
static LOGGED_CHOICE_LOCK: AtomicBool = AtomicBool::new(false);
static NATIVE_AIM_INPUT_SUPPRESSED: AtomicBool = AtomicBool::new(false);

pub fn begin_control_frame() {
    NATIVE_AIM_INPUT_SUPPRESSED.store(false, Ordering::Release);
}

pub fn native_aim_input_suppressed() -> bool {
    NATIVE_AIM_INPUT_SUPPRESSED.load(Ordering::Acquire)
}

/// Disables the Xbox title gameplay controls on `g_Control` (`0x14AB778D0`) right at the end of
/// `CControl::Update` (`0x142232FF0`) — BEFORE Weapon Wheel, Cellphone, HUD, Camera, Movement,
/// or `scrThread` read any input for the current frame. Bypasses `Classic Mode`'s combat-unlock
/// hooks on `0x144BED290`/`0x14198C8A0`/`0x140E77590` cleanly and yields whenever Pause Menu is open.
pub unsafe fn lock_gameplay_controls_for_frame(mode: ControlLockMode) {
    if is_game_paused() {
        return;
    }
    let b = base();
    if b == 0 {
        return;
    }
    let map = b + RVA_G_CONTROL_INPUT_MAP;
    let hash_to_input: unsafe extern "win64" fn(usize, *mut [u8; 4], u32) =
        unsafe { std::mem::transmute(b + RVA_CTRL_HASH_TO_INPUT) };

    if mode == ControlLockMode::FullScene {
        NATIVE_AIM_INPUT_SUPPRESSED.store(true, Ordering::Release);
        let num_inputs = unsafe { rd::<u32>(map + 0x44) }.unwrap_or(0);
        let disable_all: unsafe extern "win64" fn(usize, *const u32) =
            unsafe { std::mem::transmute(b + RVA_CTRL_DISABLE_ALL) };
        let enable_input: unsafe extern "win64" fn(usize, *const [u8; 4]) =
            unsafe { std::mem::transmute(b + RVA_CTRL_ENABLE_INPUT) };

        let reason: u32 = CTRL_DISABLE_ALL_REASON;
        unsafe { disable_all(map, &reason) };

        // Keep Pause Menu (Start / Esc) unlocked even while all gameplay/HUD/phone/wheel inputs are locked.
        let mut pause_enabled = 0usize;
        for name in ["INPUT_FRONTEND_PAUSE", "INPUT_FRONTEND_PAUSE_ALTERNATE"] {
            let mut out = [0u8; 4];
            unsafe { hash_to_input(map, &mut out, crate::util::math::joaat32(name)) };
            let id = u16::from_le_bytes([out[0], out[1]]);
            if id != 0 && out[2] != 0 {
                out[3] = 0;
                unsafe { enable_input(map, &out) };
                pause_enabled += 1;
            }
        }

        // In Game Camera the game itself turns the camera with the right stick, so give its two
        // look controls back whenever the stick is driving it (the game switches them off itself
        // when its camera is not to turn). Ported from froudump/VISF-VISE-Port.
        if crate::input::stick_look::game_looks() {
            let mut given = 0usize;
            for name in ["INPUT_LOOK_LR", "INPUT_LOOK_UD"] {
                let mut out = [0u8; 4];
                unsafe { hash_to_input(map, &mut out, crate::util::math::joaat32(name)) };
                let id = u16::from_le_bytes([out[0], out[1]]);
                if id != 0 && out[2] != 0 {
                    let [lo, hi] = id.to_le_bytes();
                    unsafe { enable_input(map, &[lo, hi, out[2], 0]) };
                    given += 1;
                }
            }
            crate::input::stick_look::note_given(given);
        }

        if !LOGGED_SCENE_LOCK.swap(true, Ordering::Relaxed) {
            tracing::info!(
                "intimacy: CControlInputMap::DisableAll locked all {num_inputs} inputs on g_Control (re-enabled {pause_enabled} Pause Menu inputs)"
            );
        }
        return;
    }

    if mode == ControlLockMode::ChoiceDialog {
        // Freeze gameplay input the way the old full-screen modal did by pausing the picture,
        // but at the control layer so VISE's script tick (and therefore `group_show` /
        // `group_close`) keeps running. The four context actions are handed back so the game's
        // prompt manager can still draw and update the native A/X/Y/B keycaps.
        NATIVE_AIM_INPUT_SUPPRESSED.store(true, Ordering::Release);
        let num_inputs = unsafe { rd::<u32>(map + 0x44) }.unwrap_or(0);
        let disable_all: unsafe extern "win64" fn(usize, *const u32) =
            unsafe { std::mem::transmute(b + RVA_CTRL_DISABLE_ALL) };
        let enable_input: unsafe extern "win64" fn(usize, *const [u8; 4]) =
            unsafe { std::mem::transmute(b + RVA_CTRL_ENABLE_INPUT) };
        unsafe { disable_all(map, &CTRL_DISABLE_ALL_REASON) };

        let mut enabled = 0usize;
        for &name in CHOICE_CONTEXT_ALLOWLIST {
            let mut out = [0u8; 4];
            unsafe { hash_to_input(map, &mut out, crate::util::math::joaat32(name)) };
            let id = u16::from_le_bytes([out[0], out[1]]);
            if id != 0 && out[2] != 0 {
                out[3] = 0;
                unsafe { enable_input(map, &out) };
                enabled += 1;
            }
        }
        if !LOGGED_CHOICE_LOCK.swap(true, Ordering::Relaxed) {
            tracing::info!(
                "intimacy: choice dialog froze all {num_inputs} g_Control inputs (re-enabled {enabled} context/pause inputs for the VISE group)"
            );
        }
        return;
    }

    if mode == ControlLockMode::TargetedPerson {
        // The VISE target prompt owns INPUT_CONTEXT_Y; suppress only the two downstream
        // gameplay actions that share its gesture, leaving the prompt itself enabled.
        const TARGETED_TARGETS: &[&str] = &["INPUT_ENTER", "INPUT_PICKUP"];
        let mut resolved = [(0u16, 0u8); 24];
        let mut resolved_len = 0usize;
        for &target_name in TARGETED_TARGETS {
            let mut out = [0u8; 4];
            unsafe { hash_to_input(map, &mut out, crate::util::math::joaat32(target_name)) };
            let id = u16::from_le_bytes([out[0], out[1]]);
            let flag = out[2];
            if id != 0
                && flag != 0
                && resolved_len < resolved.len()
                && !resolved[..resolved_len].contains(&(id, flag))
            {
                resolved[resolved_len] = (id, flag);
                resolved_len += 1;
            }
        }
        // Resolve everything BEFORE locking `map + 0x08` (`hash_to_input` takes the mutex).
        if resolved_len != 0 {
            unsafe { disable_resolved_inputs_for_frame(b, map, &resolved[..resolved_len]) };
        }
    }
}

/// Reads one named control through `PAD::IS_CONTROL_PRESSED`, the title's native held-state path.
///
/// When VISF disables that action for the current frame, callers must fall back to the physical
/// modifier because the native query correctly reports the control as unavailable.
pub unsafe fn native_control_down(control_name: &str) -> bool {
    let b = base();
    if b == 0 {
        return false;
    }
    let is_control_pressed: unsafe extern "win64" fn(u32, u32) -> u8 =
        unsafe { std::mem::transmute(b + RVA_NATIVE_IS_CONTROL_PRESSED) };
    unsafe { is_control_pressed(0, crate::util::math::joaat32(control_name)) != 0 }
}

/// Disables only the resolved input entries for the current frame. `disable_related = 0` keeps
/// combo prompts and native prompt modes reading their source controls cleanly.
unsafe fn disable_resolved_inputs_for_frame(b: usize, map: usize, resolved: &[(u16, u8)]) {
    let Some(entries_table) = (unsafe { rd::<usize>(map + 0x48) }) else {
        return;
    };
    if !is_valid_ptr(entries_table) {
        return;
    }
    let active_slot = unsafe { rd::<u8>(map + 0x2785) }.unwrap_or(0);

    let lock_fn: unsafe extern "win64" fn(usize) =
        unsafe { std::mem::transmute(b + RVA_CTRL_MUTEX_LOCK) };
    let unlock_fn: unsafe extern "win64" fn(usize) =
        unsafe { std::mem::transmute(b + RVA_CTRL_MUTEX_UNLOCK) };
    let get_entry: unsafe extern "win64" fn(usize, u8, u16, u8) -> usize =
        unsafe { std::mem::transmute(b + RVA_CTRL_GET_ENTRY) };
    let disable_inner: unsafe extern "win64" fn(usize, usize, *const u32, u8) =
        unsafe { std::mem::transmute(b + RVA_CTRL_DISABLE_INNER) };

    let mutex = map + 0x08;
    let reason: u32 = CTRL_DISABLE_ALL_REASON;
    unsafe {
        lock_fn(mutex);
        for &(id, flag) in resolved {
            let entry = get_entry(entries_table, active_slot, id, flag);
            if is_valid_ptr(entry) {
                disable_inner(map, entry, &reason, 0);
            }
        }
        unlock_fn(mutex);
    }
}

// ============================================================================
// Real the Xbox title Cash Payout (`CInventory::AddItemAutoResolve`), Native Mission
// Objective Bar (`uiObjectivesDataProvider`), Anim Dict Streaming & Playback
// (`TASK_SCRIPTED_ANIMATION`), and NPC Vehicle Driving / Parking Tasks
// ============================================================================

/// Outcome of crediting real persisted Green Wallet cash (`0x96F2_DE61`) via `CInventory::AddItemAutoResolve`.
#[derive(Clone, Copy, Debug)]
pub struct CashAddResult {
    pub before: LiveCashSnapshot,
    pub after_immediate: LiveCashSnapshot,
    pub op_id: u32,
}

/// Credits `amount_usd` of real persisted spendable cash into the local player's the Xbox title Green Wallet
/// (`0x96F2_DE61`) via `CInventory::AddItemAutoResolve` (`0x02EC_47E0`) and triggers the native HUD
/// cash refresh (`0x05B7_6B10` + `0x05A8_20C0`). Must be called on the script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn add_player_cash_locked(amount_usd: u32) -> Option<CashAddResult> {
    let b = base();
    if b == 0 || amount_usd == 0 {
        return None;
    }
    let ped = local_player_ped()?;
    let before = unsafe { snapshot_player_cash_locked()? };
    let Some(_) = (unsafe { item_def_mgr_find_locked(HASH_CURRENCY_CAT) }) else {
        tracing::warn!(
            "intimacy[cash]: g_ItemDefDB lookup failed for HASH_CURRENCY_CAT (0x{HASH_CURRENCY_CAT:08X})"
        );
        return None;
    };
    let inv = unsafe { get_ped_or_local_inventory_locked(ped)? };
    let mut out_op_id: u32 = 0;
    let flag: u8 = 0;
    let add_auto: unsafe extern "win64" fn(usize, *mut u32, u32, i64, u32, *const u8) =
        unsafe { std::mem::transmute(b + RVA_INV_ADD_ITEM_AUTO) };
    unsafe {
        add_auto(
            inv,
            &mut out_op_id,
            HASH_CURRENCY_CAT,
            amount_usd as i64,
            INV_GRANT_REASON_DEFAULT,
            &flag,
        );
        refresh_native_hud_cash_locked();
    }
    let after_immediate = unsafe { snapshot_player_cash_locked() }.unwrap_or(before);
    tracing::debug!(
        "intimacy[cash]: AddItemAutoResolve(0x02EC_47E0) inv={inv:#x} +${amount_usd} op_id=0x{out_op_id:08X} Wallet {} -> {} total {} -> {} is_sp={}",
        before.sp_96f2,
        after_immediate.sp_96f2,
        before.total,
        after_immediate.total,
        before.is_sp_inv,
    );
    Some(CashAddResult {
        before,
        after_immediate,
        op_id: out_op_id,
    })
}

/// Sets and displays the game's real bottom-center mission objective text (`HUD_OBJECTIVE_TEXT`) via
/// `uiObjectivesDataProvider` (`0x09E2_4DE8`). Supports native rich-text color tags (`~COLOR_MISSION_SIDE~...~s~`).
pub fn set_native_objective_text(text: &str, duration_ms: u32) -> bool {
    let b = base();
    if b == 0 || text.is_empty() {
        return false;
    }
    let Some(provider) =
        (unsafe { rd::<usize>(b + RVA_OBJ_PROVIDER_PTR) }).filter(|&p| is_valid_ptr(p))
    else {
        return false;
    };
    let Some(aux_ptr) = (unsafe { rd::<usize>(b + RVA_UIFEED_TYPE4_AUX_PTR) }) else {
        return false;
    };
    if !is_valid_ptr(aux_ptr) {
        return false;
    }
    let localized_text = crate::vise::i18n::translate_owned(text);
    let Ok(ctext) = std::ffi::CString::new(localized_text.replace('\0', "")) else {
        return false;
    };
    let clamped_ms = duration_ms.clamp(3_000, 120_000);
    unsafe {
        let set_str: unsafe extern "win64" fn(usize, *const i8) =
            std::mem::transmute(b + RVA_OBJ_SET_STRING);
        let set_cached: unsafe extern "win64" fn(usize, *const i8) =
            std::mem::transmute(b + RVA_OBJ_SET_CACHED);
        let show_obj: unsafe extern "win64" fn(usize, u32) = std::mem::transmute(b + RVA_OBJ_SHOW);
        set_str(provider, ctext.as_ptr());
        set_cached(provider, ctext.as_ptr());
        show_obj(provider, clamped_ms);
    }
    true
}

/// Hides and clears the game's real bottom-center mission objective bar (`uiObjectivesDataProvider`).
pub fn clear_native_objective_text() {
    let b = base();
    if b == 0 {
        return;
    }
    let Some(provider) =
        (unsafe { rd::<usize>(b + RVA_OBJ_PROVIDER_PTR) }).filter(|&p| is_valid_ptr(p))
    else {
        return;
    };
    unsafe {
        let hide_fn: unsafe extern "win64" fn(usize) = std::mem::transmute(b + RVA_OBJ_HIDE);
        let clear_cached_fn: unsafe extern "win64" fn(usize) =
            std::mem::transmute(b + RVA_OBJ_CLEAR_CACHED);
        hide_fn(provider);
        clear_cached_fn(provider);
    }
}

/// Returns `true` when the active script thread has a valid `CGameScriptHandler*` (`0x00A5_4D90`),
/// required before calling `STREAMING::REQUEST_ANIM_DICT` / `HAS_ANIM_DICT_LOADED`.
pub unsafe fn has_current_script_handler_locked() -> bool {
    let b = base();
    if b == 0 {
        return false;
    }
    let f: unsafe extern "win64" fn() -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_CURRENT_SCRIPT_HANDLER) };
    is_valid_ptr(unsafe { f() })
}

pub unsafe fn does_anim_dict_exist_locked(dict_hash: u32) -> bool {
    let b = base();
    if b == 0 || dict_hash == 0 {
        return false;
    }
    let f: unsafe extern "win64" fn(u32) -> u8 =
        unsafe { std::mem::transmute(b + RVA_DOES_ANIM_DICT_EXIST) };
    unsafe { f(dict_hash) != 0 }
}

pub unsafe fn request_anim_dict_locked(dict_hash: u32) {
    let b = base();
    if b == 0 || dict_hash == 0 || !unsafe { has_current_script_handler_locked() } {
        return;
    }
    let f: unsafe extern "win64" fn(u32) =
        unsafe { std::mem::transmute(b + RVA_REQUEST_ANIM_DICT) };
    unsafe { f(dict_hash) };
}

pub unsafe fn has_anim_dict_loaded_locked(dict_hash: u32) -> bool {
    let b = base();
    if b == 0 || dict_hash == 0 || !unsafe { has_current_script_handler_locked() } {
        return false;
    }
    let f: unsafe extern "win64" fn(u32) -> u8 =
        unsafe { std::mem::transmute(b + RVA_HAS_ANIM_DICT_LOADED) };
    unsafe { f(dict_hash) != 0 }
}

pub unsafe fn get_anim_clip_locked(dict_hash: u32, clip_hash: u32) -> usize {
    let b = base();
    if b == 0 || dict_hash == 0 || clip_hash == 0 {
        return 0;
    }
    let f: unsafe extern "win64" fn(u32, u32, u32) -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_ANIM_CLIP) };
    unsafe { f(dict_hash, clip_hash, 1) }
}

#[repr(C, align(16))]
struct ScriptedAnimParams {
    raw: [u8; 0x90],
}

/// Dispatches the game's native `TASK::TASK_SCRIPTED_ANIMATION` (`0x044F_2930`) on `ped`.
/// `flags1`: bit 0 (`1`) = looping. `flags2`: `0` = primary full-body task.
/// Must be called on the script thread under `RVA_NATIVES_LOCK` after `has_anim_dict_loaded_locked`.
pub unsafe fn task_scripted_anim_locked(
    ped: usize,
    dict_hash: u32,
    clip_hash: u32,
    duration_ms: i32,
    flags1: u64,
    flags2: u64,
    blend_in_sec: f32,
    blend_out_sec: f32,
) -> Option<usize> {
    let b = base();
    if b == 0 || !is_valid_ptr(ped) || dict_hash == 0 || clip_hash == 0 {
        return None;
    }
    let clip_ptr = unsafe { get_anim_clip_locked(dict_hash, clip_hash) };
    if !is_valid_ptr(clip_ptr) {
        return None;
    }
    let ent_ref = unsafe { entity_to_ref16_locked(ped)? };
    let mut params = ScriptedAnimParams { raw: [0u8; 0x90] };
    unsafe {
        let p = params.raw.as_mut_ptr();
        std::ptr::write_unaligned(p.add(0x08) as *mut u32, dict_hash);
        std::ptr::write_unaligned(p.add(0x0C) as *mut u32, clip_hash);
        std::ptr::write_unaligned(p.add(0x10) as *mut f32, 0.0f32);
        std::ptr::write_unaligned(p.add(0x14) as *mut f32, 1.0f32);
        std::ptr::write_unaligned(p.add(0x18) as *mut f32, 1.0f32);
        std::ptr::write_unaligned(p.add(0x1C) as *mut u32, 0u32);
        std::ptr::write_unaligned(p.add(0x20) as *mut f32, blend_in_sec);
        std::ptr::write_unaligned(p.add(0x24) as *mut f32, blend_out_sec);
        std::ptr::write_unaligned(p.add(0x28) as *mut i32, duration_ms);
        std::ptr::write_unaligned(p.add(0x38) as *mut u64, flags1);
        std::ptr::write_unaligned(p.add(0x40) as *mut u64, flags2);
        std::ptr::write_unaligned(p.add(0x50) as *mut f32, blend_out_sec);
    }
    let f: unsafe extern "win64" fn(*const EntityRef16, *const ScriptedAnimParams) =
        unsafe { std::mem::transmute(b + RVA_TASK_SCRIPTED_ANIM) };
    unsafe { f(&ent_ref, &params) };
    Some(clip_ptr)
}

/// Checks the exact dictionary and clip on a live actor, not just task submission.
/// `0x1405C30A10(EntityRef16* ref, u32 flags, u8 unused) -> fwAnimDirector*`, the exact
/// director lookup used by `ENTITY::IS_ENTITY_PLAYING_ANIM` (`0x1403C2C2E0`).
/// `[anim_dir + 0x4C0]` is the currently active `crClip*` compared against
/// `crClipDict::FindClip(dictHash, clipHash, ...)` at `0x1404A503F0`.
pub const RVA_GET_ANIM_DIRECTOR: usize = 0x05C3_0A10;
pub const ANIM_DIR_CURRENT_CLIP_OFF: usize = 0x4C0;

/// Reads the `crClip*` currently installed on `ped`'s anim director without going through
/// `IS_ENTITY_PLAYING_ANIM`, so it also covers non-`0x97` animation sources.
pub unsafe fn anim_dir_for_ped_locked(ped: usize) -> Option<usize> {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return None;
    }
    let ent_ref = unsafe { entity_to_ref16_locked(ped)? };
    let get_dir: unsafe extern "win64" fn(*const EntityRef16, u32, u8) -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_ANIM_DIRECTOR) };
    let anim_dir = unsafe { get_dir(&ent_ref, 0, 1) };
    if is_valid_ptr(anim_dir) {
        Some(anim_dir)
    } else {
        None
    }
}

pub unsafe fn current_anim_clip_ptr_locked(ped: usize) -> Option<usize> {
    let anim_dir = unsafe { anim_dir_for_ped_locked(ped)? };
    unsafe { rd::<usize>(anim_dir + ANIM_DIR_CURRENT_CLIP_OFF) }.filter(|&p| is_valid_ptr(p))
}

/// `[CAnimDirectorComponent + 0x1E0]` / `+0x1E4` hold the clip-request ids consumed by
/// `fwAnimDirector::Update` (`0x140385B60` -> `0x1404A4FAB0` PlayClip r8d/r9d, and
/// `0x140385A62` -> `0x141398950`). Disassembly shows these are internal request ids
/// (commonly `0x100` / `0x140`), NOT clip/dictionary name hashes; real name hashes only
/// reach `crClipDict::FindClip` (`0x1401396220`) and the IsPlayingAnim query arguments.
pub const ANIM_DIR_PLAY_DICT_HASH_OFF: usize = 0x1E0;
pub const ANIM_DIR_PLAY_CLIP_HASH_OFF: usize = 0x1E4;

pub unsafe fn current_anim_play_hashes_locked(ped: usize) -> Option<(u32, u32)> {
    let anim_dir = unsafe { anim_dir_for_ped_locked(ped)? };
    let pair = unsafe {
        rd::<u32>(anim_dir + ANIM_DIR_PLAY_DICT_HASH_OFF)
            .zip(rd::<u32>(anim_dir + ANIM_DIR_PLAY_CLIP_HASH_OFF))
    }?;
    // Name hashes are 32-bit joaat values; small ids are director bookkeeping placeholders.
    if pair.0 >= 0x1000 && pair.1 >= 0x1000 {
        Some(pair)
    } else {
        None
    }
}

pub unsafe fn is_entity_playing_anim_locked(
    ped: usize,
    dict_hash: u32,
    clip_hash: u32,
) -> Option<bool> {
    let b = base();
    if b == 0 || !is_ped_live(ped) || dict_hash == 0 || clip_hash == 0 {
        return None;
    }
    let ent_ref = unsafe { entity_to_ref16_locked(ped)? };
    let f: unsafe extern "win64" fn(*const EntityRef16, u32, u32, u32) -> u8 =
        unsafe { std::mem::transmute(b + RVA_IS_ENTITY_PLAYING_ANIM) };
    Some(unsafe { f(&ent_ref, dict_hash, clip_hash, 1) } != 0)
}

/// Evaluates `clip_ptr`'s authored initial mover translation (`Mat34V::col3`) at `phase = 0.0` via
/// the verified `crClip::GetInitialTransform` (`0x0082_48E0`, `include_mover = 1`).
pub unsafe fn clip_initial_mover_pos_locked(clip_ptr: usize) -> Option<Vec3> {
    let b = base();
    if b == 0 || !is_valid_ptr(clip_ptr) {
        return None;
    }
    #[repr(C, align(16))]
    struct Mat34V([f32; 16]);
    let mut out = Mat34V([0.0; 16]);
    let f: unsafe extern "win64" fn(*mut [f32; 16], usize, f32, u8) =
        unsafe { std::mem::transmute(b + RVA_CLIP_GET_INITIAL_TRANSFORM) };
    unsafe { f(&mut out.0, clip_ptr, 0.0, 1) };
    let v = Vec3::new(out.0[12], out.0[13], out.0[14]);
    if v.x.is_finite()
        && v.y.is_finite()
        && v.z.is_finite()
        && v.x.abs() <= 25.0
        && v.y.abs() <= 25.0
        && v.z.abs() <= 25.0
    {
        Some(v)
    } else {
        None
    }
}

/// Dispatches `TASK::TASK_SCRIPTED_ANIMATION` (`0x044F_2930`) anchored at a native world scene
/// origin `(origin_pos, origin_yaw_rad)` (verified directly in `CTaskScriptedAnimation::ctor`
/// `0x144A4EE77..0x144A4F10B`: `params.raw[0x58..0x64]` = `initial_pos` and
/// `params.raw[0x68..0x74]` = `(0, 0, yaw_rad)`). When `origin_pos != (0, 0, 0)`, the engine
/// sets `m_InitialTransform` (`[task + 0x860]`) and `byte [task + 0xB28] = 0x18`; combined with
/// `ANIM_FLAG_EXTRACT_INITIAL_OFFSET | ANIM_FLAG_OVERRIDE_PHYSICS | ANIM_FLAG_USE_KINEMATIC_PHYSICS`,
/// the engine composes `scene_origin * clip_initial_mover` and runs native mover motion directly
/// around the pole without freezing the ped.
#[allow(clippy::too_many_arguments)]
pub unsafe fn task_scripted_anim_at_origin_locked(
    ped: usize,
    dict_hash: u32,
    clip_hash: u32,
    duration_ms: i32,
    flags1: u64,
    flags2: u64,
    blend_in_sec: f32,
    blend_out_sec: f32,
    origin_pos: Vec3,
    origin_yaw_rad: f32,
) -> Option<usize> {
    let b = base();
    if b == 0
        || !is_valid_ptr(ped)
        || dict_hash == 0
        || clip_hash == 0
        || !origin_pos.x.is_finite()
        || !origin_pos.y.is_finite()
        || !origin_pos.z.is_finite()
        || !origin_yaw_rad.is_finite()
    {
        return None;
    }
    let clip_ptr = unsafe { get_anim_clip_locked(dict_hash, clip_hash) };
    if !is_valid_ptr(clip_ptr) {
        return None;
    }
    let ent_ref = unsafe { entity_to_ref16_locked(ped)? };
    let mut params = ScriptedAnimParams { raw: [0u8; 0x90] };
    unsafe {
        let p = params.raw.as_mut_ptr();
        std::ptr::write_unaligned(p.add(0x08) as *mut u32, dict_hash);
        std::ptr::write_unaligned(p.add(0x0C) as *mut u32, clip_hash);
        std::ptr::write_unaligned(p.add(0x10) as *mut f32, 0.0f32);
        std::ptr::write_unaligned(p.add(0x14) as *mut f32, 1.0f32);
        std::ptr::write_unaligned(p.add(0x18) as *mut f32, 1.0f32);
        std::ptr::write_unaligned(p.add(0x1C) as *mut u32, 0u32);
        std::ptr::write_unaligned(p.add(0x20) as *mut f32, blend_in_sec);
        std::ptr::write_unaligned(p.add(0x24) as *mut f32, blend_out_sec);
        std::ptr::write_unaligned(p.add(0x28) as *mut i32, duration_ms);
        std::ptr::write_unaligned(p.add(0x38) as *mut u64, flags1);
        std::ptr::write_unaligned(p.add(0x40) as *mut u64, flags2);
        std::ptr::write_unaligned(p.add(0x50) as *mut f32, blend_out_sec);
        // Native scene origin (`[rdi + 0x50..0x5B]` = `params.raw[0x58..0x63]`)
        std::ptr::write_unaligned(p.add(0x58) as *mut f32, origin_pos.x);
        std::ptr::write_unaligned(p.add(0x5C) as *mut f32, origin_pos.y);
        std::ptr::write_unaligned(p.add(0x60) as *mut f32, origin_pos.z);
        // Native scene orientation Euler DEGREES (`[rdi + 0x60..0x6B]` = `params.raw[0x68..0x73]`,
        // live-verified to 0.04 deg across 7 pole clips: passing 2.157 produced +2.19 deg and 2.359 produced +2.38 deg).
        std::ptr::write_unaligned(p.add(0x68) as *mut f32, 0.0f32);
        std::ptr::write_unaligned(p.add(0x6C) as *mut f32, 0.0f32);
        std::ptr::write_unaligned(p.add(0x70) as *mut f32, origin_yaw_rad.to_degrees());
    }
    let f: unsafe extern "win64" fn(*const EntityRef16, *const ScriptedAnimParams) =
        unsafe { std::mem::transmute(b + RVA_TASK_SCRIPTED_ANIM) };
    unsafe { f(&ent_ref, &params) };
    Some(clip_ptr)
}

#[repr(C, align(16))]
struct Align16Vec4([f32; 4]);

/// Tasks an NPC driver `ped` in `veh` to drive along roads to `dest` via the game's Taxi/RydeMe
/// `TASK::TASK_VEHICLE_DRIVE_TO_COORD` (`0x05C3_A530` -> `0x05C3_A5D0`, wrapper `0x1444C9250`,
/// `tid = 0xCD`). Returns `true` ONLY when `GiveVehicleDriveTask` (`0x141B7E490`) actually
/// allocates and attaches a non-null `CTask*` to `ped`/`veh`. Script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn task_vehicle_drive_to_coord_taxi_locked(
    ped: usize,
    veh: usize,
    dest: Vec3,
    speed_mps: f32,
    driving_mode: i32,
    drive_mode_type: i32,
    slow_range_m: f32,
    stop_range_m: f32,
) -> bool {
    let b = base();
    if b == 0
        || !is_valid_ptr(ped)
        || !is_valid_ptr(veh)
        || !dest.x.is_finite()
        || !dest.y.is_finite()
        || !dest.z.is_finite()
    {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let Some(veh_ref) = (unsafe { entity_ptr_to_ref16_locked(veh) }) else {
        return false;
    };
    let coord = Align16Vec4([dest.x, dest.y, dest.z, 0.0]);
    let stop_r = stop_range_m.max(1.5);
    let slow_r = slow_range_m.max(stop_r + 2.0);
    let f: unsafe extern "win64" fn(
        *const EntityRef16,
        *const EntityRef16,
        *const Align16Vec4,
        f32,
        i32,
        i32,
        f32,
        f32,
        u8,
        u8,
    ) -> usize = unsafe { std::mem::transmute(b + RVA_TASK_VEH_DRIVE_TO_COORD_TAXI) };
    let task_ptr = unsafe {
        f(
            &ped_ref,
            &veh_ref,
            &coord,
            speed_mps.clamp(4.0, 35.0),
            driving_mode,
            drive_mode_type.clamp(0, 9),
            slow_r,
            stop_r,
            0,
            0,
        )
    };
    task_ptr != 0
}

/// Tasks an NPC driver `ped` in `veh` to park cleanly at `dest` facing `heading_rad` via
/// `TASK::TASK_VEHICLE_PARK` (`0x044D_8670`). Script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn task_vehicle_park_locked(
    ped: usize,
    veh: usize,
    dest: Vec3,
    heading_rad: f32,
    mode: i32,
    radius_deg: f32,
    keep_engine_on: bool,
) -> bool {
    let b = base();
    if b == 0
        || !is_valid_ptr(ped)
        || !is_valid_ptr(veh)
        || !dest.x.is_finite()
        || !dest.y.is_finite()
        || !dest.z.is_finite()
    {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let Some(veh_ref) = (unsafe { entity_ptr_to_ref16_locked(veh) }) else {
        return false;
    };
    let coord = Align16Vec4([dest.x, dest.y, dest.z, 0.0]);
    let f: unsafe extern "win64" fn(
        *const EntityRef16,
        *const EntityRef16,
        *const Align16Vec4,
        f32,
        i32,
        f32,
        u8,
    ) = unsafe { std::mem::transmute(b + RVA_TASK_VEH_PARK) };
    unsafe {
        f(
            &ped_ref,
            &veh_ref,
            &coord,
            heading_rad,
            mode,
            radius_deg.clamp(10.0, 180.0),
            u8::from(keep_engine_on),
        );
    }
    true
}

/// Tasks an NPC driver `ped` in `veh` to cruise away naturally along roads via
/// `TASK::TASK_VEHICLE_DRIVE_WANDER` (`0x01B7_E0E0`). Script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn task_vehicle_drive_wander_locked(
    ped: usize,
    veh: usize,
    speed_mps: f32,
    driving_mode: i32,
) -> bool {
    let b = base();
    if b == 0 || !is_valid_ptr(ped) || !is_valid_ptr(veh) {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let Some(veh_ref) = (unsafe { entity_ptr_to_ref16_locked(veh) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, *const EntityRef16, f32, i32, u8) =
        unsafe { std::mem::transmute(b + RVA_TASK_VEH_WANDER) };
    unsafe {
        f(
            &ped_ref,
            &veh_ref,
            speed_mps.clamp(4.0, 28.0),
            driving_mode,
            0,
        );
    }
    true
}

/// Reads the game's native `(species_hash, model_info_gender_flags, req_info_gender_flags)` for `ped`.
/// Verified directly against `0x1433AB070`, `0x1427BCD34`, `0x144EAD9E0`, and `0x141D25A40`.
pub fn ped_gender_debug(ped: usize) -> Option<(u32, u8, Option<u8>)> {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return None;
    }
    let mi = unsafe { rd::<usize>(ped + ENT_MODEL_INFO_OFF)? };
    if !is_valid_ptr(mi) {
        return None;
    }
    let species = unsafe { rd::<u32>(mi + MI_SPECIES_OFF)? };
    let mi_flags = unsafe { rd::<u8>(mi + MI_GENDER_FLAGS_OFF)? };
    let req_flags = unsafe { rd::<u32>(ped + ENT_HANDLE_OFF) }.and_then(|handle| {
        let get_req: unsafe extern "win64" fn(u32) -> usize =
            unsafe { std::mem::transmute(b + RVA_GET_REQ_INFO) };
        let req = unsafe { get_req(handle) };
        if is_valid_ptr(req) {
            unsafe { rd::<u8>(req + REQ_INFO_GENDER_FLAGS_OFF) }
        } else {
            None
        }
    });
    Some((species, mi_flags, req_flags))
}

/// Returns `true` iff `ped` is a live adult human male according to the game's native engine checks:
/// - Human species (`0x144EAD9E0` / `0x1433AB07D`): `species == 0 || species == 0xF6A7_0676` (`species_human`).
/// - Male gender: per-instance `byte [GetReqInfo(handle) + 0x2B] & 0x08 != 0` (`0x141D25A60`),
///   falling back to archetype `byte [CPedModelInfo + 0x294] & 0x04 != 0` (`0x1433AB08E`, `0x1427BCD48`)
///   when a distant/LOD ped does not have its req_info component attached yet.
/// Works reliably at any distance (even for seated traffic drivers with LOD skeletons).
pub fn is_ped_male_human(ped: usize) -> bool {
    let Some((species, mi_flags, req_flags)) = ped_gender_debug(ped) else {
        return false;
    };
    if species != 0 && species != PED_SPECIES_HUMAN {
        return false;
    }
    if let Some(rf) = req_flags {
        (rf & 0x08) != 0
    } else {
        (mi_flags & 0x04) != 0
    }
}

/// Exact native mirror of `is_ped_male_human`: returns `true` iff `ped` is a live human female.
pub fn is_ped_female_human(ped: usize) -> bool {
    let Some((species, mi_flags, req_flags)) = ped_gender_debug(ped) else {
        return false;
    };
    if species != 0 && species != PED_SPECIES_HUMAN {
        return false;
    }
    if let Some(rf) = req_flags {
        (rf & 0x08) == 0
    } else {
        (mi_flags & 0x04) == 0
    }
}

/// Reads the live 64-bit `mm3_64` model key (`[CBaseModelInfo + MI_KEY64_OFF]`) of `ped`.
pub fn ped_model_key64(ped: usize) -> Option<u64> {
    if !is_ped_live(ped) {
        return None;
    }
    let mi = unsafe { rd::<usize>(ped + ENT_MODEL_INFO_OFF)? };
    if !is_valid_ptr(mi) {
        return None;
    }
    let k = unsafe { rd::<u64>(mi + MI_KEY64_OFF)? };
    (k != 0).then_some(k)
}

/// 100% native, TLS-free lookup of the live `CPed*` seated in `veh`'s `seat` (`-1` = driver,
/// `0` = front passenger, `1+` = rear seats), directly calling the game's `GetSeatManager`
/// (`0x144EB3780`) + `CSeatManager::GetPedInSeat` (`0x144DB6390`) verified inside
/// `VEHICLE::GET_PED_IN_VEHICLE_SEAT` (`0x144AAE900`).
pub fn get_ped_in_vehicle_seat(veh: usize, seat: i32) -> Option<usize> {
    let b = base();
    let seat_idx = seat.checked_add(1)?;
    if b == 0 || !is_vehicle_live(veh) || !(0..=15).contains(&seat_idx) {
        return None;
    }
    let handle = unsafe { rd::<u32>(veh + ENT_HANDLE_OFF)? };
    let get_mgr: unsafe extern "win64" fn(u32) -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_SEAT_MANAGER) };
    let seat_mgr = unsafe { get_mgr(handle) };
    if !is_valid_ptr(seat_mgr) {
        return None;
    }
    let get_ped: unsafe extern "win64" fn(usize, u32) -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_PED_IN_SEAT) };
    let ped = unsafe { get_ped(seat_mgr + 0x40, seat_idx as u32) };
    (is_valid_ptr(ped) && is_ped_live(ped)).then_some(ped)
}

/// Returns `(front_driver, front_passenger)` for `veh` using the game's native `CSeatManager` seat
/// slots (`seat = -1` driver, `seat = 0` front passenger).
pub fn find_vehicle_front_occupants(veh: usize) -> (Option<usize>, Option<usize>) {
    (
        get_ped_in_vehicle_seat(veh, -1),
        get_ped_in_vehicle_seat(veh, 0),
    )
}

/// Immediately seats `ped` into `veh`'s `seat` (`-1` = driver, `0` = front passenger) via verified
/// native `PED::SET_PED_INTO_VEHICLE` (`0x04C0_3010`, wrapper `0x144BF8EA0`). Must run on script
/// thread under `RVA_NATIVES_LOCK`.
pub unsafe fn set_ped_into_vehicle_locked(ped: usize, veh: usize, seat: i32) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || !is_vehicle_live(veh) {
        return false;
    }
    let Some(veh_ref) = (unsafe { entity_ptr_to_ref16_locked(veh) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(usize, *const EntityRef16, i32) =
        unsafe { std::mem::transmute(b + RVA_SET_PED_INTO_VEHICLE) };
    unsafe { f(ped, &veh_ref, seat) };
    true
}

/// Unlocks `veh`'s doors (`CARLOCK_UNLOCKED = 1`) via verified `GetVehComp` (`0x04EB_3780`) +
/// `SetVehicleDoorLockState(vc, 1, 1, 0)` (`0x00FC_5030`).
pub unsafe fn unlock_vehicle_doors_locked(veh: usize) -> bool {
    let b = base();
    if b == 0 || !is_vehicle_live(veh) {
        return false;
    }
    let Some(handle) = (unsafe { rd::<u32>(veh + ENT_HANDLE_OFF) }) else {
        return false;
    };
    let get_vc: unsafe extern "win64" fn(u32) -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_SEAT_MANAGER) };
    let vc = unsafe { get_vc(handle) };
    if !is_valid_ptr(vc) {
        return false;
    }
    let set_lock: unsafe extern "C" fn(usize, u32, u8, u8) =
        unsafe { std::mem::transmute(b + RVA_SET_VEHICLE_LOCK_STATE) };
    unsafe { set_lock(vc, 1, 1, 0) };
    true
}

/// Reads `veh`'s current `CVehicleLockComponent` lock state (`[vc + 0xF4C]`, e.g. `1` = unlocked,
/// `2` = locked, `7` = break-in, `11` (`0xB`) = per-door locks).
pub fn vehicle_door_lock_state(veh: usize) -> Option<u32> {
    let b = base();
    if b == 0 || !is_vehicle_live(veh) {
        return None;
    }
    let handle = unsafe { rd::<u32>(veh + ENT_HANDLE_OFF)? };
    let get_vc: unsafe extern "win64" fn(u32) -> usize =
        unsafe { std::mem::transmute(b + RVA_GET_SEAT_MANAGER) };
    let vc = unsafe { get_vc(handle) };
    if !is_valid_ptr(vc) {
        return None;
    }
    unsafe { rd::<u32>(vc + 0xF4C) }
}

/// Queries the game's real `TASK::GET_SCRIPT_TASK_STATUS` (`0x044F_5070`, wrapper `0x1444BF470`) for
/// `script_task_id` (`0x05` turn-to-face, `0x30` enter-vehicle, `0xCD` vehicle-drive-to-coord).
/// Returns `0` (Waiting) or `1` (Performing) while active, `7` when finished/not running.
/// Must run on the script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn get_script_task_status_locked(ped: usize, script_task_id: u32) -> i32 {
    let b = base();
    if b == 0 || !is_ped_live(ped) {
        return 7;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return 7;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, u32) -> i32 =
        unsafe { std::mem::transmute(b + RVA_GET_SCRIPT_TASK_STATUS) };
    unsafe { f(&ped_ref, script_task_id) }
}

/// Returns `true` iff `GET_SCRIPT_TASK_STATUS(ped, script_task_id)` reports `0` (Waiting) or
/// `1` (Performing). Must run on the script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn is_script_task_active_locked(ped: usize, script_task_id: u32) -> bool {
    matches!(
        unsafe { get_script_task_status_locked(ped, script_task_id) },
        0 | 1
    )
}

/// Tasks `ped` to stand in place and turn smoothly to face `target_ent` for `duration_ms` via
/// the game's verified `TASK::TASK_TURN_PED_TO_FACE_ENTITY` (`0x044E_C280`, wrapper `0x1444C4340`,
/// `tid = 0x05`). Must run on the script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn task_turn_ped_to_face_entity_locked(
    ped: usize,
    target_ent: usize,
    duration_ms: i32,
) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || !is_valid_ptr(target_ent) {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let safe_ms = duration_ms.clamp(500, 120_000);
    let f: unsafe extern "win64" fn(*const EntityRef16, usize, i32) =
        unsafe { std::mem::transmute(b + RVA_TASK_TURN_PED_TO_FACE_ENTITY) };
    unsafe { f(&ped_ref, target_ent, safe_ms) };
    true
}

/// Orders `ped` to fight `target` using the verified native `TASK_COMBAT_PED`.
/// Must run on the script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn task_combat_ped_locked(
    ped: usize,
    target: usize,
    combat_flags: u32,
    threat_flags: i32,
    duration_ms: i32,
) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || !is_ped_live(target) {
        return false;
    }
    let Some(ped_ref) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    let Some(target_ref) = (unsafe { entity_to_ref16_locked(target) }) else {
        return false;
    };
    let f: unsafe extern "win64" fn(*const EntityRef16, *const EntityRef16, u32, i32, i32, i32) =
        unsafe { std::mem::transmute(b + RVA_TASK_COMBAT_PED) };
    unsafe {
        f(
            &ped_ref,
            &target_ref,
            combat_flags,
            threat_flags,
            duration_ms.clamp(1_000, 120_000),
            0,
        )
    };
    true
}

/// Requests a named native PTFX asset (`STREAMING::REQUEST_NAMED_PTFX_ASSET` `0x0446_BB40`).
/// Must run on the script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn request_named_ptfx_asset_locked(asset_hash: u32) {
    let b = base();
    if b == 0 || asset_hash == 0 || !unsafe { has_current_script_handler_locked() } {
        return;
    }
    let f: unsafe extern "win64" fn(u32) = unsafe { std::mem::transmute(b + RVA_REQ_NAMED_PTFX) };
    unsafe { f(asset_hash) };
}

/// Queries whether a named native PTFX asset has finished streaming (`0x0446_CA30`).
/// Must run on the script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn has_named_ptfx_asset_loaded_locked(asset_hash: u32) -> bool {
    let b = base();
    if b == 0 || asset_hash == 0 || !unsafe { has_current_script_handler_locked() } {
        return false;
    }
    let f: unsafe extern "win64" fn(u32) -> u8 =
        unsafe { std::mem::transmute(b + RVA_HAS_NAMED_PTFX) };
    unsafe { f(asset_hash) != 0 }
}

/// Spawns a native non-looped PTFX effect at exact world coordinates (`0x03C2_1790` + `0x03C2_22E0`).
/// Both `pos` and `rot_deg` (Euler degrees) are 16-byte aligned as required by `vmovaps`.
/// Must run on the script thread under `RVA_NATIVES_LOCK`.
pub unsafe fn spawn_ptfx_at_coord_locked(
    asset_hash: u32,
    effect_hash: u32,
    pos: Vec3,
    rot_deg: Vec3,
    scale: f32,
) -> bool {
    let b = base();
    if b == 0
        || asset_hash == 0
        || effect_hash == 0
        || !pos.x.is_finite()
        || !pos.y.is_finite()
        || !pos.z.is_finite()
        || !unsafe { has_current_script_handler_locked() }
    {
        return false;
    }
    #[repr(C, align(16))]
    struct Vec4A([f32; 4]);
    let p4 = Vec4A([pos.x, pos.y, pos.z, 0.0]);
    let r4 = Vec4A([rot_deg.x, rot_deg.y, rot_deg.z, 0.0]);
    let use_asset: unsafe extern "win64" fn(u32) =
        unsafe { std::mem::transmute(b + RVA_USE_PTFX_ASSET) };
    let start_fx: unsafe extern "win64" fn(
        u32,
        *const [f32; 4],
        *const [f32; 4],
        f32,
        u8,
        u8,
        u8,
        u32,
    ) = unsafe { std::mem::transmute(b + RVA_START_PTFX_NL_COORD) };
    unsafe {
        use_asset(asset_hash);
        start_fx(effect_hash, &p4.0, &r4.0, scale, 0, 0, 0, 0);
    }
    true
}

// ============================================================================
// Native Club Shift Staff Clearing, Scenario Blocking & Trespass Authorization
// ============================================================================

/// Engine-verified `CScenarioBlockingAreas` flags (`bBlocksPeds | scenario/ambient/attraction`).
const SCENARIO_BLOCK_FLAGS_STAGE: u32 = 0xD7;
/// Player `CControlledZoneManager` target ignore (`[player_flags + 0x93] & 1`, `0x04EF_556C`).
const PED_CONFIG_FLAG_PLAYER_CZ_IGNORE: u32 = 1048;
/// `CRIME_TRESPASSING` bits in `*(u32*)(law_cfg + 0x18)` (`CanPedTrespass` `0x0301_9910`).
const CRIME_SUPPRESS_MASK_18: u32 = (1 << 16) | (1 << 18) | (1 << 19) | (1 << 31);
/// Trespass crime bit `0x38` in `*(u32*)(law_cfg + 0x1C)` (`0x0301_6C20`).
const CRIME_SUPPRESS_MASK_1C: u32 = 1 << 24;

/// Saved player trespass-suppression state from `*(usize*)(comp_33 + 0x1080)` so vanilla
/// crime behavior is restored identically on clock-out.
#[derive(Clone, Copy, Debug, Default)]
pub struct SavedPlayerTrespass {
    pub active: bool,
    pub law_cfg: usize,
    pub orig_mask_18: u32,
    pub orig_mask_1c: u32,
}

/// Fast entity-ID check matching the current local player ped (`[ped + 0x9C]`).
#[inline]
pub fn is_local_player_entity_id(entity_id: u32) -> bool {
    if entity_id == 0 {
        return false;
    }
    let Some(player) = local_player_ped() else {
        return false;
    };
    unsafe { rd::<u32>(player + 0x9C) == Some(entity_id) }
}

/// Enables native on-duty shift authorization for the local player:
/// 1. `PED_CONFIG_FLAG 1048 = 1` (exempts player from `CControlledZoneManager` security targeting).
/// 2. Suppresses `CRIME_TRESPASSING` bits in `comp_33 -> +0x1080` (leaves violent crimes untouched).
/// 3. Resets any active trespass countdown timer on `CWanted + 0x5510`.
pub fn enable_player_shift_authorization(player_ped: usize, saved: &mut SavedPlayerTrespass) {
    let b = base();
    if b == 0 || !speech_api_verified() || !is_ped_live(player_ped) {
        return;
    }
    let Some(eid) = (unsafe { rd::<u32>(player_ped + 0x9C) }) else {
        return;
    };
    unsafe {
        let set_flag: unsafe extern "win64" fn(usize, u32, u8) =
            std::mem::transmute(b + RVA_SET_PED_CONFIG_FLAG);
        set_flag(player_ped, PED_CONFIG_FLAG_PLAYER_CZ_IGNORE, 1);

        let get_comp33: unsafe extern "win64" fn(u32) -> usize =
            std::mem::transmute(b + RVA_GET_COMP_33);
        let comp33 = get_comp33(eid);
        if is_valid_ptr(comp33) {
            if let Some(law_cfg) = rd::<usize>(comp33 + 0x1080).filter(|&p| is_valid_ptr(p)) {
                let cur18 = rd::<u32>(law_cfg + 0x18).unwrap_or(0);
                let cur1c = rd::<u32>(law_cfg + 0x1C).unwrap_or(0);
                if !saved.active || saved.law_cfg != law_cfg {
                    saved.active = true;
                    saved.law_cfg = law_cfg;
                    saved.orig_mask_18 = cur18;
                    saved.orig_mask_1c = cur1c;
                    tracing::info!(
                        "intimacy[club]: enabled shift trespass auth (comp33={comp33:#x}, law_cfg={law_cfg:#x}, orig_18=0x{cur18:08X}, orig_1c=0x{cur1c:08X})"
                    );
                }
                wr::<u32>(law_cfg + 0x18, cur18 | CRIME_SUPPRESS_MASK_18);
                wr::<u32>(law_cfg + 0x1C, cur1c | CRIME_SUPPRESS_MASK_1C);
            }
        }

        let get_w: unsafe extern "win64" fn(u32) -> usize =
            std::mem::transmute(b + RVA_GET_WANTED_COMP);
        let wanted = get_w(eid);
        if is_valid_ptr(wanted) {
            let reset_sub: unsafe extern "win64" fn(usize) =
                std::mem::transmute(b + RVA_RESET_TRESPASS_SUBTRACKER);
            reset_sub(wanted + 0x5510);
        }
    }
}

/// Restores vanilla player trespassing and `CControlledZoneManager` targeting on clock-out.
pub fn disable_player_shift_authorization(player_ped: usize, saved: &mut SavedPlayerTrespass) {
    let b = base();
    if b == 0 || !speech_api_verified() {
        saved.active = false;
        saved.law_cfg = 0;
        return;
    }
    unsafe {
        if is_ped_live(player_ped) {
            let set_flag: unsafe extern "win64" fn(usize, u32, u8) =
                std::mem::transmute(b + RVA_SET_PED_CONFIG_FLAG);
            set_flag(player_ped, PED_CONFIG_FLAG_PLAYER_CZ_IGNORE, 0);
        }
        if saved.active && is_valid_ptr(saved.law_cfg) {
            let cur18 = rd::<u32>(saved.law_cfg + 0x18).unwrap_or(0);
            let cur1c = rd::<u32>(saved.law_cfg + 0x1C).unwrap_or(0);
            let rest18 =
                (cur18 & !CRIME_SUPPRESS_MASK_18) | (saved.orig_mask_18 & CRIME_SUPPRESS_MASK_18);
            let rest1c =
                (cur1c & !CRIME_SUPPRESS_MASK_1C) | (saved.orig_mask_1c & CRIME_SUPPRESS_MASK_1C);
            wr::<u32>(saved.law_cfg + 0x18, rest18);
            wr::<u32>(saved.law_cfg + 0x1C, rest1c);
            tracing::info!(
                "intimacy[club]: restored vanilla trespass bits (law_cfg={:#x}, 18=0x{:08X}, 1c=0x{:08X})",
                saved.law_cfg,
                rest18,
                rest1c
            );
        }
    }
    saved.active = false;
    saved.law_cfg = 0;
}

/// Verified jump/climb/vault `VolumeLock` bitmasks in `[CPlayerInfo + 0x1080] + 0x1C/+0x20`
/// (disjoint from `CRIME_SUPPRESS_MASK_1C = 1 << 24`).
pub const CLUB_STAGE_VL_WORD1_MASK: u32 = 0x0021_586E;
pub const CLUB_STAGE_VL_WORD2_MASK: u32 = 0x0024_0080;

/// Clears per-frame interior jump/climb ban flags on `CPedFlags` (`PCF_DisableJumping = 527`,
/// `PCF_DisableClimbing = 528`), `CPedIntelligence + 0x16D`, and `[CPlayerInfo + 0x1080] + 0x1C/+0x20`
/// while clocked into a club stage shift so the player can jump/climb onto the stage cleanly.
pub fn clear_player_jump_climb_ped_flags(player_ped: usize) {
    let b = base();
    if b == 0 || !speech_api_verified() || !is_ped_live(player_ped) {
        return;
    }
    let Some(eid) = (unsafe { rd::<u32>(player_ped + 0x9C) }) else {
        return;
    };
    unsafe {
        let get_flags: unsafe extern "win64" fn(u32) -> usize =
            std::mem::transmute(b + RVA_GET_PED_FLAGS);
        let flags = get_flags(eid);
        if is_valid_ptr(flags) {
            // PCF_DisableJumping = 527 (+0x51 / +0xDD bit 7)
            if let Some(v) = rd::<u8>(flags + 0x51) {
                if (v & 0x80) != 0 {
                    wr::<u8>(flags + 0x51, v & !0x80);
                }
            }
            if let Some(v) = rd::<u8>(flags + 0xDD) {
                if (v & 0x80) != 0 {
                    wr::<u8>(flags + 0xDD, v & !0x80);
                }
            }
            // PCF_DisableClimbing = 528 (+0x52 / +0xDE bit 0)
            if let Some(v) = rd::<u8>(flags + 0x52) {
                if (v & 0x01) != 0 {
                    wr::<u8>(flags + 0x52, v & !0x01);
                }
            }
            if let Some(v) = rd::<u8>(flags + 0xDE) {
                if (v & 0x01) != 0 {
                    wr::<u8>(flags + 0xDE, v & !0x01);
                }
            }
        }
        let get_intel: unsafe extern "win64" fn(u32) -> usize =
            std::mem::transmute(b + RVA_GET_PED_INTEL_EVENTS);
        let intel = get_intel(eid);
        if is_valid_ptr(intel) {
            // +0x16D bit 0 (climb disabled) & bit 2 (jump disabled)
            if let Some(v) = rd::<u8>(intel + 0x16D) {
                if (v & 0x05) != 0 {
                    wr::<u8>(intel + 0x16D, v & !0x05);
                }
            }
        }
        // Clear verified ped component 0x13 `+0x11 bit 7` (checked by JumpDisabledCheck 0x0433DD50
        // and ClimbDisabledCheck 0x0433DD10) and component 0x20 `+0x12 bit 2` (ClimbDisabledCheck
        // 0x0433DD28) so interior zones cannot suppress jump/climb on shift.
        let get_comp13: unsafe extern "win64" fn(u32) -> usize =
            std::mem::transmute(b + RVA_GET_COMP_13_JUMP_CLIMB);
        let comp13 = get_comp13(eid);
        if is_valid_ptr(comp13) {
            if let Some(v) = rd::<u8>(comp13 + 0x11) {
                if (v & 0x80) != 0 {
                    wr::<u8>(comp13 + 0x11, v & !0x80);
                }
            }
        }
        let get_comp20: unsafe extern "win64" fn(u32) -> usize =
            std::mem::transmute(b + RVA_GET_PED_EVENT_BLOCKING_COMP);
        let comp20 = get_comp20(eid);
        if is_valid_ptr(comp20) {
            if let Some(v) = rd::<u8>(comp20 + 0x12) {
                if (v & 0x04) != 0 {
                    wr::<u8>(comp20 + 0x12, v & !0x04);
                }
            }
        }
        // Also strip jump/climb VolumeLock bits immediately on `[CPlayerInfo + 0x1080]`
        let get_comp33: unsafe extern "win64" fn(u32) -> usize =
            std::mem::transmute(b + RVA_GET_COMP_33);
        let comp33 = get_comp33(eid);
        if is_valid_ptr(comp33) {
            if let Some(vl) = rd::<usize>(comp33 + 0x1080).filter(|&p| is_valid_ptr(p)) {
                let w1 = rd::<u32>(vl + 0x1C).unwrap_or(0);
                let w2 = rd::<u32>(vl + 0x20).unwrap_or(0);
                if (w1 & CLUB_STAGE_VL_WORD1_MASK) != 0 {
                    wr::<u32>(vl + 0x1C, w1 & !CLUB_STAGE_VL_WORD1_MASK);
                }
                if (w2 & CLUB_STAGE_VL_WORD2_MASK) != 0 {
                    wr::<u32>(vl + 0x20, w2 & !CLUB_STAGE_VL_WORD2_MASK);
                }
                // Clear `[CPlayerInfo + 0x1080] + 0x101 bit 7` written by `ApplyBlockingVolumePushOut` (`0x00BF_8FA4`).
                if let Some(b101) = rd::<u8>(vl + 0x101) {
                    if (b101 & 0x80) != 0 {
                        wr::<u8>(vl + 0x101, b101 & !0x80);
                    }
                }
            }
        }
    }
}

/// Returns `Some(cz_hash)` if `ped` is registered in a `CControlledZone` staff/worker roster
/// (`0x04BE_87A0`), or `None` for regular patrons.
pub fn ped_cz_staff_roster_hash_native(ped: usize) -> Option<u32> {
    let b = base();
    if b == 0 || !speech_api_verified() || !is_ped_live(ped) || local_player_ped() == Some(ped) {
        return None;
    }
    let eid = unsafe { rd::<u32>(ped + 0x9C) }?;
    unsafe {
        let is_roster: unsafe extern "win64" fn(usize, u32) -> u8 =
            std::mem::transmute(b + RVA_IS_PED_IN_CZ_ROSTER);
        let get_3b: unsafe extern "win64" fn(u32) -> usize =
            std::mem::transmute(b + RVA_GET_COMP_3B_PED_CZ);
        let comp_3b = get_3b(eid);
        if is_valid_ptr(comp_3b) {
            let staff_cz = rd::<u32>(comp_3b + 0x108).unwrap_or(0);
            if staff_cz != 0 && is_roster(ped, staff_cz) != 0 {
                return Some(staff_cz);
            }
        }
        let get_cz: unsafe extern "win64" fn(usize) -> u32 =
            std::mem::transmute(b + RVA_GET_PED_CZ_HASH);
        let vol_cz = get_cz(ped);
        if vol_cz != 0 && is_roster(ped, vol_cz) != 0 {
            return Some(vol_cz);
        }
    }
    None
}

/// Clears a `CControlledZone`'s alert/lockdown flag (`0x04BD_F660(cz_hash, 0)`).
pub fn clear_cz_group_alert_native(cz_hash: u32) {
    let b = base();
    if b == 0 || !speech_api_verified() || cz_hash == 0 {
        return;
    }
    unsafe {
        let set_alert: unsafe extern "win64" fn(u32, u8) =
            std::mem::transmute(b + RVA_SET_CZ_GROUP_ALERTED);
        set_alert(cz_hash, 0);
    }
}

/// Cleanly silences & removes an ambient stage worker NPC via `StopCurrentPlayingSpeech`
/// (`0x03CE_A820`) + `SafeDestroyPed_Core` (`0x01A2_3380`), which unregisters their
/// `CScenarioPoint` and `CControlledZone` roster slot and queues atomic destruction without
/// touching mission or player peds.
pub fn dismiss_ambient_ped_native(ped: usize) -> bool {
    let b = base();
    if b == 0 || !speech_api_verified() || !is_ped_live(ped) || local_player_ped() == Some(ped) {
        return false;
    }
    unsafe {
        let stop_speech: unsafe extern "win64" fn(usize) =
            std::mem::transmute(b + RVA_STOP_CURRENT_PLAYING_SPEECH);
        stop_speech(ped);
        let destroy_ped: unsafe extern "win64" fn(usize) -> u8 =
            std::mem::transmute(b + RVA_SAFE_DESTROY_PED_CORE);
        destroy_ped(ped) != 0
    }
}

/// Registers a native `CScenarioBlockingAreas` AABB (`0x02CE_FA90`, flags `0xD7`) scoped tightly
/// to the stage so ambient stage dancers do not respawn mid-shift while club patrons stay active.
pub fn add_scenario_blocking_area_native(min: Vec3, max: Vec3) -> i32 {
    let b = base();
    if b == 0
        || !speech_api_verified()
        || !min.x.is_finite()
        || !min.y.is_finite()
        || !min.z.is_finite()
        || !max.x.is_finite()
        || !max.y.is_finite()
        || !max.z.is_finite()
    {
        return -1;
    }
    #[repr(C, align(16))]
    struct Vec4A([f32; 4]);
    let lo = Vec4A([min.x.min(max.x), min.y.min(max.y), min.z.min(max.z), 0.0]);
    let hi = Vec4A([min.x.max(max.x), min.y.max(max.y), min.z.max(max.z), 0.0]);
    let flags = SCENARIO_BLOCK_FLAGS_STAGE;
    unsafe {
        let add_area: unsafe extern "win64" fn(*const Vec4A, *const Vec4A, *const u32) -> i32 =
            std::mem::transmute(b + RVA_ADD_SCENARIO_BLOCKING_AABB);
        add_area(&lo, &hi, &flags)
    }
}

/// Removes a previously registered native `CScenarioBlockingAreas` handle (`0x058C_A8C0`),
/// restoring normal ambient stage spawning immediately on clock-out.
pub fn remove_scenario_blocking_area_native(handle: i32) {
    let b = base();
    if b == 0 || !speech_api_verified() || handle < 0 {
        return;
    }
    unsafe {
        let remove_area: unsafe extern "win64" fn(i32) =
            std::mem::transmute(b + RVA_REMOVE_SCENARIO_BLOCKING_AREA);
        remove_area(handle);
    }
}

/// Verified build 1.0.2.1 `PAD::SET_CONTROL_SHAKE` (`0x04BD_F010`) — routes standard controller
/// vibration through the engine's `ioPad` / Vodka rumble bridge for Xbox, Bluetooth DualSense,
/// DualShock 4, and any non-USB-HD controller.
const RVA_SET_PAD_SHAKE: usize = 0x04BD_F010;
const ENTRY_SET_PAD_SHAKE: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x41, 0x81, 0xF8, 0x00];
static PAD_SHAKE_VERIFIED: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub fn set_pad_shake(pad_idx: i32, duration_ms: i32, intensity: i32) {
    let b = base();
    if b == 0 || intensity <= 0 {
        return;
    }
    let state = PAD_SHAKE_VERIFIED.load(Ordering::Acquire);
    let ok = if state != 0 {
        state == 2
    } else {
        let matched = unsafe {
            let ptr = (b + RVA_SET_PAD_SHAKE) as *const u8;
            is_valid_ptr(ptr as usize)
                && std::slice::from_raw_parts(ptr, ENTRY_SET_PAD_SHAKE.len()) == ENTRY_SET_PAD_SHAKE
        };
        PAD_SHAKE_VERIFIED.store(if matched { 2 } else { 1 }, Ordering::Release);
        matched
    };
    if !ok {
        return;
    }
    let f: unsafe extern "win64" fn(i32, i32, i32) =
        unsafe { std::mem::transmute(b + RVA_SET_PAD_SHAKE) };
    unsafe { f(pad_idx, duration_ms.clamp(10, 500), intensity.clamp(0, 255)) };
}

/// Scripted ped sweat override via the title's own `PED::SET_PED_SWEAT` native handler
/// (`0x1404BDA790`, hash `0xA69C82E0D84FBFA0`), dispatched through VISE's `invoke_native` on
/// the active script thread. The native takes a 16-byte `EntityRef16` handle (two 64-bit slots)
/// and an IEEE-754 `f32` sweat level; Delights Show Night uses `40/70/100` for visible dance
/// sweat. Negative `sweat` calls `PED::_CLEAR_PED_SWEAT` to restore automatic sweating.
/// Must run inside VISE's script tick (`on_vise_tick`) WITHOUT `RVA_NATIVES_LOCK`: VISE supplies
/// the native call frame itself, and acquiring the game's native lock there inverts lock order.
pub unsafe fn set_ped_sweat_native(ped: usize, sweat: f32) -> bool {
    let b = base();
    if b == 0 || !is_ped_live(ped) || !check_bytes(b + RVA_SET_PED_SWEAT, ENTRY_SET_PED_SWEAT) {
        return false;
    }
    let Some(r) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    if sweat < 0.0 {
        crate::vise::call_game_native(NATIVE_CLEAR_PED_SWEAT, &[r.0[0], r.0[1]]).is_ok()
    } else {
        crate::vise::call_game_native(
            NATIVE_SET_PED_SWEAT,
            &[r.0[0], r.0[1], sweat.to_bits() as u64],
        )
        .is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READWRITE, PAGE_NOACCESS, VirtualAlloc,
        VirtualProtect,
    };

    #[test]
    fn detects_all_supported_external_detour_shapes_and_rejects_garbage() {
        let page = unsafe {
            VirtualAlloc(
                std::ptr::null(),
                0x1000,
                MEM_COMMIT | MEM_RESERVE,
                PAGE_EXECUTE_READWRITE,
            )
        };
        assert!(!page.is_null());
        let base = page as usize;

        unsafe {
            // Executable dummy destination (`ret`) at +0x800.
            let dest = base + 0x800;
            *(dest as *mut u8) = 0xC3;

            // 1) E9 rel32 at +0x100 -> +0x800.
            let t_e9 = base + 0x100;
            let rel = i32::try_from(dest as i64 - (t_e9 + 5) as i64).unwrap();
            *(t_e9 as *mut u8) = 0xE9;
            std::ptr::copy_nonoverlapping(rel.to_le_bytes().as_ptr(), (t_e9 + 1) as *mut u8, 4);
            assert_eq!(detect_external_detour_kind(t_e9), Some(("E9 rel32", dest)));

            // 2) FF 25 00 00 00 00 <u64> at +0x200 -> +0x800.
            let t_ff25 = base + 0x200;
            std::ptr::copy_nonoverlapping([0xFF, 0x25, 0, 0, 0, 0].as_ptr(), t_ff25 as *mut u8, 6);
            std::ptr::copy_nonoverlapping(
                (dest as u64).to_le_bytes().as_ptr(),
                (t_ff25 + 6) as *mut u8,
                8,
            );
            assert_eq!(
                detect_external_detour_kind(t_ff25),
                Some(("FF25 abs", dest))
            );

            // 3) FF 25 <rip32> at +0x300 reading pointer slot at +0x380 -> +0x800.
            let t_rip = base + 0x300;
            let slot = base + 0x380;
            (slot as *mut u64).write_unaligned(dest as u64);
            let disp = i32::try_from(slot as i64 - (t_rip + 6) as i64).unwrap();
            *(t_rip as *mut u8) = 0xFF;
            *((t_rip + 1) as *mut u8) = 0x25;
            std::ptr::copy_nonoverlapping(disp.to_le_bytes().as_ptr(), (t_rip + 2) as *mut u8, 4);
            assert_eq!(detect_external_detour_kind(t_rip), Some(("FF25 rip", dest)));

            // 4) 48 B8 <u64> FF E0 at +0x400 -> +0x800.
            let t_mov = base + 0x400;
            *(t_mov as *mut u8) = 0x48;
            *((t_mov + 1) as *mut u8) = 0xB8;
            std::ptr::copy_nonoverlapping(
                (dest as u64).to_le_bytes().as_ptr(),
                (t_mov + 2) as *mut u8,
                8,
            );
            *((t_mov + 10) as *mut u8) = 0xFF;
            *((t_mov + 11) as *mut u8) = 0xE0;
            assert_eq!(
                detect_external_detour_kind(t_mov),
                Some(("mov rax; jmp rax", dest))
            );

            // 5) EB F9 hotpatch at +0x505 -> E9 at +0x500 -> +0x800.
            let pre = base + 0x500;
            let t_hot = base + 0x505;
            let hrel = i32::try_from(dest as i64 - (pre + 5) as i64).unwrap();
            *(pre as *mut u8) = 0xE9;
            std::ptr::copy_nonoverlapping(hrel.to_le_bytes().as_ptr(), (pre + 1) as *mut u8, 4);
            *(t_hot as *mut u8) = 0xEB;
            *((t_hot + 1) as *mut u8) = 0xF9;
            assert_eq!(
                detect_external_detour_kind(t_hot),
                Some(("EB F9 hotpatch", dest))
            );

            // 6) Normal non-detour prologue at +0x600 must NOT match.
            let t_norm = base + 0x600;
            std::ptr::copy_nonoverlapping(
                ENTRY_REQ_APPLY.as_ptr(),
                t_norm as *mut u8,
                ENTRY_REQ_APPLY.len(),
            );
            assert_eq!(detect_external_detour_kind(t_norm), None);

            // 7) E9 jumping to unmapped/invalid target must NOT match.
            let t_bad_e9 = base + 0x700;
            *(t_bad_e9 as *mut u8) = 0xE9;
            std::ptr::copy_nonoverlapping(
                0x7000_0000i32.to_le_bytes().as_ptr(),
                (t_bad_e9 + 1) as *mut u8,
                4,
            );
            assert_eq!(detect_external_detour_kind(t_bad_e9), None);

            // 8) FF 25 pointing to NOACCESS page must NOT match.
            let noacc = VirtualAlloc(
                std::ptr::null(),
                0x1000,
                MEM_COMMIT | MEM_RESERVE,
                PAGE_EXECUTE_READWRITE,
            );
            assert!(!noacc.is_null());
            let mut old = 0u32;
            VirtualProtect(noacc, 0x1000, PAGE_NOACCESS, &mut old);
            let t_noacc = base + 0x740;
            std::ptr::copy_nonoverlapping([0xFF, 0x25, 0, 0, 0, 0].as_ptr(), t_noacc as *mut u8, 6);
            std::ptr::copy_nonoverlapping(
                (noacc as u64).to_le_bytes().as_ptr(),
                (t_noacc + 6) as *mut u8,
                8,
            );
            assert_eq!(detect_external_detour_kind(t_noacc), None);
        }
    }
}
