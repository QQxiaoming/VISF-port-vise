//! Coexistence-aware hook policy.
//!
//! Other VISE plugins (Modmee Character Editor, Villain Wear, Kerosene, VISE's own
//! `AnimPoseBridge`) patch a small set of outfit / skeleton / hair / cloth entries directly with
//! `E9 rel32` or `FF25 abs64` trampolines. Since VISE 1.2.2 (core#637) the Host's `register_hook`
//! can chain onto a different plugin's installed detour prefix and refuses to unarm a stub a later
//! hook depends on; older hosts verify the full expected prologue and refuse to chain.
//!
//! Every hook is therefore classified as either:
//! - [`HookTier::Required`] — core gameplay / script pump / UI infrastructure; failure aborts init.
//! - [`HookTier::Coexist`] — appearance/skeletal/speech feature that another plugin may legitimately own;
//!   try the Host `register_hook` first (native chain on 1.2.2+), then a private front-chain on a
//!   pure foreign trampoline for older hosts, and if neither works degrade only the affected feature
//!   instead of aborting the whole plugin.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use super::rva::{
    RVA_APPLY_OUTFIT, RVA_AUD_SPEECH_PLAY, RVA_CR_EXPR_PROCESS_ALL, RVA_CR_SKELETON_POSE_UPDATE,
    RVA_REQ_APPLY, RVA_SECMO_INIT_NODE_FLAGS, RVA_SECMO_SYNC_NODE_FLAGS,
    RVA_SMH_BUILD_SIM_DISPATCH, RVA_SMH_UPDATE_BBOX,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HookTier {
    Required,
    Coexist,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Feature {
    OutfitGuard = 0,
    OutfitReqAllowlist = 1,
    SkeletonPose = 2,
    SkeletonUpdate = 3,
    FaceEngine = 4,
    GroomPhysics = 5,
    ClothSuppression = 6,
    SpeechLinePlay = 7,
}

impl Feature {
    pub const ALL: [Feature; 8] = [
        Feature::OutfitGuard,
        Feature::OutfitReqAllowlist,
        Feature::SkeletonPose,
        Feature::SkeletonUpdate,
        Feature::FaceEngine,
        Feature::GroomPhysics,
        Feature::ClothSuppression,
        Feature::SpeechLinePlay,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Feature::OutfitGuard => "anti-redress outfit guard",
            Feature::OutfitReqAllowlist => "ReqApply outfit allow-list",
            Feature::SkeletonPose => "scene skeletal pose / physics",
            Feature::SkeletonUpdate => "crSkeleton::Update ordering",
            Feature::FaceEngine => "FaceEngine expression suppression",
            Feature::GroomPhysics => "groom hair bbox / sim suppression",
            Feature::ClothSuppression => "cloth / secmo node suppression",
            Feature::SpeechLinePlay => "speech line trigger (mandy_sink)",
        }
    }

    pub const fn from_rva(rva: usize) -> Option<Feature> {
        match rva {
            RVA_APPLY_OUTFIT => Some(Feature::OutfitGuard),
            RVA_REQ_APPLY => Some(Feature::OutfitReqAllowlist),
            RVA_CR_SKELETON_POSE_UPDATE => Some(Feature::SkeletonPose),
            RVA_CR_EXPR_PROCESS_ALL => Some(Feature::FaceEngine),
            RVA_SMH_UPDATE_BBOX | RVA_SMH_BUILD_SIM_DISPATCH => Some(Feature::GroomPhysics),
            RVA_SECMO_SYNC_NODE_FLAGS | RVA_SECMO_INIT_NODE_FLAGS => {
                Some(Feature::ClothSuppression)
            }
            RVA_AUD_SPEECH_PLAY => Some(Feature::SpeechLinePlay),
            _ => None,
        }
    }
}

/// RVAs whose entry bytes may legitimately be owned by another plugin. Excluded from the
/// whole-image prologue preflight so a single third-party trampoline does not cause a 0/N abort.
/// Includes `RVA_AUD_SPEECH_PLAY` (`aud_speech_line_play_q`), which `protagonist-swap.dll` also
/// hooks: degrading our speech trigger is preferable to aborting the whole plugin.
/// Note: `0x04DA4DB0` (crSkeleton::Update / C3) is not hooked at all — Modmee 0.42.7's
/// `st_hook_plan` and Kerosene's bodyshape both require its native 16-byte prologue to stay
/// pristine, so we leave it entirely to them.
pub const CONFLICT_RVAS: &[usize] = &[
    RVA_APPLY_OUTFIT,
    RVA_REQ_APPLY,
    RVA_CR_SKELETON_POSE_UPDATE,
    RVA_CR_EXPR_PROCESS_ALL,
    RVA_SMH_UPDATE_BBOX,
    RVA_SMH_BUILD_SIM_DISPATCH,
    RVA_SECMO_SYNC_NODE_FLAGS,
    RVA_SECMO_INIT_NODE_FLAGS,
    RVA_AUD_SPEECH_PLAY,
];

