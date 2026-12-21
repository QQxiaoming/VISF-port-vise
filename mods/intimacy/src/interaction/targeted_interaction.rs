//! Reusable target-entry and paged native interaction state.
//!
//! This module deliberately contains no gameplay, animation, prompt-pointer, or input-device code.
//! Features provide target validity, actions, labels, and a native interaction backend. The state
//! machine owns entry arbitration and maps at most four native slots back to stable action IDs.

#![allow(dead_code)]

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum TargetedOwner {
    None = 0,
    StreetFlirt = 1,
    ClubPrivateDance = 2,
}

static TARGETED_OWNER: AtomicU8 = AtomicU8::new(TargetedOwner::None as u8);
static TARGETED_PROMPT_DIRTY: AtomicBool = AtomicBool::new(false);
static TARGETED_PROMPT_LABEL: Mutex<Option<String>> = Mutex::new(None);

#[inline]
fn load_owner() -> TargetedOwner {
    match TARGETED_OWNER.load(Ordering::Acquire) {
        1 => TargetedOwner::StreetFlirt,
        2 => TargetedOwner::ClubPrivateDance,
        _ => TargetedOwner::None,
    }
}

pub(crate) fn owner() -> TargetedOwner {
    load_owner()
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
    crate::vise_bridge::take_targeted_prompt_triggered()
}

