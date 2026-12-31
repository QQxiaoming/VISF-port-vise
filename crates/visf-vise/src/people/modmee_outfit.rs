//! Unilateral coexistence arbitration with Modmee's dress gate (`0x02778520`).
//!
//! When `modmee.asi` is loaded, it front-chains its `APPLY_OUTFIT` stub ahead of ours, so its
//! `gt_body` / `wheel_sample` / `wheel_answer` run *before* our `hook_apply_outfit` can veto a
//! re-dress. Modmee also installs custom layered garments directly into the ped's comp pool
//! (e.g. `slot 0xe067789f item 0x6df76a12`), which the game's `REQ_ADD` path cannot re-create.
//!
//! Two independent outfit controllers writing to the same `CPed` have no fixed point: our
//! `restore_snapshot` tries to re-add `6df76a12` every ~460 ms, Modmee's wheel swaps it against
//! the native game items every ~250 ms, and the body visibly flickers for the whole scene.
//!
//! This module gives VISF a single-owner handoff without touching Modmee:
//!
//! 1. **Record the foreign look**: whenever Modmee's `APPLY_OUTFIT` succeeds, capture the exact
//!    12-byte Look12 token plus call arguments. At restore time we can replay that token once via
//!    `ORIG_APPLY_OUTFIT` (with `ALLOW_OUTFIT_APPLY`), restoring Modmee's complete modified
//!    outfit atomically instead of reconstructing it piece by piece.
//! 2. **Quarantine unrestorable items per item**: if no token is available (or the look changed),
//!    track missing/ping-ponging items across restore polls. Quarantine is keyed by `(ped, item)`
//!    rather than by the whole batch signature, so Modmee changing other items between polls
//!    cannot reset the counter. Quarantined items are dropped from our restore snapshot and
//!    delegated to Modmee's dress gate.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

/// A 32-byte outfit-change descriptor passed by value on the stack of `APPLY_OUTFIT`.
pub(crate) type OutfitDescriptor = [u64; 4];

/// A recorded successful `APPLY_OUTFIT` call from Modmee's dress gate.
///
/// `APPLY_OUTFIT` (`0x02778520`) has **eight** Win64 arguments: `rcx=ped`, `rdx=Look12*`,
/// full `r8=mode`, `r9=a4`, and four stack arguments `a5..a8` at `entry_rsp+0x28..+0x40`
/// (the Win64 shadow space occupies `entry_rsp+0x08..+0x20`). `a5` is the outfit-record
/// token that `dressgate.inc::gt_fits_raw` validates against `record_of(look12)+0x3D8`,
/// `a6` is the optional change list, and `a7`/`a8` point to two 32-byte descriptors that
/// the game copies onto its local stack (`[rsp+0x180]` / `[rsp+0x188]`) and passes to
/// `0x01B880F0`, which calls the function pointer at descriptor `+0x10`.
///
/// The two descriptors are captured **by value** at call time: the caller's stack buffers
/// are transient, so replaying a saved pointer would read a stale/dangling stack slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ModmeeLook {
    pub(crate) ped: usize,
    pub(crate) words: [u32; 3],
    pub(crate) mode: usize,
    pub(crate) a4: usize,
    pub(crate) token: usize,
    pub(crate) change_list: usize,
    pub(crate) desc_a7: Option<OutfitDescriptor>,
    pub(crate) desc_a8: Option<OutfitDescriptor>,
    pub(crate) captured_ms: u64,
}

#[derive(Clone, Copy, Debug)]
struct ItemState {
    first_missing_ms: u64,
    missing_polls: u8,
    flip_count: u8,
    last_present: bool,
}

static LOOKS: Mutex<Vec<ModmeeLook>> = Mutex::new(Vec::new());
static REPLAYED: Mutex<Vec<(usize, u64)>> = Mutex::new(Vec::new());
static ITEM_STATES: Mutex<Vec<(usize, u32, ItemState)>> = Mutex::new(Vec::new());
static QUARANTINED: Mutex<Vec<(usize, u32)>> = Mutex::new(Vec::new());

const MAX_LOOKS: usize = 8;
const LOOK_MAX_AGE_MS: u64 = 600_000;
const MISSING_POLL_LIMIT: u8 = 2;
const MISSING_WINDOW_MS: u64 = 700;
const FLIP_LIMIT: u8 = 3;
const FLIP_WINDOW_MS: u64 = 6_000;

