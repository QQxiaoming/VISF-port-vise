//! Explicit stack-based ownership boundary for VISF clothing flows.
//!
//! Invariant (one transaction per ped, strictly nested):
//! - Flow-unentered state: `frames` is empty and no baseline exists. Modmee owns the ped's
//!   appearance and outfit and may apply its dress gate freely.
//! - First `enter`: when `frames` transitions 0 -> 1 we snapshot `worn_pieces` and the last
//!   Modmee `APPLY_OUTFIT` look (`ModmeeLook`) as the immutable entry baseline, and take
//!   ownership of the ped's clothing. Foreign `APPLY_OUTFIT` calls are vetoed from here on.
//! - Nested `enter`: pushes one frame onto the ped's LIFO stack; the outer baseline is kept.
//! - `exit`: pops LIFO down to and including the matching frame. Only when the ped's stack
//!   becomes empty (last flow exit, back to flow-unentered state) is the entry baseline
//!   consumed: the Modmee look is replayed atomically, the full baseline piece set is
//!   restored, and ownership is handed back to Modmee.
//! - `reset_for_install`: clears all stacks before hooks are installed so startup always
//!   begins from a clean, non-interfering state.

use std::sync::Mutex;

use super::modmee_outfit::{self, ModmeeLook};
use super::undress::{self, Piece};

/// If no garment request from us succeeds for this long while no scene is active, any surviving
/// scope is orphaned (e.g. a flow aborted without reaching its exit point) and must cleanly
/// restore the entry baseline and hand ownership back to Modmee rather than vetoing its dress
/// gate forever.
const STALE_SCOPE_MS: u64 = 600_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OutfitScopeKind {
    /// Lucia's solo Clothed -> TopOff -> FullNude -> Clothed cycle.
    SoloCycle,
    /// Female date companion's three-state outfit cycle.
    CompanionCycle,
    /// Street client encounter (car / public / walk-up scene).
    StreetEscort,
    /// Strip club shift (stage lingerie, lap dance, VIP booth).
    ClubShift,
    /// Lucia + Jason protagonist pair scene: both actors are Modmee-managed protagonists,
    /// so the flow boundary and entry baseline must cover both, not just the local player.
    ProtagonistScene,
}