/// Bit `i` set means feature `i` lost at least one of its hooks and must degrade.
static FEATURE_DEGRADED: AtomicU8 = AtomicU8::new(0);

/// Set when a `Coexist` entry was already patched by another plugin (front-chained or degraded).
/// Lets semantic arbitration (e.g. Modmee's dress gate / look updates) activate only when a
/// foreign appearance plugin is actually present, keeping the standalone baseline unchanged.
static COEXIST_ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn note_coexist_entry() {
    COEXIST_ACTIVE.store(true, Ordering::Release);
}

/// Install-time snapshot of foreign entry ownership. Semantic outfit arbitration must use
/// runtime `modmee_loaded()` instead: Modmee front-chains its dress gate lazily after our hooks
/// are placed, so `COEXIST_ACTIVE` can still be false while Modmee is actively dressing the ped.
#[cfg(test)]
pub fn coexist_mode_active() -> bool {
    COEXIST_ACTIVE.load(Ordering::Acquire)
}

pub fn tier_for_rva(rva: usize) -> HookTier {
    if CONFLICT_RVAS.contains(&rva) {
        HookTier::Coexist
    } else {
        HookTier::Required
    }
}

pub fn note_hook_failed(rva: usize) {
    if let Some(feature) = Feature::from_rva(rva) {
        FEATURE_DEGRADED.fetch_or(1 << (feature as u8), Ordering::Release);
    }
}

pub fn feature_active(feature: Feature) -> bool {
    FEATURE_DEGRADED.load(Ordering::Acquire) & (1 << (feature as u8)) == 0
}

pub fn degraded_features() -> Vec<Feature> {
    let mask = FEATURE_DEGRADED.load(Ordering::Acquire);
    Feature::ALL
        .into_iter()
        .filter(|f| mask & (1 << (*f as u8)) != 0)
        .collect()
}

pub fn reset_for_install() {
    FEATURE_DEGRADED.store(0, Ordering::Release);
    COEXIST_ACTIVE.store(false, Ordering::Release);
}

/// Human-readable guidance emitted when a coexistence feature degrades.
pub fn remediation_hint(feature: Feature) -> &'static str {
    match feature {
        Feature::OutfitGuard | Feature::OutfitReqAllowlist => {
            "set modmee.ini dress_gate=0, or allow chainable front-hook on 0x02778520"
        }
        Feature::SkeletonPose | Feature::SkeletonUpdate => {
            "keep modmee.ini hook_chain=1 + pose_front=1 for front-chained pose merge, or set pose_front=0"
        }
        Feature::FaceEngine | Feature::GroomPhysics | Feature::ClothSuppression => {
            "another character-physics plugin owns this entry; scene grooming suppressed"
        }
        Feature::SpeechLinePlay => {
            "another mod (e.g. protagonist-swap.dll) owns aud_speech_line_play_q; speech trigger degraded"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::rva::RVA_SCR_UPDATE_ALL;

    #[test]
    fn conflict_rvas_are_exactly_coexist_tier() {
        for &rva in CONFLICT_RVAS {
            assert_eq!(tier_for_rva(rva), HookTier::Coexist, "rva {rva:#x}");
            assert!(Feature::from_rva(rva).is_some(), "rva {rva:#x}");
        }
        assert_eq!(tier_for_rva(RVA_SMH_UPDATE_BBOX), HookTier::Coexist);
        assert_eq!(tier_for_rva(RVA_SCR_UPDATE_ALL), HookTier::Required);
    }

    #[test]
    fn feature_degradation_tracks_associated_hooks() {
        reset_for_install();
        assert!(feature_active(Feature::GroomPhysics));
        note_hook_failed(RVA_SMH_BUILD_SIM_DISPATCH);
        assert!(!feature_active(Feature::GroomPhysics));
        assert!(feature_active(Feature::SkeletonPose));
        assert!(degraded_features().contains(&Feature::GroomPhysics));
        reset_for_install();
        assert!(degraded_features().is_empty());
    }

    #[test]
    fn coexist_mode_tracks_foreign_entry_ownership() {
        reset_for_install();
        assert!(!coexist_mode_active());
        note_coexist_entry();
        assert!(coexist_mode_active());
        reset_for_install();
        assert!(!coexist_mode_active());
    }
}