/// True once `modmee.asi` is present in the process. Checked lazily at runtime because the
/// default lexicographic load order puts Modmee after us.
pub(crate) fn modmee_loaded() -> bool {
    static SEEN: AtomicBool = AtomicBool::new(false);
    if SEEN.load(Ordering::Relaxed) {
        return true;
    }
    let handle = unsafe {
        windows_sys::Win32::System::LibraryLoader::GetModuleHandleA(b"modmee.asi\0".as_ptr())
    };
    if !handle.is_null() {
        SEEN.store(true, Ordering::Release);
        true
    } else {
        false
    }
}

/// Records a successful foreign `APPLY_OUTFIT` while Modmee is loaded. Only non-ours applies
/// are recorded: our own `REQ_ADD` completions pass `ALLOW_OUTFIT_APPLY` and carry the partial
/// native clothing list, not Modmee's look.
pub(crate) fn note_foreign_apply(
    ped: usize,
    appearance: usize,
    mode: usize,
    a4: usize,
    token: usize,
    change_list: usize,
    desc_a7_ptr: usize,
    desc_a8_ptr: usize,
    now_ms: u64,
    preserve_existing: bool,
) {
    if !modmee_loaded() || ped == 0 || appearance == 0 {
        return;
    }
    let Some(words) = (unsafe { crate::runtime::rva::rd::<[u32; 3]>(appearance) }) else {
        return;
    };
    if words == [0, 0, 0] {
        return;
    }
    let desc_a7 = crate::runtime::rva::is_committed_read(desc_a7_ptr, 32)
        .then(|| unsafe { crate::runtime::rva::rd::<OutfitDescriptor>(desc_a7_ptr) })
        .flatten();
    let desc_a8 = crate::runtime::rva::is_committed_read(desc_a8_ptr, 32)
        .then(|| unsafe { crate::runtime::rva::rd::<OutfitDescriptor>(desc_a8_ptr) })
        .flatten();
    let look = ModmeeLook {
        ped,
        words,
        mode,
        a4,
        token,
        change_list,
        desc_a7,
        desc_a8,
        captured_ms: now_ms,
    };
    store_look(look, preserve_existing);
}

fn store_look(mut look: ModmeeLook, preserve_existing: bool) {
    // A valid look is the only currency of both replay and quarantine; never let a malformed
    // foreign APPLY_OUTFIT overwrite a good record (e.g. r8/mode == -1).
    if !replay_token_valid(&look) {
        return;
    }
    // `arm_look_replay` re-arms a look captured at flow entry. Its original `captured_ms` can be
    // older than LOOK_MAX_AGE_MS by the time the flow exits, which would make `current_look`
    // (and therefore `is_managed_ped`) return false right when restore arbitration is needed.
    // Refresh the age whenever we (re-)store a look.
    look.captured_ms = crate::now_ms();
    let Ok(mut looks) = LOOKS.lock() else { return };
    if let Some(entry) = looks.iter_mut().find(|l| l.ped == look.ped) {
        // While our strip/keep-stripped lock is active, Modmee's dress gate sees our REQ_ADD
        // removals as a new game outfit and shrinks its "kept ready" wardrobe list. Never let
        // that shrunken look overwrite the complete look captured before the strip, or the
        // third outfit option would replay a look without the custom garments.
        if preserve_existing {
            return;
        }
        *entry = look;
    } else {
        if looks.len() >= MAX_LOOKS {
            looks.remove(0);
        }
        looks.push(look);
    }
    if let Ok(mut replayed) = REPLAYED.lock() {
        replayed.retain(|(p, _)| *p != look.ped);
    }
}

/// Last successful Modmee look token for `ped` (unchanged while `ped` is inside a VISF flow).
pub(crate) fn current_look(ped: usize) -> Option<ModmeeLook> {
    let now_ms = crate::now_ms();
    LOOKS
        .lock()
        .ok()?
        .iter()
        .find(|l| {
            l.ped == ped
                && now_ms.saturating_sub(l.captured_ms) <= LOOK_MAX_AGE_MS
                && replay_token_valid(l)
        })
        .copied()
}

/// True when an external editor actually owns `ped`'s Look12 wardrobe.
///
/// Modmee's dress gate manages the story protagonists (Lucia and Jason, plus their in-world
/// copies) whose `APPLY_OUTFIT` it has driven. Street-client / date-companion NPCs have no
/// recorded Look12; quarantining their garments and "delegating" them to Modmee would silently
/// drop those items forever, because Modmee never re-dresses those peds. Only ped-level look
/// arbitration (replay + quarantine) when a valid look exists for that exact ped.
#[inline]
pub(crate) fn is_managed_ped(ped: usize) -> bool {
    ped != 0 && modmee_loaded() && current_look(ped).is_some()
}