pub(crate) fn reset_entry(owner: TargetedOwner) {
    if load_owner() == owner {
        crate::vise_bridge::clear_targeted_prompt_triggered();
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
    crate::vise_bridge::clear_targeted_prompt_triggered();
    release(owner);
}

pub(crate) fn has_script_work() -> bool {
    TARGETED_PROMPT_DIRTY.load(Ordering::Acquire)
        || crate::vise_bridge::targeted_prompt_active()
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
    crate::vise_bridge::pump_targeted_prompt(label.as_deref());
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct InteractionTarget {
    pub ped: usize,
    pub handle: u32,
}

/// Resolve the title's current native player-interaction target on the script thread.
/// Feature modules apply their own sex, range, cooldown, vehicle and business-rule filters.
pub(crate) unsafe fn resolve_native_target_locked() -> Option<InteractionTarget> {
    let ped = unsafe { crate::rva::player_interaction_target_ped_locked() }?;
    let handle = crate::rva::entity_handle(ped)?;
    Some(InteractionTarget { ped, handle })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct InteractionAction<ID> {
    pub id: ID,
    pub label: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum TargetedPhase {
    #[default]
    Idle,
    Entry,
    Menu,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuChoice<ID> {
    Action(ID),
    NextPage,
    None,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MenuPage {
    pub action_indexes: [Option<usize>; 3],
    pub fourth_action_index: Option<usize>,
    pub fourth_navigation: Option<MenuNavigation>,
    pub page_index: usize,
    pub page_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuNavigation {
    NextPage,
    Restart,
}

#[derive(Debug)]
pub(crate) struct TargetedInteraction<ID> {
    phase: TargetedPhase,
    target: Option<InteractionTarget>,
    actions: Vec<InteractionAction<ID>>,
    page: usize,
}

impl<ID: Clone> TargetedInteraction<ID> {
    pub(crate) fn new() -> Self {
        Self {
            phase: TargetedPhase::Idle,
            target: None,
            actions: Vec::new(),
            page: 0,
        }
    }

    pub(crate) fn phase(&self) -> TargetedPhase {
        self.phase
    }

    pub(crate) fn target(&self) -> Option<InteractionTarget> {
        self.target
    }

    pub(crate) fn set_entry_target(
        &mut self,
        target_lock_held: bool,
        target: Option<InteractionTarget>,
    ) {
        if !target_lock_held || target.is_none() {
            self.close_entry();
            return;
        }
        if self.phase == TargetedPhase::Menu {
            return;
        }
        self.target = target;
        self.phase = TargetedPhase::Entry;
    }

    pub(crate) fn begin_menu(&mut self, actions: Vec<InteractionAction<ID>>) -> bool {
        if self.phase != TargetedPhase::Entry || self.target.is_none() || actions.is_empty() {
            return false;
        }
        self.actions = actions;
        self.page = 0;
        self.phase = TargetedPhase::Menu;
        true
    }

    pub(crate) fn page(&self) -> Option<MenuPage> {
        if self.phase != TargetedPhase::Menu {
            return None;
        }
        let action_count = self.actions.len();
        if action_count == 0 {
            return None;
        }
        if action_count <= 4 {
            let mut indexes = [None, None, None];
            for (slot, index) in indexes.iter_mut().zip(0..action_count) {
                *slot = Some(index);
            }
            return Some(MenuPage {
                action_indexes: indexes,
                fourth_action_index: (action_count == 4).then_some(3),
                fourth_navigation: None,
                page_index: 0,
                page_count: 1,
            });
        }

        let page_count = action_count.div_ceil(3);
        let page = self.page.min(page_count - 1);
        let start = page * 3;
        let mut indexes = [None, None, None];
        for (slot, index) in indexes.iter_mut().zip(start..action_count.min(start + 3)) {
            *slot = Some(index);
        }
        Some(MenuPage {
            action_indexes: indexes,
            fourth_action_index: None,
            fourth_navigation: Some(if page + 1 < page_count {
                MenuNavigation::NextPage
            } else {
                MenuNavigation::Restart
            }),
            page_index: page,
            page_count,
        })
    }

    pub(crate) fn labels(
        &self,
        next_page_label: &str,
        restart_label: &str,
    ) -> Option<[Option<String>; 4]> {
        let page = self.page()?;
        let mut labels = [None, None, None, None];
        for (slot, index) in page.action_indexes.into_iter().enumerate() {
            labels[slot] = index.map(|i| self.actions[i].label.clone());
        }
        labels[3] = page
            .fourth_action_index
            .map(|index| self.actions[index].label.clone())
            .or_else(|| {
                page.fourth_navigation.map(|navigation| match navigation {
                    MenuNavigation::NextPage => next_page_label.to_owned(),
                    MenuNavigation::Restart => restart_label.to_owned(),
                })
            });
        Some(labels)
    }

    pub(crate) fn select(&mut self, one_based_slot: usize) -> MenuChoice<ID> {
        if self.phase != TargetedPhase::Menu || !(1..=4).contains(&one_based_slot) {
            return MenuChoice::None;
        }
        let Some(page) = self.page() else {
            return MenuChoice::None;
        };
        if one_based_slot <= 3 {
            return page.action_indexes[one_based_slot - 1]
                .map(|index| MenuChoice::Action(self.actions[index].id.clone()))
                .unwrap_or(MenuChoice::None);
        }
        if self.actions.len() <= 4 {
            return self
                .actions
                .get(3)
                .map(|action| MenuChoice::Action(action.id.clone()))
                .unwrap_or(MenuChoice::None);
        }
        self.page = if page.page_index + 1 < page.page_count {
            page.page_index + 1
        } else {
            0
        };
        MenuChoice::NextPage
    }

    pub(crate) fn close_entry(&mut self) {
        self.phase = TargetedPhase::Idle;
        self.target = None;
        self.actions.clear();
        self.page = 0;
    }

    pub(crate) fn close_menu(&mut self) {
        self.close_entry();
    }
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

    #[test]
    fn releasing_target_lock_closes_entry_and_target() {
        let mut interaction = TargetedInteraction::<u8>::new();
        let target = InteractionTarget {
            ped: 10,
            handle: 20,
        };
        interaction.set_entry_target(true, Some(target));
        assert_eq!(interaction.phase(), TargetedPhase::Entry);
        assert_eq!(interaction.target(), Some(target));

        interaction.set_entry_target(false, Some(target));
        assert_eq!(interaction.phase(), TargetedPhase::Idle);
        assert_eq!(interaction.target(), None);
    }

    #[test]
    fn first_four_actions_keep_the_native_four_slot_layout() {
        let mut interaction = TargetedInteraction::new();
        interaction.set_entry_target(true, Some(InteractionTarget { ped: 1, handle: 2 }));
        assert!(
            interaction.begin_menu(
                (1..=4)
                    .map(|id| InteractionAction {
                        id,
                        label: format!("Action {id}"),
                    })
                    .collect()
            )
        );

        assert_eq!(interaction.select(4), MenuChoice::Action(4));
    }

    #[test]
    fn excess_actions_page_without_adding_native_controls() {
        let mut interaction = TargetedInteraction::new();
        interaction.set_entry_target(true, Some(InteractionTarget { ped: 1, handle: 2 }));
        assert!(
            interaction.begin_menu(
                (1..=7)
                    .map(|id| InteractionAction {
                        id,
                        label: format!("Action {id}"),
                    })
                    .collect()
            )
        );

        assert_eq!(interaction.select(3), MenuChoice::Action(3));
        assert_eq!(interaction.select(4), MenuChoice::NextPage);
        assert_eq!(interaction.page().unwrap().page_index, 1);
        assert_eq!(
            interaction.labels("More", "First"),
            Some([
                Some("Action 4".to_owned()),
                Some("Action 5".to_owned()),
                Some("Action 6".to_owned()),
                Some("More".to_owned()),
            ])
        );
        assert_eq!(interaction.select(1), MenuChoice::Action(4));
        assert_eq!(interaction.select(4), MenuChoice::NextPage);
        assert_eq!(interaction.page().unwrap().page_index, 2);
        assert_eq!(
            interaction.labels("More", "First").unwrap()[3],
            Some("First".to_owned())
        );
        assert_eq!(interaction.select(4), MenuChoice::NextPage);
        assert_eq!(interaction.page().unwrap().page_index, 0);
    }
}