/// True when `a` and `b` are the two story protagonists (Lucia and Jason), in either order.
/// Modmee's dress gate manages both of them, so a scene pairing them needs a symmetric scope.
#[inline]
pub(crate) fn is_protagonist_pair(a: usize, b: usize) -> bool {
    a != 0
        && b != 0
        && a != b
        && ((crate::runtime::rva::is_lucia_ped(a) && crate::runtime::rva::is_jason_ped(b))
            || (crate::runtime::rva::is_jason_ped(a) && crate::runtime::rva::is_lucia_ped(b)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ScopeFrame {
    kind: OutfitScopeKind,
    entered_ms: u64,
}

#[derive(Clone)]
struct ScopeBaseline {
    pieces: Vec<Piece>,
    look: Option<ModmeeLook>,
    captured_ms: u64,
}

struct PedScope {
    ped: usize,
    /// LIFO stack: bottom = outermost flow, top = innermost flow.
    frames: Vec<ScopeFrame>,
    /// Captured once on the 0 -> 1 transition, consumed once on the 1 -> 0 transition.
    baseline: Option<ScopeBaseline>,
    /// Last successful garment apply from us for this ped (per-ped orphan heartbeat).
    last_activity_ms: u64,
}

/// Single mutex holds both the frame stack and its baseline, so they can never diverge.
static SCOPES: Mutex<Vec<PedScope>> = Mutex::new(Vec::new());
/// Peds whose flow-entry baseline is being restored while their scope stays owned by VISF.
/// Allows a single Modmee Look12 replay during an active scene (see `undress::enforce_keep_stripped`).
static IN_PLACE_RESTORE: Mutex<Vec<usize>> = Mutex::new(Vec::new());

/// Clears every scope before hook installation. Guarantees the plugin starts in the
/// flow-unentered state and does not interfere with Modmee's initial dress-gate load.
pub(crate) fn reset_for_install() {
    undress::clear_all_outfit_locked_peds();
    if let Ok(mut scopes) = SCOPES.lock() {
        scopes.clear();
    }
    if let Ok(mut restoring) = IN_PLACE_RESTORE.lock() {
        restoring.clear();
    }
}

pub(crate) fn clear_in_place_restore(ped: usize) {
    if let Ok(mut restoring) = IN_PLACE_RESTORE.lock() {
        restoring.retain(|&p| p != ped);
    }
}

pub(crate) fn in_place_restore_active(ped: usize) -> bool {
    IN_PLACE_RESTORE
        .lock()
        .is_ok_and(|restoring| restoring.contains(&ped))
}

/// Restores the immutable flow-entry baseline for every ped in `kind` WITHOUT consuming the
/// scope or handing ownership back to Modmee. Used by the in-scene outfit cycle when returning
/// to "Original Outfits": `undress::request_restore_all` deliberately defers scoped peds
/// (their partial strip bookkeeping cannot rebuild Modmee custom garments), so the only correct
/// in-scene dress-back is the exact baseline captured at flow entry plus its Modmee Look12 replay.
/// Returns the peds whose baseline was queued for restoration.
pub(crate) fn restore_in_place_for_kind(kind: OutfitScopeKind) -> Vec<usize> {
    let targets: Vec<(usize, Option<ScopeBaseline>)> = SCOPES
        .lock()
        .map(|scopes| {
            scopes
                .iter()
                .filter(|s| s.frames.iter().any(|f| f.kind == kind))
                .map(|s| (s.ped, s.baseline.clone()))
                .collect()
        })
        .unwrap_or_default();
    let mut restored = Vec::new();
    for (ped, baseline) in targets {
        let Some(baseline) = baseline else {
            continue;
        };
        if baseline.pieces.is_empty() {
            continue;
        }
        if let Ok(mut restoring) = IN_PLACE_RESTORE.lock() {
            if !restoring.contains(&ped) {
                restoring.push(ped);
            }
        }
        if let Some(look) = baseline.look {
            modmee_outfit::arm_look_replay(look);
        }
        undress::request_restore_outfit_snapshot(ped, &baseline.pieces);
        tracing::info!(
            "intimacy[outfit-scope]: in-place baseline restore for scoped ped={ped:#x}: {} baseline piece(s), modmee_look={}",
            baseline.pieces.len(),
            baseline.look.is_some()
        );
        restored.push(ped);
    }
    restored
}

/// Called whenever one of our own `APPLY_OUTFIT` calls succeeds, so a long-running flow for
/// `ped` is never mistaken for an orphaned scope.
pub(crate) fn note_outfit_activity(ped: usize) {
    if ped == 0 {
        return;
    }
    if let Ok(mut scopes) = SCOPES.lock() {
        if let Some(entry) = scopes.iter_mut().find(|s| s.ped == ped) {
            entry.last_activity_ms = crate::now_ms();
        }
    }
}

/// Pure transition check: only the first frame entered for `ped` captures the baseline.
#[inline]
fn should_capture_baseline_on_enter(frames: &[ScopeFrame]) -> bool {
    frames.is_empty()
}

/// Pure transition check: only when the last frame for `ped` is popped is the baseline restored.
#[inline]
fn should_restore_after_unwind(remaining_frames: &[ScopeFrame]) -> bool {
    remaining_frames.is_empty()
}

/// Index of the innermost matching frame; `exit` unwinds from the top down to this index.
fn unwind_target(frames: &[ScopeFrame], kind: OutfitScopeKind) -> Option<usize> {
    frames.iter().rposition(|f| f.kind == kind)
}

/// Marks the entry point of a clothing flow for `ped`. Pushes one frame onto the ped's stack.
/// Idempotent for the same `(ped, kind)`. Returns `true` when this call took ownership by
/// capturing a fresh baseline from the flow-unentered state.
pub(crate) fn enter(ped: usize, kind: OutfitScopeKind) -> bool {
    if ped == 0 || !crate::runtime::rva::is_ped_live(ped) {
        return false;
    }
    let Ok(mut scopes) = SCOPES.lock() else {
        return false;
    };
    let now_ms = crate::now_ms();
    let entry = match scopes.iter_mut().find(|s| s.ped == ped) {
        Some(entry) => entry,
        None => {
            scopes.push(PedScope {
                ped,
                frames: Vec::new(),
                baseline: None,
                last_activity_ms: now_ms,
            });
            scopes.last_mut().unwrap()
        }
    };
    if entry.frames.iter().any(|f| f.kind == kind) {
        return false;
    }
    let outermost = should_capture_baseline_on_enter(&entry.frames);
    entry.frames.push(ScopeFrame {
        kind,
        entered_ms: now_ms,
    });
    entry.last_activity_ms = now_ms;
    clear_in_place_restore(ped);
    if !outermost {
        tracing::info!(
            "intimacy[outfit-scope]: nested {:?} for ped={ped:#x} (depth={}); keeping outer baseline",
            kind,
            entry.frames.len()
        );
        return false;
    }

    // Ownership transition 0 -> 1: capture the complete pre-flow outfit and Modmee look before
    // any of our REQ_ADD/strip commands can mutate the ped.
    let pieces = undress::worn_pieces(ped);
    let look = modmee_outfit::current_look(ped);
    entry.baseline = Some(ScopeBaseline {
        pieces: pieces.clone(),
        look,
        captured_ms: now_ms,
    });
    drop(scopes);

    undress::add_outfit_locked_ped(ped);
    tracing::info!(
        "intimacy[outfit-scope]: entered {:?} for ped={ped:#x}: {} baseline piece(s), modmee_look={}",
        kind,
        pieces.len(),
        look.is_some()
    );
    true
}

/// Consumes the entry baseline and returns ownership to Modmee. Called only when the ped's
/// frame stack has become empty (flow-unentered state again).
fn finish_restore(
    ped: usize,
    kind: OutfitScopeKind,
    entered_ms: u64,
    baseline: Option<ScopeBaseline>,
) {
    let Some(baseline) = baseline else {
        undress::clear_scope_lock(ped);
        return;
    };
    let elapsed = crate::now_ms().saturating_sub(entered_ms.min(baseline.captured_ms));
    if baseline.pieces.is_empty() {
        undress::clear_scope_lock(ped);
        tracing::info!(
            "intimacy[outfit-scope]: exited {:?} for ped={ped:#x} after {}ms with empty baseline",
            kind,
            elapsed
        );
        return;
    }
    // Arm the exact Modmee look captured at flow entry so the restore poll replays it once
    // atomically (including custom layered garments REQ_ADD cannot rebuild), then confirm the
    // full baseline piece set.
    if let Some(look) = baseline.look {
        modmee_outfit::arm_look_replay(look);
    }
    undress::request_restore_outfit_snapshot(ped, &baseline.pieces);
    tracing::info!(
        "intimacy[outfit-scope]: exited {:?} for ped={ped:#x} after {}ms -> restoring {} baseline piece(s), modmee_look={}",
        kind,
        elapsed,
        baseline.pieces.len(),
        baseline.look.is_some()
    );
}

/// Marks the exit point of a clothing flow for `ped`. Unwinds LIFO down to and including
/// `kind`. Only when the ped's stack becomes empty do we restore the entry baseline and hand
/// ownership back to Modmee. Returns `true` when the baseline was restored.
pub(crate) fn exit(ped: usize, kind: OutfitScopeKind) -> bool {
    let mut scopes = match SCOPES.lock() {
        Ok(scopes) => scopes,
        Err(_) => return false,
    };
    let Some(pos) = scopes.iter().position(|s| s.ped == ped) else {
        return false;
    };
    let Some(target) = unwind_target(&scopes[pos].frames, kind) else {
        return false;
    };
    let entry = &mut scopes[pos];
    let unwound: Vec<ScopeFrame> = entry.frames.drain(target..).collect();
    let outermost_exit = should_restore_after_unwind(&entry.frames);
    let baseline = if outermost_exit {
        entry.baseline.take()
    } else {
        None
    };
    let entered_ms = unwound.first().map_or(0, |f| f.entered_ms);
    if outermost_exit {
        scopes.remove(pos);
    }
    drop(scopes);

    clear_in_place_restore(ped);
    if unwound.len() > 1 {
        tracing::info!(
            "intimacy[outfit-scope]: unwound {} inner scope(s) above {:?} for ped={ped:#x} in LIFO order",
            unwound.len() - 1,
            kind
        );
    }
    if !outermost_exit {
        tracing::info!(
            "intimacy[outfit-scope]: exited {:?} for ped={ped:#x}; outer scope still owns baseline",
            kind
        );
        return false;
    }
    finish_restore(ped, kind, entered_ms, baseline);
    true
}

/// Exits every active scope of `kind`, regardless of which ped owns it. A flow can end while the
/// local player has already switched (so `local_player_ped()` no longer returns the scoped ped);
/// keying exit only by the current player left the old protagonist's scope locked forever.
pub(crate) fn exit_all_of_kind(kind: OutfitScopeKind) {
    let peds: Vec<usize> = SCOPES
        .lock()
        .map(|scopes| {
            scopes
                .iter()
                .filter(|s| s.frames.iter().any(|f| f.kind == kind))
                .map(|s| s.ped)
                .collect()
        })
        .unwrap_or_default();
    for ped in peds {
        exit(ped, kind);
    }
}

fn drop_dead_peds(dead: &[usize]) {
    if dead.is_empty() {
        return;
    }
    if let Ok(mut scopes) = SCOPES.lock() {
        scopes.retain(|s| !dead.contains(&s.ped));
    }
    for &ped in dead {
        undress::clear_scope_lock(ped);
        modmee_outfit::clear_ped_state(ped);
        clear_in_place_restore(ped);
    }
    tracing::info!(
        "intimacy[outfit-scope]: dropped dead-ped scope for {} ped(s); handing ownership back to Modmee",
        dead.len()
    );
}

/// Pure check for orphaned-scope reaping.
fn should_reap_stale_scopes(last_activity_ms: u64, now_ms: u64, scene_active: bool) -> bool {
    !scene_active
        && last_activity_ms != 0
        && now_ms.saturating_sub(last_activity_ms) > STALE_SCOPE_MS
}

/// Unwinds every remaining frame of `ped` in LIFO order and restores its entry baseline, so an
/// aborted flow still returns to the exact flow-unentered state instead of dropping the outfit.
fn reap_orphaned_ped(ped: usize) {
    let mut scopes = match SCOPES.lock() {
        Ok(scopes) => scopes,
        Err(_) => return,
    };
    let Some(pos) = scopes.iter().position(|s| s.ped == ped) else {
        return;
    };
    let entry = scopes.remove(pos);
    drop(scopes);
    clear_in_place_restore(entry.ped);
    let kind = entry
        .frames
        .first()
        .map_or(OutfitScopeKind::SoloCycle, |f| f.kind);
    let entered_ms = entry.frames.first().map_or(0, |f| f.entered_ms);
    tracing::info!(
        "intimacy[outfit-scope]: dropped orphaned scope for ped={ped:#x} ({} frame(s)); restoring entry baseline",
        entry.frames.len()
    );
    finish_restore(ped, kind, entered_ms, entry.baseline);
}

/// Periodic self-healing from the main tick: a stale or dead-ped scope must never veto Modmee's
/// dress gate indefinitely (that leaves Modmee's body/face/hair applied but native clothes on).
pub(crate) fn reap_stale_scopes(scene_active: bool) {
    let dead: Vec<usize> = SCOPES
        .lock()
        .map(|scopes| {
            scopes
                .iter()
                .map(|s| s.ped)
                .filter(|&p| !crate::runtime::rva::is_ped_live(p))
                .collect()
        })
        .unwrap_or_default();
    drop_dead_peds(&dead);
    if scene_active {
        return;
    }
    let now = crate::now_ms();
    let orphans: Vec<usize> = SCOPES
        .lock()
        .map(|scopes| {
            scopes
                .iter()
                .filter(|s| should_reap_stale_scopes(s.last_activity_ms, now, scene_active))
                .map(|s| s.ped)
                .collect()
        })
        .unwrap_or_default();
    for ped in orphans {
        reap_orphaned_ped(ped);
    }
}

/// True while `ped` is inside any VISF clothing flow: foreign dress-gate applies are vetoed.
#[inline]
pub(crate) fn is_scoped(ped: usize) -> bool {
    if ped == 0 {
        return false;
    }
    let scoped = SCOPES
        .lock()
        .is_ok_and(|scopes| scopes.iter().any(|s| s.ped == ped && !s.frames.is_empty()));
    if scoped && !crate::runtime::rva::is_ped_live(ped) {
        drop_dead_peds(&[ped]);
        return false;
    }
    scoped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_first_frame_captures_the_baseline() {
        let mut frames: Vec<ScopeFrame> = Vec::new();
        assert!(should_capture_baseline_on_enter(&frames));
        frames.push(ScopeFrame {
            kind: OutfitScopeKind::ClubShift,
            entered_ms: 1,
        });
        assert!(!should_capture_baseline_on_enter(&frames));
        assert_eq!(unwind_target(&frames, OutfitScopeKind::ClubShift), Some(0));
        assert_eq!(unwind_target(&frames, OutfitScopeKind::SoloCycle), None);
    }

    #[test]
    fn only_last_frame_unwind_restores_the_baseline() {
        let mut frames = vec![
            ScopeFrame {
                kind: OutfitScopeKind::ClubShift,
                entered_ms: 1,
            },
            ScopeFrame {
                kind: OutfitScopeKind::SoloCycle,
                entered_ms: 2,
            },
        ];
        assert_eq!(unwind_target(&frames, OutfitScopeKind::SoloCycle), Some(1));
        frames.drain(1..);
        assert!(!should_restore_after_unwind(&frames));
        assert_eq!(unwind_target(&frames, OutfitScopeKind::ClubShift), Some(0));
        frames.drain(0..);
        assert!(should_restore_after_unwind(&frames));
        assert_eq!(unwind_target(&frames, OutfitScopeKind::ClubShift), None);
    }

    #[test]
    fn interleaved_ped_stacks_are_independent() {
        let lucia = 0x1111;
        let jason = 0x2222;
        let mut scopes = vec![
            PedScope {
                ped: lucia,
                frames: vec![ScopeFrame {
                    kind: OutfitScopeKind::ClubShift,
                    entered_ms: 1,
                }],
                baseline: None,
                last_activity_ms: 1,
            },
            PedScope {
                ped: jason,
                frames: vec![ScopeFrame {
                    kind: OutfitScopeKind::ProtagonistScene,
                    entered_ms: 2,
                }],
                baseline: None,
                last_activity_ms: 2,
            },
        ];
        let target = unwind_target(&scopes[0].frames, OutfitScopeKind::ProtagonistScene);
        assert_eq!(target, None);
        let target = unwind_target(&scopes[1].frames, OutfitScopeKind::ProtagonistScene);
        assert_eq!(target, Some(0));
        scopes[1].frames.drain(target.unwrap()..);
        assert!(should_restore_after_unwind(&scopes[1].frames));
        assert!(!should_restore_after_unwind(&scopes[0].frames));
    }

    #[test]
    fn stale_scopes_reap_only_outside_a_scene_after_quiet_period() {
        assert!(!should_reap_stale_scopes(0, STALE_SCOPE_MS + 1, false));
        assert!(!should_reap_stale_scopes(
            1_000,
            1_000 + STALE_SCOPE_MS,
            false
        ));
        assert!(should_reap_stale_scopes(
            1_000,
            1_000 + STALE_SCOPE_MS + 1,
            false
        ));
        assert!(!should_reap_stale_scopes(
            1_000,
            1_000 + STALE_SCOPE_MS + 1,
            true
        ));
    }
}
