//! Explicit ownership boundary for VISF clothing flows.
//!
//! Modmee is free to change the character's appearance *outside* our flows. At the first strip of
//! a flow (its entry point) we record an immutable baseline of the current outfit and the last
//! Modmee `APPLY_OUTFIT` look, and take ownership of the ped's clothing. From then on, until the
//! flow's final exit point, foreign `APPLY_OUTFIT` calls are rejected so Modmee's dress gate
//! cannot rewrite the outfit mid-flow (three-state cycling, street client encounters, club shift).
//! Intermediate state changes inside the flow are issued by us and never replace the baseline.
//! On the final exit point we atomically restore the entry baseline and hand ownership back to
//! Modmee. Scopes may nest (e.g. a solo three-state cycle during a club shift): only the outermost
//! scope owns the baseline, and only when the last scope exits is it restored.

use std::sync::Mutex;

use super::modmee_outfit::{self, ModmeeLook};
use super::undress::{self, Piece};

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
        && ((crate::rva::is_lucia_ped(a) && crate::rva::is_jason_ped(b))
            || (crate::rva::is_jason_ped(a) && crate::rva::is_lucia_ped(b)))
}

struct OutfitScopeBaseline {
    ped: usize,
    pieces: Vec<Piece>,
    look: Option<ModmeeLook>,
    entered_ms: u64,
}

static ACTIVE_SCOPES: Mutex<Vec<(usize, OutfitScopeKind)>> = Mutex::new(Vec::new());
static BASELINES: Mutex<Vec<OutfitScopeBaseline>> = Mutex::new(Vec::new());

/// Pure transition check: only the first scope entered for `ped` captures the baseline.
fn should_capture_baseline_on_enter(
    scopes: &[(usize, OutfitScopeKind)],
    ped: usize,
    kind: OutfitScopeKind,
) -> bool {
    !scopes.iter().any(|&(p, k)| p == ped && k == kind)
        && !scopes.iter().any(|&(p, _)| p == ped)
}

/// Pure transition check: only when the last scope for `ped` exits is the baseline restored.
fn should_restore_after_exit(
    scopes: &[(usize, OutfitScopeKind)],
    ped: usize,
    kind: OutfitScopeKind,
) -> bool {
    scopes.iter().any(|&(p, k)| p == ped && k == kind)
        && !scopes
            .iter()
            .any(|&(p, k)| p == ped && (p, k) != (ped, kind))
}

/// Marks the entry point of a clothing flow for `ped`. Idempotent for the same `(ped, kind)`.
/// Returns `true` when this call took ownership of a fresh baseline.
pub(crate) fn enter(ped: usize, kind: OutfitScopeKind) -> bool {
    if ped == 0 || !crate::rva::is_ped_live(ped) {
        return false;
    }
    let Ok(mut scopes) = ACTIVE_SCOPES.lock() else {
        return false;
    };
    if scopes.iter().any(|&(p, k)| p == ped && k == kind) {
        return false;
    }
    let outermost = should_capture_baseline_on_enter(&scopes, ped, kind);
    scopes.push((ped, kind));
    if !outermost {
        tracing::info!(
            "intimacy[outfit-scope]: nested {:?} for ped={ped:#x}; keeping outer baseline",
            kind
        );
        return false;
    }
    drop(scopes);

    let pieces = undress::worn_pieces(ped);
    let look = modmee_outfit::current_look(ped);
    let now_ms = crate::now_ms();
    if let Ok(mut baselines) = BASELINES.lock() {
        baselines.retain(|b| b.ped != ped);
        baselines.push(OutfitScopeBaseline {
            ped,
            pieces: pieces.clone(),
            look,
            entered_ms: now_ms,
        });
    }
    undress::add_outfit_locked_ped(ped);
    tracing::info!(
        "intimacy[outfit-scope]: entered {:?} for ped={ped:#x}: {} baseline piece(s), modmee_look={}",
        kind,
        pieces.len(),
        look.is_some()
    );
    true
}