/// True when Modmee has ever driven this ped's Look12 wardrobe, even if the recorded token aged
/// out. Used only for per-item quarantine arbitration: once the token is expired we must not
/// replay a stale look, but we still must arbitrate `REQ_ADD` vs Modmee's dress gate so a
/// ping-ponging garment cannot keep `restore_snapshot` retrying forever.
#[inline]
pub(crate) fn has_recorded_look(ped: usize) -> bool {
    if ped == 0 || !modmee_loaded() {
        return false;
    }
    LOOKS
        .lock()
        .ok()
        .is_some_and(|looks| looks.iter().any(|l| l.ped == ped))
}

/// Re-arms the exact Modmee look recorded at flow entry so the restore poll replays it once
/// atomically when the flow exits.
pub(crate) fn arm_look_replay(look: ModmeeLook) {
    if !modmee_loaded() || !replay_token_valid(&look) {
        return;
    }
    store_look(look, false);
}

/// Last successful Modmee look token for `ped`, replayed at most once per restore cycle.
/// A fresh foreign `APPLY_OUTFIT` or `clear_ped_state` re-arms the replay.
pub(crate) fn take_look_replay(ped: usize, now_ms: u64) -> Option<ModmeeLook> {
    if !modmee_loaded() {
        return None;
    }
    let mut replayed = REPLAYED.lock().ok()?;
    if replayed
        .iter()
        .any(|(p, at)| *p == ped && now_ms.saturating_sub(*at) <= LOOK_MAX_AGE_MS)
    {
        return None;
    }
    let look = LOOKS
        .lock()
        .ok()?
        .iter()
        .find(|l| l.ped == ped && now_ms.saturating_sub(l.captured_ms) <= LOOK_MAX_AGE_MS)
        .copied()?;
    replayed.retain(|(p, _)| *p != ped);
    replayed.push((ped, now_ms));
    Some(look)
}

/// A descriptor's `+0x10` slot is called by `0x01B880F0`; `-1` / non-canonical pointers
/// fault the VISE tick and get the plugin quarantined. `0` means "no callback" — several
/// game callers zero the descriptor with `vmovups` and rely on `0x01B88100`/`0x01B88163`
/// to skip the call, so `0` must be allowed.
fn callback_valid(callback: u64) -> bool {
    callback == 0 || (callback >= 0x1_0000 && callback < 0x0000_8000_0000_0000)
}

pub(crate) fn descriptor_valid(desc: &Option<OutfitDescriptor>) -> bool {
    let Some(d) = desc else { return false };
    callback_valid(d[2])
}

/// Guards `APPLY_OUTFIT` replay against sentinel stack arguments and corrupted descriptors.
/// `token == 0` is legitimate (one game caller passes `0`); a `-1` token or a descriptor
/// whose `+0x10` callback is `-1` faults inside the dress routine and gets VISE to quarantine
/// the whole plugin.
pub(crate) fn replay_token_valid(look: &ModmeeLook) -> bool {
    look.words != [0, 0, 0]
        && look.mode != usize::MAX
        && look.token != usize::MAX
        && look.change_list != usize::MAX
        && descriptor_valid(&look.desc_a7)
        && descriptor_valid(&look.desc_a8)
}

/// Guards live `APPLY_OUTFIT` forwarding against ABI-broken stack arguments before they
/// reach the game's dressing routine. Checks the descriptor callback at `+0x10` directly so
/// a `-1` function pointer can never be reached.
pub(crate) fn foreign_apply_args_sane(
    token: usize,
    change_list: usize,
    desc_a7_ptr: usize,
    desc_a8_ptr: usize,
) -> bool {
    let (Some(cb7), Some(cb8)) = (desc_a7_ptr.checked_add(0x10), desc_a8_ptr.checked_add(0x10))
    else {
        return false;
    };
    token != usize::MAX
        && change_list != usize::MAX
        && crate::runtime::rva::is_committed_read(cb7, 8)
        && crate::runtime::rva::is_committed_read(cb8, 8)
        && unsafe {
            crate::runtime::rva::rd::<u64>(cb7).is_some_and(callback_valid)
                && crate::runtime::rva::rd::<u64>(cb8).is_some_and(callback_valid)
        }
}

