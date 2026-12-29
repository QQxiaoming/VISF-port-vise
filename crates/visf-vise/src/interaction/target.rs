//! Reusable target-entry and paged native interaction state.
//!
//! This module deliberately contains no gameplay, animation, prompt-pointer, or input-device code.
//! Features provide target validity, actions, labels, and a native interaction backend. The state
//! machine owns entry arbitration and maps at most four native slots back to stable action IDs.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum TargetedOwner {
    None = 0,
    StreetFlirt = 1,
    ClubPrivateDance = 2,
    NpcAsked = 3,
    LuciaStage = 4,
}

static TARGETED_OWNER: AtomicU8 = AtomicU8::new(TargetedOwner::None as u8);
static TARGETED_PROMPT_DIRTY: AtomicBool = AtomicBool::new(false);
static TARGETED_PROMPT_LABEL: Mutex<Option<String>> = Mutex::new(None);

#[inline]
fn load_owner() -> TargetedOwner {
    match TARGETED_OWNER.load(Ordering::Acquire) {
        1 => TargetedOwner::StreetFlirt,
        2 => TargetedOwner::ClubPrivateDance,
        3 => TargetedOwner::NpcAsked,
        4 => TargetedOwner::LuciaStage,
        _ => TargetedOwner::None,
    }
}

pub(crate) fn is_owned_by(owner: TargetedOwner) -> bool {
    load_owner() == owner
}

pub(crate) fn try_claim(owner: TargetedOwner) -> bool {
    if owner == TargetedOwner::None {
        return false;
    }
    TARGETED_OWNER
        .compare_exchange(
            TargetedOwner::None as u8,
            owner as u8,
            Ordering::AcqRel,
            Ordering::Acquire,
        )
        .is_ok()
        || load_owner() == owner
}

pub(crate) fn release(owner: TargetedOwner) {
    let _ = TARGETED_OWNER.compare_exchange(
        owner as u8,
        TargetedOwner::None as u8,
        Ordering::AcqRel,
        Ordering::Acquire,
    );
}

pub(crate) fn show_entry(owner: TargetedOwner, label: Option<&str>) -> bool {
    if label.is_none() {
        if load_owner() != owner {
            return false;
        }
        return true;
    }
    if !try_claim(owner) {
        return false;
    }
    if let Some(label) = label {
        if let Ok(mut desired) = TARGETED_PROMPT_LABEL.lock() {
            *desired = Some(label.to_owned());
            TARGETED_PROMPT_DIRTY.store(true, Ordering::Release);
        }
    }
    true
}

pub(crate) fn consume_entry(owner: TargetedOwner) -> bool {
    if load_owner() != owner {
        return false;
    }
    crate::ui::vise_bridge::take_targeted_prompt_triggered()
}

pub(crate) fn reset_entry(owner: TargetedOwner) {
    if load_owner() == owner {
        crate::ui::vise_bridge::clear_targeted_prompt_triggered();
    }
}

pub(crate) fn release_entry(owner: TargetedOwner) {
    if load_owner() != owner {
        return;
    }
    if let Ok(mut desired) = TARGETED_PROMPT_LABEL.lock() {
        *desired = None;
        TARGETED_PROMPT_DIRTY.store(true, Ordering::Release);
    }
    crate::ui::vise_bridge::clear_targeted_prompt_triggered();
    release(owner);
}

pub(crate) fn has_script_work() -> bool {
    TARGETED_PROMPT_DIRTY.load(Ordering::Acquire)
        || crate::ui::vise_bridge::targeted_prompt_active()
        || TARGETED_PROMPT_LABEL
            .lock()
            .is_ok_and(|desired| desired.is_some())
}

/// Runs only on the VISE script thread so Prompt Game UI calls never cross threads.
pub(crate) fn pump_script_thread_locked() {
    TARGETED_PROMPT_DIRTY.store(false, Ordering::Release);
    let label = TARGETED_PROMPT_LABEL
        .lock()
        .ok()
        .and_then(|desired| desired.clone());
    crate::ui::vise_bridge::pump_targeted_prompt(label.as_deref());
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct InteractionTarget {
    pub ped: usize,
    pub handle: u32,
}

/// Resolve the title's current native player-interaction target on the script thread.
/// Feature modules apply their own sex, range, cooldown, vehicle and business-rule filters.
pub(crate) unsafe fn resolve_native_target_locked() -> Option<InteractionTarget> {
    let ped = unsafe { crate::runtime::rva::player_interaction_target_ped_locked() }?;
    let handle = crate::runtime::rva::entity_handle(ped)?;
    Some(InteractionTarget { ped, handle })
}

pub(crate) fn entry_visible(target_lock_held: bool, target_valid: bool) -> bool {
    target_lock_held && target_valid
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reset_owner() {
        TARGETED_OWNER.store(TargetedOwner::None as u8, Ordering::Release);
    }

    #[test]
    fn targeted_entry_has_one_plugin_wide_owner() {
        reset_owner();
        assert!(try_claim(TargetedOwner::StreetFlirt));
        assert!(try_claim(TargetedOwner::StreetFlirt));
        assert!(!try_claim(TargetedOwner::ClubPrivateDance));
        release(TargetedOwner::StreetFlirt);
        assert!(try_claim(TargetedOwner::ClubPrivateDance));
        reset_owner();
    }

    #[test]
    fn entry_requires_target_lock_and_live_target() {
        assert!(entry_visible(true, true));
        assert!(!entry_visible(false, true));
        assert!(!entry_visible(true, false));
    }
}