/// Marks the final exit point of a clothing flow for `ped`. Only when the last active scope for
/// `ped` exits do we restore the entry baseline and return ownership to Modmee.
pub(crate) fn exit(ped: usize, kind: OutfitScopeKind) -> bool {
    let Ok(mut scopes) = ACTIVE_SCOPES.lock() else {
        return false;
    };
    let had_scope = scopes.iter().any(|&(p, k)| p == ped && k == kind);
    let last_scope = should_restore_after_exit(&scopes, ped, kind);
    scopes.retain(|&(p, k)| p != ped || k != kind);
    if !had_scope {
        return false;
    }
    if !last_scope {
        tracing::info!(
            "intimacy[outfit-scope]: exited {:?} for ped={ped:#x}; outer scope still owns baseline",
            kind
        );
        return false;
    }
    drop(scopes);

    let baseline = BASELINES
        .lock()
        .ok()
        .and_then(|mut baselines| baselines.iter().position(|b| b.ped == ped).map(|i| baselines.remove(i)));
    if let Some(baseline) = baseline {
        if baseline.pieces.is_empty() {
            undress::clear_scope_lock(ped);
            tracing::info!(
                "intimacy[outfit-scope]: exited {:?} for ped={ped:#x} after {}ms with empty baseline",
                kind,
                crate::now_ms().saturating_sub(baseline.entered_ms)
            );
            return true;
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
            crate::now_ms().saturating_sub(baseline.entered_ms),
            baseline.pieces.len(),
            baseline.look.is_some()
        );
    } else {
        undress::clear_scope_lock(ped);
    }
    true
}

/// True while `ped` is inside any VISF clothing flow: foreign dress-gate applies are vetoed.
#[inline]
pub(crate) fn is_scoped(ped: usize) -> bool {
    ped != 0
        && ACTIVE_SCOPES
            .lock()
            .is_ok_and(|scopes| scopes.iter().any(|&(p, _)| p == ped))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_without_enter_is_a_noop() {
        let ped = 0x9ABC;
        assert!(!exit(ped, OutfitScopeKind::StreetEscort));
        assert!(ACTIVE_SCOPES.lock().is_ok_and(|s| s.is_empty()));
        assert!(!is_scoped(ped));
    }

    #[test]
    fn only_first_scope_captures_the_baseline() {
        let ped = 0x1234;
        let other = 0x5678;
        let mut scopes = Vec::new();
        assert!(should_capture_baseline_on_enter(
            &scopes,
            ped,
            OutfitScopeKind::ClubShift
        ));
        scopes.push((ped, OutfitScopeKind::ClubShift));
        assert!(!should_capture_baseline_on_enter(
            &scopes,
            ped,
            OutfitScopeKind::ClubShift
        ));
        assert!(!should_capture_baseline_on_enter(
            &scopes,
            ped,
            OutfitScopeKind::SoloCycle
        ));
        assert!(should_capture_baseline_on_enter(
            &scopes,
            other,
            OutfitScopeKind::StreetEscort
        ));
    }

    #[test]
    fn only_last_scope_exit_restores_the_baseline() {
        let ped = 0x1234;
        let other = 0x5678;
        let scopes = vec![
            (ped, OutfitScopeKind::ClubShift),
            (ped, OutfitScopeKind::SoloCycle),
            (other, OutfitScopeKind::StreetEscort),
        ];
        assert!(!should_restore_after_exit(
            &scopes,
            ped,
            OutfitScopeKind::SoloCycle
        ));
        assert!(!should_restore_after_exit(
            &scopes,
            other,
            OutfitScopeKind::SoloCycle
        ));
        let mut scopes = scopes;
        scopes.retain(|&(p, k)| p != ped || k != OutfitScopeKind::SoloCycle);
        assert!(should_restore_after_exit(
            &scopes,
            ped,
            OutfitScopeKind::ClubShift
        ));
    }

    #[test]
    fn protagonist_pair_scopes_are_independent_and_nest_with_outer_cycles() {
        let lucia = 0x1111;
        let jason = 0x2222;
        let mut scopes = vec![(lucia, OutfitScopeKind::ClubShift)];
        // Lucia's outer shift owns her baseline; Jason's protagonist-scope is outermost for him.
        assert!(!should_capture_baseline_on_enter(
            &scopes,
            lucia,
            OutfitScopeKind::ProtagonistScene
        ));
        assert!(should_capture_baseline_on_enter(
            &scopes,
            jason,
            OutfitScopeKind::ProtagonistScene
        ));
        scopes.push((lucia, OutfitScopeKind::ProtagonistScene));
        scopes.push((jason, OutfitScopeKind::ProtagonistScene));
        assert!(!should_restore_after_exit(
            &scopes,
            lucia,
            OutfitScopeKind::ProtagonistScene
        ));
        assert!(should_restore_after_exit(
            &scopes,
            jason,
            OutfitScopeKind::ProtagonistScene
        ));
        scopes.retain(|&(p, k)| p != jason || k != OutfitScopeKind::ProtagonistScene);
        assert!(!should_restore_after_exit(
            &scopes,
            lucia,
            OutfitScopeKind::ClubShift
        ));
        scopes.retain(|&(p, k)| p != lucia || k != OutfitScopeKind::ProtagonistScene);
        assert!(should_restore_after_exit(
            &scopes,
            lucia,
            OutfitScopeKind::ClubShift
        ));
    }
}