/// Items previously quarantined as Modmee-owned (not restorable through `REQ_ADD`).
pub(crate) fn quarantined_items(ped: usize) -> Vec<u32> {
    let Ok(q) = QUARANTINED.lock() else {
        return Vec::new();
    };
    q.iter()
        .filter(|(p, _)| *p == ped)
        .map(|(_, item)| *item)
        .collect()
}

/// Observes one `enforce_keep_stripped` restore poll for `ped` and quarantines any snapshot item
/// that stays unattached or oscillates worn <-> missing (the Modmee wheel ping-pong).
///
/// `snapshot_pieces` / `current_pieces` are `(item, normalized_variant)` pairs so that a Modmee
/// dress-gate variant swap counts as "missing" too — otherwise `REQ_ADD` would re-add the piece
/// forever while this poll believed it was already present.
pub(crate) fn observe_restore_poll(
    ped: usize,
    snapshot_pieces: &[(u32, u32)],
    current_pieces: &[(u32, u32)],
    now_ms: u64,
) -> Vec<u32> {
    if ped == 0 || snapshot_pieces.is_empty() {
        return Vec::new();
    }
    let mut quarantined_now = Vec::new();
    let Ok(mut states) = ITEM_STATES.lock() else {
        return quarantined_now;
    };
    states.retain(|(p, _, state)| {
        *p != ped || now_ms.saturating_sub(state.first_missing_ms.max(1)) <= FLIP_WINDOW_MS * 2
    });
    for &(item, variant) in snapshot_pieces {
        let present = current_pieces
            .iter()
            .any(|&(worn_item, worn_variant)| worn_item == item && worn_variant == variant);
        let entry = states
            .iter_mut()
            .find(|(p, i, _)| *p == ped && *i == item)
            .map(|(_, _, s)| s);
        let state = match entry {
            Some(s) => s,
            None => {
                states.push((
                    ped,
                    item,
                    ItemState {
                        first_missing_ms: now_ms,
                        missing_polls: 0,
                        flip_count: 0,
                        last_present: present,
                    },
                ));
                states.last_mut().map(|(_, _, s)| s).unwrap()
            }
        };
        if !present {
            if state.first_missing_ms == 0 {
                state.first_missing_ms = now_ms;
            }
            state.missing_polls = state.missing_polls.saturating_add(1);
        } else {
            if !state.last_present
                && now_ms.saturating_sub(state.first_missing_ms.max(1)) <= FLIP_WINDOW_MS
            {
                state.flip_count = state.flip_count.saturating_add(1);
            }
            if state.flip_count == 0 {
                state.missing_polls = 0;
            }
        }
        state.last_present = present;
        let stuck = state.missing_polls >= MISSING_POLL_LIMIT
            && now_ms.saturating_sub(state.first_missing_ms) >= MISSING_WINDOW_MS;
        let oscillating = state.flip_count >= FLIP_LIMIT;
        if stuck || oscillating {
            quarantined_now.push(item);
            states.retain(|(p, i, _)| *p != ped || *i != item);
        }
    }
    if !quarantined_now.is_empty() {
        if let Ok(mut q) = QUARANTINED.lock() {
            for &item in &quarantined_now {
                if !q.iter().any(|(p, i)| *p == ped && *i == item) {
                    q.push((ped, item));
                }
            }
        }
        let reason = if quarantined_now.len() == 1
            && current_pieces
                .iter()
                .any(|(worn_item, _)| *worn_item == quarantined_now[0])
        {
            "oscillating"
        } else {
            "unrestorable via REQ_ADD"
        };
        tracing::info!(
            "intimacy: delegated {} external-editor garment item(s) on ped={:#x} to Modmee dress gate ({reason}): {}",
            quarantined_now.len(),
            ped,
            quarantined_now
                .iter()
                .map(|item| format!("{item:#x}"))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    quarantined_now
}

/// Drops all per-ped arbitration state (used when the ped is gone or a completely new Modmee look
/// is applied). Captured looks are retained across strip/restore cycles so the third outfit option
/// can replay the exact look that was recorded before stripping.
pub(crate) fn clear_ped_state(ped: usize) {
    if let Ok(mut states) = ITEM_STATES.lock() {
        states.retain(|(p, _, _)| *p != ped);
    }
    if let Ok(mut q) = QUARANTINED.lock() {
        q.retain(|(p, _)| *p != ped);
    }
    if let Ok(mut replayed) = REPLAYED.lock() {
        replayed.retain(|(p, _)| *p != ped);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_look(token: usize) -> ModmeeLook {
        ModmeeLook {
            ped: 0x1234,
            words: [0x3d00_fbce, 0xd3d0_5361, 0xff0f_0403],
            mode: 2,
            a4: 0,
            token,
            change_list: 0,
            desc_a7: Some([0, 0, 0x0000_7FFD_998F_8000, 0]),
            desc_a8: Some([0, 0, 0x0000_7FFD_998F_8000, 0]),
            captured_ms: 1_000,
        }
    }

    #[test]
    fn strip_lock_preserves_complete_modmee_look() {
        let mut complete = sample_look(0x1111);
        complete.ped = 0xABCD;
        complete.captured_ms = 1_000;
        let mut shrunken = complete;
        shrunken.words = [0x2222, 0, 0];
        shrunken.captured_ms = 2_000;
        if let Ok(mut looks) = LOOKS.lock() {
            looks.retain(|l| l.ped != complete.ped);
        }
        if let Ok(mut replayed) = REPLAYED.lock() {
            replayed.retain(|(p, _)| *p != complete.ped);
        }
        let recorded = |ped| {
            LOOKS
                .lock()
                .ok()
                .and_then(|looks| looks.iter().find(|l| l.ped == ped).copied())
                .map(|l| l.words)
        };
        store_look(complete, false);
        store_look(shrunken, true);
        assert_eq!(recorded(complete.ped), Some(complete.words));
        // A fresh look outside the strip lock may replace the recorded look.
        store_look(shrunken, false);
        assert_eq!(recorded(complete.ped), Some(shrunken.words));
        if let Ok(mut looks) = LOOKS.lock() {
            looks.retain(|l| l.ped != complete.ped);
        }
        if let Ok(mut replayed) = REPLAYED.lock() {
            replayed.retain(|(p, _)| *p != complete.ped);
        }
    }

    #[test]
    fn oscillation_quarantines_item_even_when_batch_signature_changes() {
        let ped = 0x0000_D1A9_E0C0;
        let item = 0x6DF7_6A12;
        let native = 0xA285_E721;
        clear_ped_state(ped);
        // Modmee wheel swaps the custom garment out / native pieces in and back every poll,
        // while a stable native piece stays attached throughout.
        let stable = 0xCB5B_A5DB;
        let snapshot = [item, stable];
        let timeline: &[(u64, &[u32])] = &[
            (1_000, &[item, stable]),
            (1_350, &[native, stable]),
            (1_700, &[item, stable]),
            (2_050, &[native, stable]),
            (2_400, &[item, stable]),
            (2_750, &[native, stable]),
        ];
        let pairs = |items: &[u32]| -> Vec<(u32, u32)> {
            items.iter().map(|&item| (item, 0x44E2_1C90)).collect()
        };
        let mut quarantined = Vec::new();
        for &(ms, worn) in timeline {
            quarantined.extend(observe_restore_poll(
                ped,
                &pairs(&snapshot),
                &pairs(worn),
                ms,
            ));
        }
        assert_eq!(quarantined, vec![item]);
        assert_eq!(quarantined_items(ped), vec![item]);
        // Quarantined item is never reported again.
        assert!(observe_restore_poll(ped, &pairs(&[stable]), &pairs(&[stable]), 3_100).is_empty());
        clear_ped_state(ped);
    }

    #[test]
    fn rearm_refreshes_look_age_and_invalid_look_cannot_overwrite() {
        let ped = 0x0000_D1A9_E0C3;
        let mut look = sample_look(0x2222);
        look.ped = ped;
        look.captured_ms = 1_000;
        clear_ped_state(ped);
        if let Ok(mut looks) = LOOKS.lock() {
            looks.retain(|l| l.ped != ped);
        }
        store_look(look, false);
        // Simulate an expired captured timestamp (the bug: armed at flow entry, flow ran >10 min).
        if let Ok(mut looks) = LOOKS.lock() {
            if let Some(entry) = looks.iter_mut().find(|l| l.ped == ped) {
                entry.captured_ms = crate::now_ms().saturating_sub(LOOK_MAX_AGE_MS + 1_000);
            }
        }
        arm_look_replay(look);
        assert!(current_look(ped).is_some());

        let mut broken = look;
        broken.mode = usize::MAX;
        store_look(broken, false);
        assert_eq!(current_look(ped).map(|l| l.mode), Some(look.mode));
        if let Ok(mut looks) = LOOKS.lock() {
            looks.retain(|l| l.ped != ped);
        }
        clear_ped_state(ped);
    }
}
