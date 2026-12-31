//! Read-only story/ownership checks for automatic approaches on 1.0.2.1.
//! Mirrors the reference VIHook mission.h, world.cpp, index.inc and native Context ABI.
//! Keep this local to automatic offers. Manual interactions have their own rules.
use crate::runtime::rva::{self, EntityRef16};
use std::sync::OnceLock;
use windows_sys::Win32::System::{
    Diagnostics::Debug::ReadProcessMemory, Threading::GetCurrentProcess,
};

const STAMP: u32 = 0x6af783d4;
const IMAGE_SIZE: u32 = 0xb06d000;
const STORY_FLAG: usize = 0x9e40e38;
const MISSION: usize = 0x3c0d820;
const OWNER: usize = 0x3c0a820;
const SIGNATURES: &[(usize, &[u8])] = &[
    (
        0x3e95de0,
        &[
            56, 13, 82, 176, 250, 5, 116, 6, 136, 13, 74, 176, 250, 5, 195,
        ],
    ),
    (
        rva::RVA_ENTITY_TO_REF16,
        &[
            65, 86, 86, 87, 83, 72, 131, 236, 56, 197, 248, 87, 192, 72, 137, 214,
        ],
    ),
    (
        MISSION,
        &[
            86, 87, 72, 131, 236, 56, 131, 121, 16, 0, 72, 137, 206, 120, 60, 72,
        ],
    ),
    (MISSION + 80, &0xB24B442EEC7E6F09u64.to_le_bytes()),
    (
        OWNER,
        &[
            86, 87, 72, 131, 236, 56, 131, 121, 16, 0, 72, 137, 206, 120, 59, 72,
        ],
    ),
    (OWNER + 79, &0x5B4D4934A2E49B9Eu64.to_le_bytes()),
];

fn read(base: usize, offset: usize, out: &mut [u8]) -> bool {
    let Some(addr) = base.checked_add(offset) else {
        return false;
    };
    let mut copied = 0;
    unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            addr as _,
            out.as_mut_ptr().cast(),
            out.len(),
            &mut copied,
        ) != 0
            && copied == out.len()
    }
}

fn layout_matches(mut get: impl FnMut(usize, &mut [u8]) -> bool) -> bool {
    let mut word = [0u8; 4];
    if !get(0x3c, &mut word) {
        return false;
    }
    let pe = u32::from_le_bytes(word) as usize;
    if !(0x40..=0x1000).contains(&pe)
        || !get(pe, &mut word)
        || &word != b"PE\0\0"
        || !get(pe + 8, &mut word)
        || u32::from_le_bytes(word) != STAMP
        || !get(pe + 0x50, &mut word)
        || u32::from_le_bytes(word) != IMAGE_SIZE
    {
        return false;
    }
    SIGNATURES.iter().all(|&(offset, signature)| {
        let mut buf = [0; 16];
        let bytes = &mut buf[..signature.len()];
        get(offset, bytes) && bytes == signature
    })
}

fn story_clear(flag: Option<u8>) -> bool {
    flag == Some(0)
}

pub(crate) fn free_roam() -> bool {
    static VERIFIED: OnceLock<usize> = OnceLock::new();
    let base = rva::base();
    if base == 0 {
        return false;
    }
    let verified = VERIFIED.get_or_init(|| {
        if layout_matches(|offset, dst| {
            (offset < 0x2000 || rva::is_committed_exec(base + offset, dst.len()))
                && read(base, offset, dst)
        }) {
            tracing::info!("intimacy/ambient: verified story and actor checks");
            base
        } else {
            tracing::warn!("intimacy/ambient: unknown game layout, automatic offers disabled");
            0
        }
    });
    let mut flag = [0xff];
    if *verified != base {
        return false;
    }
    let clear = story_clear(read(base, STORY_FLAG, &mut flag).then_some(flag[0]));
    static LAST: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(2);
    if LAST.swap(clear as u8, std::sync::atomic::Ordering::Relaxed) != clear as u8 {
        tracing::info!("intimacy/ambient: free roam={clear} story_flag={}", flag[0]);
    }
    clear
}

#[repr(C, align(32))]
struct Slots([u64; 64]);
#[repr(C, align(32))]
struct Context {
    args: *mut u64,
    result: *mut u64,
    count: i32,
    reserved: [u32; 59],
}

// Both queries consume a 128-bit entity ref and return one scalar. Sentinel
// output makes an unwritten result fail closed even if the native returns early.
unsafe fn query_locked(at: usize, id: EntityRef16) -> u32 {
    let mut args = Slots([0; 64]);
    args.0[..2].copy_from_slice(&id.0);
    let mut result = Slots([0; 64]);
    result.0[0] = u64::MAX;
    let mut context = Context {
        args: args.0.as_mut_ptr(),
        result: result.0.as_mut_ptr(),
        count: 2,
        reserved: [0; 59],
    };
    let query: unsafe extern "system" fn(*mut Context) = unsafe { std::mem::transmute(at) };
    unsafe { query(&mut context) };
    result.0[0] as u32
}

fn unowned(id: EntityRef16, mut query: impl FnMut(usize) -> u32) -> bool {
    id.0.iter()
        .all(|&x| x != 0 && x as u32 != u32::MAX && (x >> 32) as u32 != u32::MAX)
        && query(MISSION) as u8 == 0
        && query(OWNER) == 0
}

/// Script thread only, with the native lock held and the pool handle checked.
pub(crate) unsafe fn unowned_locked(ped: usize) -> bool {
    let base = rva::base();
    // Match the reference VIHook enumeration mode (0) for existing world entities.
    let convert: unsafe extern "system" fn(usize, *mut EntityRef16, u32) =
        unsafe { std::mem::transmute(base + rva::RVA_ENTITY_TO_REF16) };
    let mut id = EntityRef16::default();
    unsafe { convert(ped, &mut id, 0) };
    unowned(id, |offset| unsafe { query_locked(base + offset, id) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_unknown_or_unreadable_story_flag_blocks_offers() {
        assert!(story_clear(Some(0)));
        assert!(!story_clear(None));
        for flag in 1..=255 {
            assert!(!story_clear(Some(flag)));
        }
    }
}
