//! **Pester** — 100% Native in-game Canon Dating App (`app_dating` / `UiDatingApp`) for VISF.
//!
//! Coexists cleanly alongside **Fappages** (`app_news`) and **Mandy Bootycall** (`WhatUp!`):
//! - Registers native `"Pester"` and `"Strangers"` Home tiles through VISE Game UI using the
//!   existing title texture keys; VISE owns Home Grid insertion, focus, and launch events.
//! - Uses the game's actual canon `app_dating` (`to_app_dating = 0xC1B3_C5BE`) flow:
//!   - `SCRN_App_Dating_Main` (`UiDatingApp`): full-screen vertical swipe card with custom AI-generated
//!     Vice City `512×1024` profile photo (`_profileTiledTextureId`), name/age (`_profileNameText`),
//!     gym/beach occupation (`_occupationText`), bio (`_bioText`), and native **Like** (`LIKE`) /
//!     **Dislike** (`DISLIKE`) / **Back** (`EXIT`) hotkeys across KB+M & Controller.
//!   - Pressing **Dislike** cycles smoothly through all 20 curated Vice City Gym & Beach women.
//!   - Pressing **Like** transitions via `to_dating_app_match` (`0x2540_5B31`) into the game's native
//!     **"IT'S A MATCH!"** screen (`SCRN_App_Dating_Match`) displaying Jason's avatar (`CONTACT_JASON`)
//!     alongside her matched profile photo, with a native **`CUiPrompt`** (`"Message <Name> on WhatUp!"`)
//!     that hops straight into VISF's live-verified **WhatUp!** chatroom (`rate_usd = 0`, free meetup!)
//!     and dispatches her real in-game 3D ped (`model_key` + `outfit_id`) at her real the Xbox title Vice City gym
//!     or Ocean Beach pickup spot (or straight up to Jason's crib if nearby), complete with exact
//!     skin-tone-matched nipples, areolas, and whitelisted `FEM_GENITALS`!

use std::cell::UnsafeCell;
use std::ffi::{CStr, CString};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::interaction::companion::CompanionSpec;
use crate::people::undress::{
    FemaleNudeProfile, ITEM_GENITALS_DEEP_BROWN, ITEM_GENITALS_FAIR_ASIAN, ITEM_GENITALS_LIGHT_CAU,
    ITEM_GENITALS_OLIVE_LATINA, ITEM_GENITALS_VICKI_TAN, MaleNudeProfile,
};
use crate::runtime::rva::{
    ActiveProtagonist, RVA_CREATE_PAR_DATAMODEL_NODE, RVA_PAR_ATTR_BINDING_RW,
    RVA_PAR_ATTR_BINDING_RW_VTABLE, RVA_PAR_DATAMODEL_BIND, RVA_PAR_MANAGER_PTR,
    RVA_PAR_REGISTER_STATIC, RVA_UI_DATAMODEL_BUILD_PATH, RVA_UI_DATAMODEL_MGR_PTR,
    RVA_UI_DATAMODEL_NOTIFY_PROP, RVA_UI_DATAMODEL_REGISTER_ROOT, active_protagonist, base,
    is_cellphone_active, is_on_mission, is_ped_live, is_valid_ptr, local_player_ped, rd,
    request_cellphone_transition,
};
use crate::util::math::Vec3;

// =================================================================================================
// Verified the Xbox title Vice City Gym & Ocean Beach Coordinates (`common.rpf/7a4b597030b89851.xml`)
// =================================================================================================

/// Ajax Gym (North Vice Beach) — `LOCATION_AJAX_NAME` (`NB24_GYM_2_GFA_BESPOKE`).
pub const GYM_AJAX_POS: Vec3 = Vec3::new(1407.91, 1776.23, 7.40);
/// Venus Fitness (South Beach / Ocean Beach) — `LOCATION_VENUSFITNESS_NAME` (`SB21_GYM_1_GFA`).
pub const GYM_VENUS_POS: Vec3 = Vec3::new(1599.93, 365.84, 4.30);
/// Zenith Gym (Downtown South) — `LOCATION_ZENITH_NAME` (`DN32C_GYM_1_GFA`).
pub const GYM_ZENITH_POS: Vec3 = Vec3::new(-817.72, -566.52, 4.92);
/// Dynamix Fitness (Crosstown North) — `LOCATION_DYNAMIX_FITNESS_NAME` (`NM09_GYM_1_GFA`).
pub const GYM_DYNAMIX_POS: Vec3 = Vec3::new(-367.27, 1510.53, 5.42);
/// Ocean Beach Sixth & Harper Promenade — `LOCATION_OCEAN_BEACH_SIXTH_HARPER_NAME`.
pub const SPOT_OCEAN_BEACH_POS: Vec3 = Vec3::new(1564.53, 216.90, 3.10);
/// Rico Huxley Hotel (Day Release `bil_fun`) — `LOCATION_RICO_HUXLEY_HOTELS_NAME`.
pub const SPOT_RICO_HUXLEY_POS: Vec3 = Vec3::new(-569.27, -608.78, 3.10);
/// The Vault Nightclub (Downtown Vice City) — `LOCATION_THE_VAULT_NAME`.
pub const CLUB_THE_VAULT_POS: Vec3 = Vec3::new(-785.20, 489.36, 3.00);
/// Doigt d'Or / VYB Club (Vice Beach) — `LOCATION_DOIGT_DOR_NAME`.
pub const CLUB_DOIGT_DOR_POS: Vec3 = Vec3::new(1969.84, 1121.94, 7.20);

mod data;
pub(crate) use data::*;

static LUCIA_MODE: AtomicBool = AtomicBool::new(false);
/// The app was last opened from the Strangers tile: cards and chats come from the saved strangers.
static STRANGERS_MODE: AtomicBool = AtomicBool::new(false);
static REMOVE_ARMED_CARD: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(usize::MAX);
static REMOVE_ARMED_MS: AtomicU64 = AtomicU64::new(0);

#[inline]
pub fn is_lucia_mode() -> bool {
    LUCIA_MODE.load(Ordering::Acquire)
}

#[inline]
pub fn active_profiles() -> std::sync::Arc<[PesterProfile]> {
    if !is_lucia_mode() && STRANGERS_MODE.load(Ordering::Acquire) {
        return crate::people::strangers::roster();
    }
    standard_profiles()
}

pub fn standard_profiles() -> std::sync::Arc<[PesterProfile]> {
    use std::sync::{Arc, OnceLock};
    static LUCIA_DATES: OnceLock<Arc<[PesterProfile]>> = OnceLock::new();
    static WOMEN: OnceLock<Arc<[PesterProfile]>> = OnceLock::new();
    if is_lucia_mode() {
        // Keep the existing men's chat indices stable. New rows use the same
        // female profiles, portraits and native WhatUp! flow as the first roster.
        LUCIA_DATES
            .get_or_init(|| {
                PESTER_MALE_PROFILES
                    .iter()
                    .chain(PESTER_PROFILES.iter())
                    .copied()
                    .collect()
            })
            .clone()
    } else {
        WOMEN.get_or_init(|| Arc::from(PESTER_PROFILES)).clone()
    }
}

fn localized_card_name(profile: &PesterProfile) -> CString {
    let card_name = profile
        .card_name_cstr
        .to_str()
        .expect("static card name is UTF-8");
    let suffix = card_name
        .strip_prefix(profile.display_name)
        .expect("card name starts with its profile name");
    let name = crate::vise::i18n::translate_for("zh-CN", profile.display_name);
    CString::new(format!("{name}{suffix}")).expect("static card name contains no NUL byte")
}

pub fn active_profile_to_companion_spec(idx: usize) -> CompanionSpec {
    let lucia = is_lucia_mode();
    let list = standard_profiles();
    let i = idx.min(list.len() - 1);
    let mut spec = list[i].to_companion_spec(i);
    if lucia && i < MALE_PROFILE_COUNT {
        spec.male_nude_profile = Some(PESTER_MALE_NUDE_PROFILES[i]);
    }
    spec
}

// =================================================================================================
// DataModel Hashes & Transitions (Verified Against `data.rpf/7586dd004de05e68.rpf`)
// =================================================================================================

// Native `UiDatingApp` DataModel hashes (`3e82adb79cb1e9d6.zmt` & `28ae7611505eb49f.zmt`)
pub const HASH_UI_DATING_APP: u32 = 0x22B1_C328; // CS_JOAAT("UiDatingApp")
const HASH_BACK_PROMPT_TEXT_LABEL: u32 = 0x4B77_7F51; // CS_JOAAT("_backPromptTextLabel")
const HASH_PROFILE_NAME_TEXT: u32 = 0xA6DD_A3CB; // CS_JOAAT("_profileNameText")
const HASH_OCCUPATION_TEXT: u32 = 0xEDA8_58F3; // CS_JOAAT("_occupationText")
const HASH_BIO_TEXT: u32 = 0x47E9_4F01; // CS_JOAAT("_bioText")
const HASH_MATCHED_TEXT: u32 = 0xF480_14C6; // CS_JOAAT("_matchedText")
const HASH_PROFILE_TILED_TEX_ID: u32 = 0xFD5B_009D; // CS_JOAAT("_profileTiledTextureId")
const HASH_FRONT_PROFILE_TILED_TEX_ID: u32 = 0x857E_791E; // CS_JOAAT("_frontProfileTiledTextureId")
const HASH_REAR_PROFILE_TILED_TEX_ID: u32 = 0x319A_7625; // CS_JOAAT("_rearProfileTiledTextureId")

// Our registered DataModel root & embedded `PAR_TYPE_STRUCT` children
pub const HASH_ROOT_PESTER: u32 = 0x37EE_DA44; // CS_JOAAT("PesterRoot")
const HASH_STRUCT_PESTER_DATING: u32 = 0x9A36_E4DF; // CS_JOAAT("PesterDatingApp")
const HASH_FIELD_DATING: u32 = 0x1AA6_B381; // CS_JOAAT("_dating")

/// The mod supplies the Strangers artwork for this unused app icon in memory.
const TXT_STRANGERS_APP_NAME: u32 = 0xBEBE_5402;
const TXT_RATES_TITLE: u32 = 0xBEBE_5403;
const TXT_RATES_STATUS: u32 = 0xBEBE_5404;
const TXT_RATES_INSTRUCTIONS: u32 = 0xBEBE_5405;
const TXT_RATES_BACK: u32 = 0xBEBE_5406;
const STRANGER_LABEL_ROW: u32 = 128;

// Cellphone `UIScriptEvent` & transition hashes (verified in `d24831fcada6f813.zmt` & `3e82adb79cb1e9d6.zmt`)
const EV_LIKE_CI: u32 = 0xAA1C_8D48; // CI_JOAAT("LIKE")
const EV_LIKE_CS: u32 = 0x2AE6_3171; // CS_JOAAT("LIKE")
const EV_DISLIKE_CI: u32 = 0xE23D_65CC; // CI_JOAAT("DISLIKE")
const EV_DISLIKE_CS: u32 = 0xBC28_44A5; // CS_JOAAT("DISLIKE")
const EV_EXIT_CI: u32 = 0x728E_4B44;
const EV_EXIT_CS: u32 = 0xBF6F_79CF;
const EV_TEMP_EXIT_CI: u32 = 0xDE4D_21CB;
const EV_TEMP_EXIT_CS: u32 = 0x15CA_731E;

const TRANS_TO_APP_DATING: u32 = 0xC1B3_C5BE; // CI_JOAAT("to_app_dating")
const TRANS_TO_DATING_APP_MATCH: u32 = 0x2540_5B31; // CI_JOAAT("to_dating_app_match")
const TRANS_EXIT_APP: u32 = 0xF3D4_D121; // CI_JOAAT("exit_app")

// Disjoint custom label hash ranges (`0xBEBE_5400..5401` app UI + `0xBEBE_6000..64FF` 256-slot per-profile stride)
pub const TXT_PESTER_APP_NAME: u32 = 0xBEBE_5400;
const TXT_PESTER_BACK: u32 = 0xBEBE_5401;
const TXT_PESTER_NAME_BASE: u32 = 0xBEBE_6000; // +0..255 (WhatUp! / prompt display name)
const TXT_PESTER_CARD_NAME_BASE: u32 = 0xBEBE_6100; // +0..255 ("Valeria, 24")
const TXT_PESTER_OCC_BASE: u32 = 0xBEBE_6200; // +0..255
const TXT_PESTER_BIO_BASE: u32 = 0xBEBE_6300; // +0..255
const TXT_PESTER_MATCHED_BASE: u32 = 0xBEBE_6400; // +0..255

const PAR_TYPE_STRING: u8 = 0x0B;
const PAR_TYPE_STRUCT: u8 = 0x0C;
const PAR_STR_SUBTYPE_HASH32: u8 = 0x07;
const PAR_STR_SUBTYPE_HASH64: u8 = 0x0E;
const PAR_STRUCT_SUBTYPE_EMBEDDED: u8 = 0x00;

// =================================================================================================
// Runtime State
// =================================================================================================

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PesterView {
    Closed = 0,
    Swiping = 1,
    Matched = 2,
    Rates = 3,
}

static UNLOCKED_CACHED: AtomicBool = AtomicBool::new(false);
static REGISTERED: AtomicBool = AtomicBool::new(false);
static REGISTERING: AtomicBool = AtomicBool::new(false);
static LOGGED_REG_FAIL: AtomicBool = AtomicBool::new(false);

static VIEW_STATE: AtomicU8 = AtomicU8::new(PesterView::Closed as u8);
static PENDING_VISE_LAUNCH: AtomicU8 = AtomicU8::new(0);
static PENDING_MATCH_CHAT: AtomicBool = AtomicBool::new(false);
const PROFILE_PICTURE_RETRY_MS: u64 = 2_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProfilePictureSource {
    Stock,
    Pester(usize),
    Stranger(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ProfilePictureRequest {
    identity: u64,
    source: ProfilePictureSource,
}

#[derive(Default)]
struct ProfilePictureState {
    pending: Option<ProfilePictureRequest>,
    loaded: Option<(ProfilePictureRequest, u64)>,
    retry_at: u64,
    pinned: bool,
    next_slot: usize,
}

impl ProfilePictureState {
    fn request(&mut self, request: ProfilePictureRequest) -> u64 {
        if self.loaded.is_some_and(|(loaded, _)| loaded == request) {
            self.pending = None;
            return self.loaded.unwrap().1;
        }
        if self.pending != Some(request) {
            self.pending = Some(request);
            self.retry_at = 0;
        }
        0
    }

    fn key_for(&self, identity: u64) -> Option<u64> {
        self.loaded
            .filter(|(request, _)| request.identity == identity)
            .map(|(_, key)| key)
    }

    fn reserve(&mut self, identity: u64) -> Option<u64> {
        let key = self.key_for(identity)?;
        self.pinned = true;
        Some(key)
    }

    fn can_attempt(&self, now: u64) -> bool {
        self.pending.is_some() && !self.pinned && now >= self.retry_at
    }

    fn attempt(
        &mut self,
        now: u64,
        load: impl FnOnce(ProfilePictureRequest, usize) -> Option<u64>,
    ) -> Result<Option<u64>, ProfilePictureRequest> {
        let Some(request) = self.pending.filter(|_| self.can_attempt(now)) else {
            return Ok(None);
        };
        let Some(key) = load(request, self.next_slot).filter(|&key| key != 0) else {
            self.retry_at = now.saturating_add(PROFILE_PICTURE_RETRY_MS);
            return Err(request);
        };
        self.loaded = Some((request, key));
        if request.source != ProfilePictureSource::Stock {
            self.next_slot ^= 1;
        }
        self.pending = None;
        self.retry_at = 0;
        Ok(Some(key))
    }
}

static PROFILE_PICTURE: Mutex<ProfilePictureState> = Mutex::new(ProfilePictureState {
    pending: None,
    loaded: None,
    retry_at: 0,
    pinned: false,
    next_slot: 0,
});
static ACTIVE_PROFILE_IDX: AtomicI32 = AtomicI32::new(0);
static CARD_NOTIFY_FRAMES: AtomicU8 = AtomicU8::new(0);
static MATCH_NOTIFY_FRAMES: AtomicU8 = AtomicU8::new(0);
static PESTER_PROMPT_SHOWN: AtomicBool = AtomicBool::new(false);
static MATCH_OPENED_AT_MS: AtomicU64 = AtomicU64::new(0);
static SWIPE_RETURNED_AT_MS: AtomicU64 = AtomicU64::new(0);
static LOGGED_REDIRECTS: AtomicU32 = AtomicU32::new(0);
static LOGGED_UNHANDLED: AtomicU32 = AtomicU32::new(0);

// =================================================================================================
// `rage::parStructure` ABI (Identical to Live-Verified `phone/fappages.rs`)
// =================================================================================================

#[repr(C, packed)]
#[derive(Copy, Clone)]
struct ParMemberStringData {
    extra_attributes: u64,
    extra_data: u64,
    offset: u64,
    name_hash: u32,
    par_type: u8,
    par_subtype: u8,
    flags: u16,
    visit_flags: u16,
    extra_flags: u16,
    max_len: u32,
}

impl ParMemberStringData {
    const fn new(name_hash: u32, par_subtype: u8, extra_flags: u16) -> Self {
        Self {
            extra_attributes: 0,
            extra_data: 0,
            offset: 0,
            name_hash,
            par_type: PAR_TYPE_STRING,
            par_subtype,
            flags: 0x0001,
            visit_flags: 0xFFFF,
            extra_flags,
            max_len: 0,
        }
    }
}

#[repr(C, packed)]
#[derive(Copy, Clone)]
struct ParMemberStructData {
    extra_attributes: u64,
    extra_data: u64,
    offset: u64,
    name_hash: u32,
    par_type: u8,
    par_subtype: u8,
    flags: u16,
    visit_flags: u16,
    extra_flags: u16,
    structure_ptr: u64,
    _reserved: [u8; 20],
}

impl ParMemberStructData {
    const fn new_embedded(name_hash: u32) -> Self {
        Self {
            extra_attributes: 0,
            extra_data: 0,
            offset: 0,
            name_hash,
            par_type: PAR_TYPE_STRUCT,
            par_subtype: PAR_STRUCT_SUBTYPE_EMBEDDED,
            flags: 0x0001,
            visit_flags: 0xFFFF,
            extra_flags: 0,
            structure_ptr: 0,
            _reserved: [0u8; 20],
        }
    }
}

#[repr(C, packed)]
struct ParStructureStaticData<const N: usize> {
    par_struct: usize,
    blob_ptr: usize,
    struct_name_hash: u32,
    struct_size: u32,
    flags: u16,
    member_offsets: [u32; N],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct SharedPtr16 {
    ptr: usize,
    ctrl: usize,
}

struct SyncCell<T>(UnsafeCell<T>);
unsafe impl<T> Sync for SyncCell<T> {}
impl<T> SyncCell<T> {
    const fn new(v: T) -> Self {
        Self(UnsafeCell::new(v))
    }
    #[inline]
    fn get(&self) -> *mut T {
        self.0.get()
    }
}

// --- DataModel C++ structs ---

#[repr(C, align(8))]
#[derive(Copy, Clone)]
struct DatingAppData {
    back_prompt_text_label: u32,
    profile_name_text: u32,
    occupation_text: u32,
    bio_text: u32,
    matched_text: u32,
    _pad: u32,
    profile_tiled_tex_id: u64,
    front_profile_tiled_tex_id: u64,
    rear_profile_tiled_tex_id: u64,
}

#[repr(C, align(8))]
struct PesterRootData {
    dating: DatingAppData,
}

// --- Packed `parStructure` member blobs ---

#[repr(C, packed)]
struct DatingAppBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 8],
    m_back_prompt: ParMemberStringData,
    m_profile_name: ParMemberStringData,
    m_occupation: ParMemberStringData,
    m_bio: ParMemberStringData,
    m_matched: ParMemberStringData,
    m_profile_tex: ParMemberStringData,
    m_front_tex: ParMemberStringData,
    m_rear_tex: ParMemberStringData,
}

impl DatingAppBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 8,
            rel_offsets: [
                core::mem::offset_of!(Self, m_back_prompt) as u16,
                core::mem::offset_of!(Self, m_profile_name) as u16,
                core::mem::offset_of!(Self, m_occupation) as u16,
                core::mem::offset_of!(Self, m_bio) as u16,
                core::mem::offset_of!(Self, m_matched) as u16,
                core::mem::offset_of!(Self, m_profile_tex) as u16,
                core::mem::offset_of!(Self, m_front_tex) as u16,
                core::mem::offset_of!(Self, m_rear_tex) as u16,
            ],
            m_back_prompt: ParMemberStringData::new(
                HASH_BACK_PROMPT_TEXT_LABEL,
                PAR_STR_SUBTYPE_HASH32,
                0x0000,
            ),
            m_profile_name: ParMemberStringData::new(
                HASH_PROFILE_NAME_TEXT,
                PAR_STR_SUBTYPE_HASH32,
                0x0000,
            ),
            m_occupation: ParMemberStringData::new(
                HASH_OCCUPATION_TEXT,
                PAR_STR_SUBTYPE_HASH32,
                0x0000,
            ),
            m_bio: ParMemberStringData::new(HASH_BIO_TEXT, PAR_STR_SUBTYPE_HASH32, 0x0000),
            m_matched: ParMemberStringData::new(HASH_MATCHED_TEXT, PAR_STR_SUBTYPE_HASH32, 0x0000),
            m_profile_tex: ParMemberStringData::new(
                HASH_PROFILE_TILED_TEX_ID,
                PAR_STR_SUBTYPE_HASH64,
                0x0002,
            ),
            m_front_tex: ParMemberStringData::new(
                HASH_FRONT_PROFILE_TILED_TEX_ID,
                PAR_STR_SUBTYPE_HASH64,
                0x0002,
            ),
            m_rear_tex: ParMemberStringData::new(
                HASH_REAR_PROFILE_TILED_TEX_ID,
                PAR_STR_SUBTYPE_HASH64,
                0x0002,
            ),
        }
    }
}

#[repr(C, packed)]
struct PesterRootBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 1],
    m_dating: ParMemberStructData,
}

impl PesterRootBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 1,
            rel_offsets: [core::mem::offset_of!(Self, m_dating) as u16],
            m_dating: ParMemberStructData::new_embedded(HASH_FIELD_DATING),
        }
    }
}

const _: () = {
    assert!(core::mem::size_of::<ParMemberStringData>() == 40);
    assert!(core::mem::size_of::<ParMemberStructData>() == 64);
};

// --- Static instances ---

static ROOT_DATA: SyncCell<PesterRootData> = SyncCell::new(PesterRootData {
    dating: DatingAppData {
        back_prompt_text_label: TXT_PESTER_BACK,
        profile_name_text: TXT_PESTER_CARD_NAME_BASE,
        occupation_text: TXT_PESTER_OCC_BASE,
        bio_text: TXT_PESTER_BIO_BASE,
        matched_text: TXT_PESTER_MATCHED_BASE,
        _pad: 0,
        profile_tiled_tex_id: PHOTO_VALERIA,
        front_profile_tiled_tex_id: PHOTO_VALERIA,
        rear_profile_tiled_tex_id: TEX_CONTACT_JASON,
    },
});

static DATING_APP_BLOB: SyncCell<DatingAppBlob> = SyncCell::new(DatingAppBlob::new());
static ROOT_BLOB: SyncCell<PesterRootBlob> = SyncCell::new(PesterRootBlob::new());

static DATING_APP_STATIC: SyncCell<ParStructureStaticData<8>> =
    SyncCell::new(ParStructureStaticData {
        par_struct: 0,
        blob_ptr: 0,
        struct_name_hash: HASH_STRUCT_PESTER_DATING,
        struct_size: core::mem::size_of::<DatingAppData>() as u32,
        flags: 0x0180,
        member_offsets: [
            core::mem::offset_of!(DatingAppData, back_prompt_text_label) as u32,
            core::mem::offset_of!(DatingAppData, profile_name_text) as u32,
            core::mem::offset_of!(DatingAppData, occupation_text) as u32,
            core::mem::offset_of!(DatingAppData, bio_text) as u32,
            core::mem::offset_of!(DatingAppData, matched_text) as u32,
            core::mem::offset_of!(DatingAppData, profile_tiled_tex_id) as u32,
            core::mem::offset_of!(DatingAppData, front_profile_tiled_tex_id) as u32,
            core::mem::offset_of!(DatingAppData, rear_profile_tiled_tex_id) as u32,
        ],
    });

static ROOT_STATIC: SyncCell<ParStructureStaticData<1>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: HASH_ROOT_PESTER,
    struct_size: core::mem::size_of::<PesterRootData>() as u32,
    flags: 0x0180,
    member_offsets: [core::mem::offset_of!(PesterRootData, dating) as u32],
});

static OWN_ROOT_SP: SyncCell<SharedPtr16> = SyncCell::new(SharedPtr16 { ptr: 0, ctrl: 0 });

// =================================================================================================
// Public Lifecycle & Labels
// =================================================================================================

#[inline]
pub fn is_enabled() -> bool {
    crate::is_enabled()
}

#[inline]
pub fn should_expose_pester() -> bool {
    is_enabled() && UNLOCKED_CACHED.load(Ordering::Acquire)
}

pub(crate) fn registered() -> bool {
    REGISTERED.load(Ordering::Acquire)
}

#[inline]
pub fn is_open() -> bool {
    VIEW_STATE.load(Ordering::Acquire) != PesterView::Closed as u8
}

#[inline]
pub fn wants_match_message_prompt() -> bool {
    VIEW_STATE.load(Ordering::Acquire) == PesterView::Matched as u8 && is_cellphone_active()
}

pub fn active_match_prompt_label() -> Option<String> {
    if !wants_match_message_prompt() {
        return None;
    }
    let list = active_profiles();
    let idx = ACTIVE_PROFILE_IDX
        .load(Ordering::Acquire)
        .clamp(0, (list.len() - 1) as i32) as usize;
    let p = &list[idx];
    Some(crate::vise::i18n::translate_owned(&format!(
        "Message {} on WhatUp!",
        p.display_name
    )))
}

/// Native Like/Accept on a stranger's card: the first press asks, the second one removes her.
pub fn on_remove_pressed(now_ms: u64) {
    let list = active_profiles();
    let idx = ACTIVE_PROFILE_IDX
        .load(Ordering::Acquire)
        .clamp(0, (list.len() - 1) as i32) as usize;
    if list[idx].model_key == 0 {
        return;
    }
    // Second press within 4 s on the same card removes her; then it starts over, so one
    // confirmation never removes more than one person.
    let armed = REMOVE_ARMED_MS.swap(now_ms, Ordering::AcqRel);
    let armed_card = REMOVE_ARMED_CARD.swap(idx, Ordering::AcqRel);
    if armed == 0
        || now_ms.saturating_sub(armed) > 4_000
        || armed_card != idx
        || now_ms.saturating_sub(armed) < 250
    {
        if armed != 0 && now_ms.saturating_sub(armed) < 250 && armed_card == idx {
            REMOVE_ARMED_MS.store(armed, Ordering::Release); // key repeat: ignore
            return;
        }
        let text = format!("Press it again to remove {}.", list[idx].display_name);
        crate::people::undress::request_toast("STRANGERS", &text, 3.5);
        return;
    }
    REMOVE_ARMED_MS.store(0, Ordering::Release);
    crate::people::strangers::forget(list[idx].portrait_tex_id);
    load_profile_into_card(idx.min(active_profiles().len() - 1));
}

/// Queues an actionable VISE page after the match transition settles.
pub fn pump_phone_prompt() {
    if PENDING_MATCH_CHAT.load(Ordering::Acquire)
        || PESTER_PROMPT_SHOWN.load(Ordering::Acquire)
        || crate::is_scene_active()
        || crate::runtime::rva::is_game_paused()
        || crate::now_ms().saturating_sub(MATCH_OPENED_AT_MS.load(Ordering::Acquire)) < 350
    {
        return;
    }
    if let Some(label) = active_match_prompt_label() {
        let list = active_profiles();
        let idx = ACTIVE_PROFILE_IDX
            .load(Ordering::Acquire)
            .clamp(0, (list.len() - 1) as i32) as usize;
        let profile = &list[idx];
        let body = crate::vise::i18n::translate_cstr(profile.matched_cstr).to_string_lossy();
        match crate::ui::native_ui::open_phone_action(
            crate::ui::native_ui::PhoneAction::Pester,
            profile.display_name,
            &body,
            &label,
        ) {
            crate::ui::native_ui::PhoneActionOpen::Queued => {
                PESTER_PROMPT_SHOWN.store(true, Ordering::Release);
                tracing::info!("intimacy/pester: queued VISE match action page for profile #{idx}");
            }
            crate::ui::native_ui::PhoneActionOpen::Failed => {
                PESTER_PROMPT_SHOWN.store(true, Ordering::Release);
            }
            crate::ui::native_ui::PhoneActionOpen::Busy => {}
        }
    }
}

fn sync_roster_for_protagonist(is_lucia: bool) {
    LUCIA_MODE.store(is_lucia, Ordering::Release);
    STRANGERS_MODE.store(false, Ordering::Release);
    ACTIVE_PROFILE_IDX.store(0, Ordering::Release);
    register_profile_labels(&standard_profiles());
    load_profile_into_card(0);
}

pub fn register_profile_labels(list: &[PesterProfile]) {
    static MATCHED_FEMALE: OnceLock<Vec<CString>> = OnceLock::new();
    static MATCHED_MALE: OnceLock<Vec<CString>> = OnceLock::new();
    static CARD_NAMES_FEMALE: OnceLock<Vec<CString>> = OnceLock::new();
    static CARD_NAMES_MALE: OnceLock<Vec<CString>> = OnceLock::new();
    let lucia = is_lucia_mode();
    let (matched, card_names) = if crate::vise::i18n::is_chinese() {
        let cache = if lucia {
            &MATCHED_MALE
        } else {
            &MATCHED_FEMALE
        };
        let matched = cache.get_or_init(|| {
            list.iter()
                .map(|p| {
                    let text = format!(
                        "You and {} matched on Pester! Use the message prompt to contact them on WhatUp!",
                        p.display_name
                    );
                    CString::new(crate::vise::i18n::translate_owned_for("zh-CN", &text))
                        .expect("static profile name contains a NUL byte")
                })
                .collect()
        });
        let card_cache = if lucia {
            &CARD_NAMES_MALE
        } else {
            &CARD_NAMES_FEMALE
        };
        let card_names = card_cache.get_or_init(|| list.iter().map(localized_card_name).collect());
        (Some(matched), Some(card_names))
    } else {
        (None, None)
    };
    for (i, p) in list.iter().enumerate() {
        let idx = p.label_row(i);
        crate::vise::pause_entries::set_label(
            TXT_PESTER_NAME_BASE + idx,
            Some(p.display_name_cstr),
        );
        let card_name = card_names.map_or(p.card_name_cstr, |names| names[i].as_c_str());
        crate::vise::pause_entries::set_label(TXT_PESTER_CARD_NAME_BASE + idx, Some(card_name));
        crate::vise::pause_entries::set_label(TXT_PESTER_OCC_BASE + idx, Some(p.occupation_cstr));
        crate::vise::pause_entries::set_label(TXT_PESTER_BIO_BASE + idx, Some(p.bio_cstr));
        let matched_text = matched.map_or(p.matched_cstr, |texts| texts[i].as_c_str());
        crate::vise::pause_entries::set_label(TXT_PESTER_MATCHED_BASE + idx, Some(matched_text));
    }
}

/// Registers all static Pester profile labels via `crate::vise::pause_entries`.
pub fn register_labels() {
    crate::vise::pause_entries::set_label(
        TXT_PESTER_APP_NAME,
        Some(crate::vise::i18n::translate_cstr(c"Pester")),
    );
    crate::vise::pause_entries::set_label(
        TXT_STRANGERS_APP_NAME,
        Some(crate::vise::i18n::translate_cstr(c"Strangers")),
    );
    crate::vise::pause_entries::set_label(
        TXT_PESTER_BACK,
        Some(crate::vise::i18n::translate_cstr(c"Back")),
    );
    crate::vise::pause_entries::set_label(TXT_RATES_TITLE, Some(c"Fappages Rates"));
    crate::vise::pause_entries::set_label(
        TXT_RATES_INSTRUCTIONS,
        Some(c"Dislike: Standard ($250-$450)\nLike: VIP ($400-$750)\nBack: Pause listing"),
    );
    crate::vise::pause_entries::set_label(TXT_RATES_BACK, Some(c"Pause listing"));
    sync_roster_for_protagonist(is_lucia_mode());
}

fn close_pester_state() {
    REMOVE_ARMED_MS.store(0, Ordering::Release);
    let was_open =
        VIEW_STATE.swap(PesterView::Closed as u8, Ordering::AcqRel) != PesterView::Closed as u8;
    PENDING_MATCH_CHAT.store(false, Ordering::Release);
    if PESTER_PROMPT_SHOWN.swap(false, Ordering::AcqRel) {
        crate::ui::native_ui::cancel_phone_action(crate::ui::native_ui::PhoneAction::Pester);
    }
    CARD_NOTIFY_FRAMES.store(0, Ordering::Release);
    MATCH_NOTIFY_FRAMES.store(0, Ordering::Release);
    if was_open {
        tracing::info!("intimacy/pester: closed Pester app cleanly");
    }
}

fn return_from_match() {
    if VIEW_STATE
        .compare_exchange(
            PesterView::Matched as u8,
            PesterView::Swiping as u8,
            Ordering::AcqRel,
            Ordering::Acquire,
        )
        .is_err()
    {
        return;
    }
    SWIPE_RETURNED_AT_MS.store(crate::now_ms(), Ordering::Release);
    let list = active_profiles();
    let cur = ACTIVE_PROFILE_IDX
        .load(Ordering::Acquire)
        .clamp(0, (list.len() - 1) as i32) as usize;
    let next = next_card(cur, list.len());
    load_profile_into_card(next);
    let ok = request_cellphone_transition(TRANS_TO_DATING_APP_MATCH);
    tracing::info!(
        "intimacy/pester: back from match screen -> returning to swipe deck on #{next} '{}' (ok={ok})",
        list[next].display_name
    );
}

// =================================================================================================
// DataModel Registration (Runs Once on the Xbox title UI Thread)
// =================================================================================================

fn get_ui_datamodel_mgr(b: usize) -> Option<usize> {
    let mgr = unsafe { rd::<usize>(b + RVA_UI_DATAMODEL_MGR_PTR)? };
    if !is_valid_ptr(mgr) {
        return None;
    }
    if unsafe { rd::<u8>(mgr + 0x82B10) } != Some(1) {
        return None;
    }
    Some(mgr)
}

unsafe fn register_par_structure<const N: usize>(
    b: usize,
    static_data: *mut ParStructureStaticData<N>,
    blob_ptr: *mut u8,
    rw_attr_ptr: usize,
) -> Option<usize> {
    unsafe {
        let count = core::ptr::read_unaligned(blob_ptr.add(1) as *const u16) as usize;
        debug_assert_eq!(count, N);
        for i in 0..count {
            let rel_off = core::ptr::read_unaligned(blob_ptr.add(3 + i * 2) as *const u16) as usize;
            core::ptr::write_unaligned(blob_ptr.add(rel_off) as *mut u64, rw_attr_ptr as u64);
        }
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*static_data).blob_ptr),
            blob_ptr as usize,
        );
    }
    let register_static: unsafe extern "win64" fn(usize, usize) -> usize =
        unsafe { core::mem::transmute(b + RVA_PAR_REGISTER_STATIC) };
    let par_struct = unsafe { register_static(static_data as usize, 0) };
    is_valid_ptr(par_struct).then_some(par_struct)
}

unsafe fn bind_and_register_node(
    b: usize,
    ui_mgr: usize,
    root_hash: u32,
    par_struct: usize,
    cpp_struct: usize,
    own_slot: *mut SharedPtr16,
) -> bool {
    let create_node: unsafe extern "win64" fn(*mut SharedPtr16, *const u32) =
        unsafe { core::mem::transmute(b + RVA_CREATE_PAR_DATAMODEL_NODE) };
    let mut sp = SharedPtr16::default();
    let hash_val = root_hash;
    unsafe { create_node(&mut sp, &hash_val) };
    if !is_valid_ptr(sp.ptr) || !is_valid_ptr(sp.ctrl) {
        return false;
    }

    let bind_node: unsafe extern "win64" fn(usize, usize, usize, u32) =
        unsafe { core::mem::transmute(b + RVA_PAR_DATAMODEL_BIND) };
    unsafe { bind_node(sp.ptr, cpp_struct, par_struct, 0) };
    unsafe { *own_slot = sp };

    let strong_ref = unsafe { &*((sp.ctrl + 8) as *const AtomicI32) };
    strong_ref.fetch_add(1, Ordering::AcqRel);
    let mut sp_iface = SharedPtr16 {
        ptr: sp.ptr + 8,
        ctrl: sp.ctrl,
    };
    let register_root: unsafe extern "win64" fn(usize, *mut SharedPtr16) =
        unsafe { core::mem::transmute(b + RVA_UI_DATAMODEL_REGISTER_ROOT) };
    unsafe { register_root(ui_mgr, &mut sp_iface) };
    true
}

pub fn ensure_registered_ui_thread() -> bool {
    if REGISTERED.load(Ordering::Acquire) {
        return true;
    }
    let b = base();
    if b == 0 {
        return false;
    }
    let Some(ui_mgr) = get_ui_datamodel_mgr(b) else {
        return false;
    };
    let Some(par_mgr) = (unsafe { rd::<usize>(b + RVA_PAR_MANAGER_PTR) }) else {
        return false;
    };
    if !is_valid_ptr(par_mgr) {
        return false;
    }
    let rw_attr_ptr = b + RVA_PAR_ATTR_BINDING_RW;
    if unsafe { rd::<usize>(rw_attr_ptr) } != Some(b + RVA_PAR_ATTR_BINDING_RW_VTABLE) {
        if !LOGGED_REG_FAIL.swap(true, Ordering::Relaxed) {
            tracing::warn!("intimacy/pester: rw_attr vtable mismatch — aborting registration");
        }
        return false;
    }
    if REGISTERING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return REGISTERED.load(Ordering::Acquire);
    }

    let ok = unsafe {
        let Some(dating_ps) = register_par_structure(
            b,
            DATING_APP_STATIC.get(),
            DATING_APP_BLOB.get() as *mut u8,
            rw_attr_ptr,
        ) else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };

        let rb = ROOT_BLOB.get();
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_dating.structure_ptr),
            dating_ps as u64,
        );

        let Some(root_ps) =
            register_par_structure(b, ROOT_STATIC.get(), rb as *mut u8, rw_attr_ptr)
        else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };

        bind_and_register_node(
            b,
            ui_mgr,
            HASH_ROOT_PESTER,
            root_ps,
            ROOT_DATA.get() as usize,
            OWN_ROOT_SP.get(),
        )
    };

    if ok {
        REGISTERED.store(true, Ordering::Release);
        tracing::info!(
            "intimacy/pester: registered PesterRoot + UiDatingApp ({PROFILE_COUNT} Vice City profiles)"
        );
    } else {
        tracing::warn!("intimacy/pester: failed to register PesterRoot DataModel");
    }
    REGISTERING.store(false, Ordering::Release);
    ok
}

fn notify_datamodel_property(path: &[u32]) {
    let b = base();
    if b == 0 || path.is_empty() {
        return;
    }
    let Some(ui_mgr) = get_ui_datamodel_mgr(b) else {
        return;
    };
    let mut pair = [0u32; 2];
    unsafe {
        let build_path: unsafe extern "win64" fn(*mut [u32; 2], *const u32, usize) =
            core::mem::transmute(b + RVA_UI_DATAMODEL_BUILD_PATH);
        build_path(&mut pair, path.as_ptr(), path.len());
        let notify: unsafe extern "win64" fn(usize, *const [u32; 2]) =
            core::mem::transmute(b + RVA_UI_DATAMODEL_NOTIFY_PROP);
        notify(ui_mgr, &pair);
    }
}

// =================================================================================================
// Native Hooks Called Cleanly From `phone/mod.rs`
// =================================================================================================

#[inline]
fn is_pester_dating_prop(prop_hash: u32) -> bool {
    matches!(
        prop_hash,
        HASH_BACK_PROMPT_TEXT_LABEL
            | HASH_PROFILE_NAME_TEXT
            | HASH_OCCUPATION_TEXT
            | HASH_BIO_TEXT
            | HASH_MATCHED_TEXT
            | HASH_PROFILE_TILED_TEX_ID
            | HASH_FRONT_PROFILE_TILED_TEX_ID
            | HASH_REAR_PROFILE_TILED_TEX_ID
    )
}

/// Called from `phone/mod.rs::hook_ui_datamodel_path_canonicalize`.
/// While Pester is open (`VIEW_STATE != Closed`), redirects `UiDatingApp.<prop>` to
/// `[PesterRoot, _dating, <prop>]` symmetrically for link & unlink.
pub unsafe fn maybe_redirect_dating_path(path_ptr: usize) -> bool {
    if !is_open() || !should_expose_pester() || !is_valid_ptr(path_ptr) {
        return false;
    }
    let Some(span_ptr) = (unsafe { rd::<usize>(path_ptr) }) else {
        return false;
    };
    let Some(span_len) = (unsafe { rd::<usize>(path_ptr + 0x08) }) else {
        return false;
    };
    if span_len != 2 || !is_valid_ptr(span_ptr) {
        return false;
    }
    let Some(h0) = (unsafe { rd::<u32>(span_ptr) }) else {
        return false;
    };
    if h0 != HASH_UI_DATING_APP {
        return false;
    }
    let Some(h1) = (unsafe { rd::<u32>(span_ptr + 4) }) else {
        return false;
    };
    if !is_pester_dating_prop(h1) || !ensure_registered_ui_thread() {
        return false;
    }

    unsafe {
        let hashes_ptr = (path_ptr + 0x10) as *mut u32;
        core::ptr::write(hashes_ptr.add(0), HASH_ROOT_PESTER);
        core::ptr::write(hashes_ptr.add(1), HASH_FIELD_DATING);
        core::ptr::write(hashes_ptr.add(2), h1);
        core::ptr::write(path_ptr as *mut usize, hashes_ptr as usize);
        core::ptr::write((path_ptr + 0x08) as *mut usize, 3usize);
        core::ptr::write((path_ptr + 0xD0) as *mut i32, 3i32);
    }

    if LOGGED_REDIRECTS.load(Ordering::Relaxed) < 32 {
        LOGGED_REDIRECTS.fetch_add(1, Ordering::Relaxed);
        tracing::info!(
            "intimacy/pester: routed UiDatingApp.{h1:#010x} -> PesterRoot._dating.{h1:#010x}"
        );
    }
    true
}

fn load_profile_into_card(idx: usize) {
    let list = active_profiles();
    let idx = idx % list.len();
    let p = &list[idx];
    let rear_tex = if is_lucia_mode() {
        TEX_CONTACT_LUCIA
    } else {
        TEX_CONTACT_JASON
    };
    if let Some(slot) = crate::people::strangers::slot_of_tex(p.portrait_tex_id) {
        if let Some(detail) = crate::people::strangers::details(slot) {
            crate::vise::pause_entries::set_dynamic_label(
                TXT_PESTER_BIO_BASE + p.label_row(idx),
                Some(&detail),
            );
        }
    }
    ACTIVE_PROFILE_IDX.store(idx as i32, Ordering::Release);
    let source = if is_lucia_mode() {
        ProfilePictureSource::Stock
    } else if STRANGERS_MODE.load(Ordering::Acquire) {
        let Some(slot) = crate::people::strangers::slot_of_tex(p.portrait_tex_id) else {
            tracing::error!("intimacy/pester: stranger profile has no picture slot");
            return;
        };
        ProfilePictureSource::Stranger(slot)
    } else {
        ProfilePictureSource::Pester(idx)
    };
    let request = ProfilePictureRequest {
        identity: p.portrait_tex_id,
        source,
    };
    let picture_key = match PROFILE_PICTURE.lock() {
        Ok(mut state) => state.request(request),
        Err(_) => {
            tracing::error!("intimacy/pester: profile picture state mutex poisoned");
            0
        }
    };
    unsafe {
        let root = &mut *ROOT_DATA.get();
        root.dating.back_prompt_text_label = TXT_PESTER_BACK;
        let row = p.label_row(idx);
        root.dating.profile_name_text = TXT_PESTER_CARD_NAME_BASE + row;
        root.dating.occupation_text = TXT_PESTER_OCC_BASE + row;
        root.dating.bio_text = TXT_PESTER_BIO_BASE + row;
        root.dating.matched_text = TXT_PESTER_MATCHED_BASE + row;
        root.dating.profile_tiled_tex_id = picture_key;
        root.dating.front_profile_tiled_tex_id = picture_key;
        root.dating.rear_profile_tiled_tex_id = rear_tex;
    }
    REMOVE_ARMED_MS.store(0, Ordering::Release);
    CARD_NOTIFY_FRAMES.store(3, Ordering::Release);
}

fn pump_pending_profile_picture() -> bool {
    if VIEW_STATE.load(Ordering::Acquire) == PesterView::Rates as u8 {
        return false;
    }
    let Ok(mut state) = PROFILE_PICTURE.lock() else {
        tracing::error!("intimacy/pester: profile picture state mutex poisoned");
        return false;
    };
    if state.pending.is_none() {
        return true;
    }
    let now = crate::now_ms();
    let result = state.attempt(now, |request, slot| {
        let name = ["visf.phone.profile.0", "visf.phone.profile.1"][slot];
        match request.source {
            ProfilePictureSource::Stock => Some(request.identity),
            ProfilePictureSource::Stranger(slot) => crate::people::strangers::portraits::rgba(slot)
                .and_then(|rgba| {
                    crate::ui::vise_bridge::load_rgba_picture(
                        name,
                        crate::people::strangers::photo::W as u32,
                        crate::people::strangers::photo::H as u32,
                        &rgba,
                    )
                }),
            ProfilePictureSource::Pester(idx) => {
                crate::ui::phone::pester_assets::PESTER_PROFILE_PNGS
                    .get(idx)
                    .and_then(|png| crate::ui::vise_bridge::load_png_picture(name, png))
            }
        }
    });
    let picture_key = match result {
        Ok(Some(key)) => key,
        Ok(None) => return false,
        Err(request) => {
            tracing::warn!(
                "intimacy/pester: profile picture {request:?} unavailable; retrying in {PROFILE_PICTURE_RETRY_MS}ms"
            );
            return false;
        }
    };
    unsafe {
        let root = &mut *ROOT_DATA.get();
        root.dating.profile_tiled_tex_id = picture_key;
        root.dating.front_profile_tiled_tex_id = picture_key;
    }
    CARD_NOTIFY_FRAMES.store(3, Ordering::Release);
    true
}

pub(crate) fn active_picture_key() -> u64 {
    match PROFILE_PICTURE.lock() {
        Ok(state) => state.loaded.map_or(0, |(_, key)| key),
        Err(_) => {
            tracing::error!("intimacy/pester: profile picture state mutex poisoned");
            0
        }
    }
}

pub(crate) fn picture_key_for(identity: u64) -> Option<u64> {
    match PROFILE_PICTURE.lock() {
        Ok(state) => state.key_for(identity),
        Err(_) => {
            tracing::error!("intimacy/pester: profile picture state mutex poisoned");
            None
        }
    }
}

pub(crate) fn release_chat_picture() {
    match PROFILE_PICTURE.lock() {
        Ok(mut state) => state.pinned = false,
        Err(_) => tracing::error!("intimacy/pester: profile picture state mutex poisoned"),
    }
}

#[inline]
fn is_exit_event_hash(h: u32) -> bool {
    matches!(
        h,
        EV_EXIT_CI | EV_EXIT_CS | EV_TEMP_EXIT_CI | EV_TEMP_EXIT_CS
    )
}

#[inline]
fn is_like_event_hash(h: u32) -> bool {
    matches!(h, EV_LIKE_CI | EV_LIKE_CS)
}

#[inline]
fn is_dislike_event_hash(h: u32) -> bool {
    matches!(h, EV_DISLIKE_CI | EV_DISLIKE_CS)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SwipeAction {
    Ignore,
    Like,
    Dislike,
    Exit,
}

fn launch_from_home(strangers: bool) -> bool {
    let switched = STRANGERS_MODE.swap(strangers, Ordering::AcqRel) != strangers;
    let list = active_profiles();
    let cur = if strangers {
        list.len() - 1
    } else if switched {
        0
    } else {
        ACTIVE_PROFILE_IDX
            .load(Ordering::Acquire)
            .clamp(0, (list.len() - 1) as i32) as usize
    };
    load_profile_into_card(cur);
    if !pump_pending_profile_picture() {
        return false;
    }
    VIEW_STATE.store(PesterView::Swiping as u8, Ordering::Release);
    let ok = request_cellphone_transition(TRANS_TO_APP_DATING);
    if !ok {
        VIEW_STATE.store(PesterView::Closed as u8, Ordering::Release);
    }
    tracing::info!(
        "intimacy/pester: launched VISE {} tile on profile #{cur} '{}' (ok={ok})",
        if strangers { "Strangers" } else { "Pester" },
        list[cur].display_name
    );
    ok
}

pub(crate) fn try_return_from_chat() -> bool {
    registered()
        && should_expose_pester()
        && is_cellphone_active()
        && VIEW_STATE.load(Ordering::Acquire) == PesterView::Closed as u8
        && launch_from_home(false)
}

pub(crate) fn try_open_rates() -> bool {
    if !registered()
        || !should_expose_pester()
        || !is_cellphone_active()
        || !crate::ui::phone::fappages::is_lucia_client_mode_active()
        || VIEW_STATE.load(Ordering::Acquire) != PesterView::Closed as u8
    {
        return false;
    }
    let tier = crate::ui::phone::fappages::lucia_listing_tier();
    crate::vise::pause_entries::set_dynamic_label(
        TXT_RATES_STATUS,
        Some(&crate::vise::i18n::translate_owned(tier.status_label())),
    );
    unsafe {
        let root = &mut *ROOT_DATA.get();
        root.dating.back_prompt_text_label = TXT_RATES_BACK;
        root.dating.profile_name_text = TXT_RATES_TITLE;
        root.dating.occupation_text = TXT_RATES_STATUS;
        root.dating.bio_text = TXT_RATES_INSTRUCTIONS;
        root.dating.profile_tiled_tex_id = TEX_CONTACT_LUCIA;
        root.dating.front_profile_tiled_tex_id = TEX_CONTACT_LUCIA;
        root.dating.rear_profile_tiled_tex_id = TEX_CONTACT_LUCIA;
    }
    CARD_NOTIFY_FRAMES.store(3, Ordering::Release);
    VIEW_STATE.store(PesterView::Rates as u8, Ordering::Release);
    let ok = request_cellphone_transition(TRANS_TO_APP_DATING);
    if !ok {
        close_pester_state();
    }
    tracing::info!("intimacy[listing-rates]: launch tier={tier:?} ok={ok}");
    ok
}

pub(crate) fn pump_vise_home_apps() {
    let _ = pump_pending_profile_picture();
    let desired = should_expose_pester();
    let pester_launch = crate::ui::vise_bridge::pump_phone_app(
        crate::ui::vise_bridge::PhoneApp::Pester,
        desired,
        "visf.pester",
        "Pester",
        "visf.phone.pester",
        HOME_APP_ICON_PESTER,
    );
    let strangers_launch = crate::ui::vise_bridge::pump_phone_app(
        crate::ui::vise_bridge::PhoneApp::Strangers,
        desired && !is_lucia_mode() && crate::people::strangers::enabled(),
        "visf.strangers",
        "Strangers",
        "visf.phone.strangers",
        HOME_APP_ICON_STRANGERS,
    );
    if pester_launch {
        PENDING_VISE_LAUNCH.store(1, Ordering::Release);
    } else if strangers_launch {
        PENDING_VISE_LAUNCH.store(2, Ordering::Release);
    }
    if !desired || !is_cellphone_active() {
        PENDING_VISE_LAUNCH.store(0, Ordering::Release);
    }
    let pending = PENDING_VISE_LAUNCH.load(Ordering::Acquire);
    if pending != 0
        && registered()
        && desired
        && VIEW_STATE.load(Ordering::Acquire) == PesterView::Closed as u8
    {
        if launch_from_home(pending == 2) {
            PENDING_VISE_LAUNCH.store(0, Ordering::Release);
        }
    }
}

/// Pester goes down its list; Strangers goes from the newest person back to the oldest.
fn next_card(cur: usize, len: usize) -> usize {
    let step = if STRANGERS_MODE.load(Ordering::Acquire) {
        len - 1
    } else {
        1
    };
    (cur + step) % len
}

/// Pure classifier for `app_dating_main` (`PesterView::Swiping`) events (unit-tested offline).
fn classify_swipe_event(event_hash: u32, hash_param: u32) -> SwipeAction {
    if is_exit_event_hash(hash_param) || is_exit_event_hash(event_hash) {
        return SwipeAction::Exit;
    }
    if is_like_event_hash(hash_param) || is_like_event_hash(event_hash) {
        return SwipeAction::Like;
    }
    if is_dislike_event_hash(hash_param) || is_dislike_event_hash(event_hash) {
        return SwipeAction::Dislike;
    }
    SwipeAction::Ignore
}

fn rate_for_swipe(action: SwipeAction) -> Option<crate::ui::phone::fappages::LuciaListingTier> {
    use crate::ui::phone::fappages::LuciaListingTier;
    match action {
        SwipeAction::Dislike => Some(LuciaListingTier::Standard),
        SwipeAction::Like => Some(LuciaListingTier::VipHighRoller),
        SwipeAction::Exit => Some(LuciaListingTier::Paused),
        SwipeAction::Ignore => None,
    }
}

/// Handles `CELLPHONE` channel `UIScriptEvent`s for Pester home tile, swipe deck, and match screen.
/// Returns `true` if the event was consumed by Pester (caller should NOT pass it to vanilla).
pub fn handle_cellphone_event(event_hash: u32, hash_param: u32) -> bool {
    if !should_expose_pester() {
        return false;
    }

    let view = VIEW_STATE.load(Ordering::Acquire);

    // Home tile focus and launch are owned by VISE.
    if view == PesterView::Closed as u8 {
        return false;
    }

    if view == PesterView::Rates as u8 {
        let action = classify_swipe_event(event_hash, hash_param);
        let Some(tier) = rate_for_swipe(action) else {
            return false;
        };
        let ok = request_cellphone_transition(TRANS_EXIT_APP);
        if ok {
            crate::ui::phone::fappages::queue_lucia_listing_tier(tier);
            close_pester_state();
            crate::ui::phone::return_to_app_after_exit(crate::ui::vise_bridge::PhoneApp::Fappages);
        } else {
            tracing::error!("intimacy[listing-rates]: failed to exit after {action:?}");
            crate::people::undress::request_toast(
                "FAPPAGES",
                "Unable to apply rate. Please try again.",
                4.0,
            );
        }
        tracing::info!("intimacy[listing-rates]: action={action:?} tier={tier:?} exit_ok={ok}");
        return true;
    }

    // 2. Inside Pester Swipe Deck (`app_dating_main`)
    if view == PesterView::Swiping as u8 {
        let list = active_profiles();
        let cur = ACTIVE_PROFILE_IDX
            .load(Ordering::Acquire)
            .clamp(0, (list.len() - 1) as i32) as usize;
        match classify_swipe_event(event_hash, hash_param) {
            SwipeAction::Dislike => {
                let next = next_card(cur, list.len());
                load_profile_into_card(next);
                tracing::info!(
                    "intimacy/pester: DISLIKE '{}' -> showing profile #{next} '{}'",
                    list[cur].display_name,
                    list[next].display_name
                );
                return true;
            }
            SwipeAction::Like => {
                let now = crate::now_ms();
                if now.saturating_sub(SWIPE_RETURNED_AT_MS.load(Ordering::Acquire)) < 250 {
                    return true;
                }
                if list[cur].model_key == 0 {
                    return true; // "nobody yet" card
                }
                if STRANGERS_MODE.load(Ordering::Acquire) {
                    on_remove_pressed(now);
                    return true;
                }
                load_profile_into_card(cur);
                MATCH_NOTIFY_FRAMES.store(3, Ordering::Release);
                MATCH_OPENED_AT_MS.store(now, Ordering::Release);
                VIEW_STATE.store(PesterView::Matched as u8, Ordering::Release);
                PENDING_MATCH_CHAT.store(true, Ordering::Release);
                return true;
            }
            SwipeAction::Exit => {
                close_pester_state();
                let ok = request_cellphone_transition(TRANS_EXIT_APP);
                tracing::info!("intimacy/pester: exited Pester swipe deck -> exit_app (ok={ok})");
                return true;
            }
            SwipeAction::Ignore => {
                if LOGGED_UNHANDLED.fetch_add(1, Ordering::Relaxed) < 24 {
                    tracing::info!(
                        "intimacy/pester: swiping unhandled event ev={event_hash:#010x} param={hash_param:#010x}"
                    );
                }
                return false;
            }
        }
    }

    // 3. Inside Pester Match Screen (`app_dating_match`)
    if view == PesterView::Matched as u8 {
        if is_exit_event_hash(hash_param) || is_exit_event_hash(event_hash) {
            if PESTER_PROMPT_SHOWN.swap(false, Ordering::AcqRel) {
                crate::ui::native_ui::cancel_phone_action(
                    crate::ui::native_ui::PhoneAction::Pester,
                );
            }
            return_from_match();
            return true;
        }
        return false;
    }

    false
}

/// Called from `lib.rs::tick_frame` when the player activates `"Message <Name> on WhatUp!"`
/// on `SCRN_App_Dating_Match`. Closes Pester cleanly and opens their free WhatUp! chatroom!
pub fn on_match_message_triggered() {
    if VIEW_STATE.load(Ordering::Acquire) != PesterView::Matched as u8 {
        return;
    }
    let list = active_profiles();
    let idx = ACTIVE_PROFILE_IDX
        .load(Ordering::Acquire)
        .clamp(0, (list.len() - 1) as i32) as usize;
    let picture_key = match PROFILE_PICTURE.lock() {
        Ok(mut state) => state.reserve(list[idx].portrait_tex_id),
        Err(_) => {
            tracing::error!("intimacy/pester: profile picture state mutex poisoned");
            None
        }
    };
    let Some(picture_key) = picture_key else {
        tracing::warn!("intimacy/pester: selected profile picture is not ready");
        crate::people::undress::request_toast(
            "Pester",
            "Profile picture is not ready. Please try again.",
            3.0,
        );
        return;
    };
    close_pester_state();
    crate::ui::phone::open_pester_match_chat(idx, list[idx], picture_key);
    tracing::info!(
        "intimacy/pester: 'Message on WhatUp!' triggered for match #{idx} '{}' -> opening native WhatUp! chat",
        list[idx].display_name
    );
}

/// Per-frame main-thread tick (called right after `fappages::tick()`).
pub fn tick() {
    if !is_enabled() {
        UNLOCKED_CACHED.store(false, Ordering::Release);
        close_pester_state();
        return;
    }

    let player_ped = local_player_ped().filter(|&p| is_ped_live(p));
    let protag = player_ped.and_then(|_| active_protagonist());
    let unlocked = protag.is_some() && !is_on_mission();
    if let Some(p) = protag {
        let want_lucia = p == ActiveProtagonist::Lucia;
        if want_lucia != LUCIA_MODE.load(Ordering::Acquire) {
            close_pester_state();
            sync_roster_for_protagonist(want_lucia);
            tracing::info!(
                "intimacy/pester: switched active roster -> {} ({} profiles)",
                if want_lucia {
                    "Lucia (Men and Women)"
                } else {
                    "Jason (Women)"
                },
                active_profiles().len(),
            );
        }
    }
    let prev = UNLOCKED_CACHED.swap(unlocked, Ordering::AcqRel);
    if unlocked != prev {
        tracing::info!("intimacy/pester: gate state -> unlocked={unlocked}");
    }
    if !unlocked {
        close_pester_state();
        return;
    }

    if PESTER_PROMPT_SHOWN.load(Ordering::Acquire) {
        let action = crate::ui::native_ui::PhoneAction::Pester;
        if let Some(choice) = crate::ui::native_ui::take_phone_action(action) {
            PESTER_PROMPT_SHOWN.store(false, Ordering::Release);
            tracing::info!("intimacy/pester: VISE match action selected {choice:?}");
            match choice {
                crate::ui::native_ui::KitchenChoice::Bikini => on_match_message_triggered(),
                _ => return_from_match(),
            }
        } else if !crate::ui::native_ui::phone_action_active(action) {
            PESTER_PROMPT_SHOWN.store(false, Ordering::Release);
            tracing::error!("intimacy/pester: VISE match action page failed to open");
            crate::people::undress::request_toast(
                "Pester",
                "Unable to open the selection. Please try again.",
                4.0,
            );
            if VIEW_STATE.load(Ordering::Acquire) == PesterView::Matched as u8 {
                return_from_match();
            }
        }
    }

    if !is_cellphone_active() {
        if is_open() {
            close_pester_state();
        }
    }
    if PENDING_MATCH_CHAT.load(Ordering::Acquire) {
        on_match_message_triggered();
        if VIEW_STATE
            .compare_exchange(
                PesterView::Matched as u8,
                PesterView::Swiping as u8,
                Ordering::AcqRel,
                Ordering::Acquire,
            )
            .is_ok()
        {
            MATCH_NOTIFY_FRAMES.store(0, Ordering::Release);
        }
        PENDING_MATCH_CHAT.store(false, Ordering::Release);
    }

    if is_open()
        && CARD_NOTIFY_FRAMES
            .try_update(Ordering::AcqRel, Ordering::Acquire, |frames| {
                (frames != 0).then_some(frames - 1)
            })
            .is_ok()
    {
        notify_datamodel_property(&[
            HASH_ROOT_PESTER,
            HASH_FIELD_DATING,
            HASH_PROFILE_TILED_TEX_ID,
        ]);
        notify_datamodel_property(&[
            HASH_ROOT_PESTER,
            HASH_FIELD_DATING,
            HASH_FRONT_PROFILE_TILED_TEX_ID,
        ]);
        notify_datamodel_property(&[
            HASH_ROOT_PESTER,
            HASH_FIELD_DATING,
            HASH_REAR_PROFILE_TILED_TEX_ID,
        ]);
        notify_datamodel_property(&[HASH_ROOT_PESTER, HASH_FIELD_DATING, HASH_PROFILE_NAME_TEXT]);
        notify_datamodel_property(&[HASH_ROOT_PESTER, HASH_FIELD_DATING, HASH_OCCUPATION_TEXT]);
        notify_datamodel_property(&[HASH_ROOT_PESTER, HASH_FIELD_DATING, HASH_BIO_TEXT]);
    }
    if is_open()
        && MATCH_NOTIFY_FRAMES
            .try_update(Ordering::AcqRel, Ordering::Acquire, |frames| {
                (frames != 0).then_some(frames - 1)
            })
            .is_ok()
    {
        notify_datamodel_property(&[
            HASH_ROOT_PESTER,
            HASH_FIELD_DATING,
            HASH_PROFILE_TILED_TEX_ID,
        ]);
        notify_datamodel_property(&[
            HASH_ROOT_PESTER,
            HASH_FIELD_DATING,
            HASH_FRONT_PROFILE_TILED_TEX_ID,
        ]);
        notify_datamodel_property(&[
            HASH_ROOT_PESTER,
            HASH_FIELD_DATING,
            HASH_REAR_PROFILE_TILED_TEX_ID,
        ]);
        notify_datamodel_property(&[HASH_ROOT_PESTER, HASH_FIELD_DATING, HASH_MATCHED_TEXT]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_models_keep_their_profile_and_localized_names() {
        for (model, name, card, response, chinese) in [
            (
                0x2D01_873C_887F_0976,
                "Nicole Park",
                "妮可·帕克, 25",
                "与妮可·帕克见面！",
                "妮可·帕克",
            ),
            (
                0xEBC2_6226_A6AC_6C9E,
                "Camila Fuentes",
                "卡米拉·富恩特斯, 25",
                "与卡米拉·富恩特斯见面！",
                "卡米拉·富恩特斯",
            ),
        ] {
            let profile = PESTER_PROFILES
                .iter()
                .find(|p| p.model_key == model)
                .unwrap();
            assert_eq!(profile.display_name, name);
            assert_eq!(profile.display_name_cstr.to_str().unwrap(), name);
            assert_eq!(localized_card_name(profile).to_str().unwrap(), card);
            assert_eq!(
                crate::vise::i18n::translate_for("zh-CN", profile.chat_resp_cstr.to_str().unwrap()),
                response
            );
            let matched = format!(
                "You and {name} matched on Pester! Use the message prompt to contact them on WhatUp!"
            );
            assert!(crate::vise::i18n::translate_owned_for("zh-CN", &matched).contains(chinese));
        }
    }

    #[test]
    fn profile_pictures_stay_bound_to_the_reserved_chat() {
        let a = ProfilePictureRequest {
            identity: 11,
            source: ProfilePictureSource::Pester(0),
        };
        let b = ProfilePictureRequest {
            identity: 22,
            source: ProfilePictureSource::Stranger(0),
        };
        let mut state = ProfilePictureState::default();
        assert_eq!(state.request(a), 0);
        assert_eq!(state.attempt(0, |_, _| Some(99)), Ok(Some(99)));
        assert_eq!(state.key_for(22), None);
        assert_eq!(state.reserve(11), Some(99));
        assert_eq!(state.request(b), 0);
        assert_eq!(
            state.attempt(1, |_, _| panic!("chat picture must remain pinned")),
            Ok(None)
        );
        assert_eq!(state.key_for(11), Some(99));
        state.pinned = false;
        assert_eq!(state.attempt(2, |_, _| Some(99)), Ok(Some(99)));
        assert_eq!(state.key_for(11), None);
        assert_eq!(state.key_for(22), Some(99));
    }

    #[test]
    fn profile_picture_failure_retries_only_after_backoff() {
        let request = ProfilePictureRequest {
            identity: 11,
            source: ProfilePictureSource::Pester(0),
        };
        let mut state = ProfilePictureState::default();
        state.request(request);
        assert_eq!(state.attempt(100, |_, _| None), Err(request));
        assert_eq!(state.request(request), 0);
        assert_eq!(
            state.attempt(2_099, |_, _| panic!("retried too early")),
            Ok(None)
        );
        assert_eq!(state.attempt(2_100, |_, _| Some(99)), Ok(Some(99)));
        assert_eq!(state.key_for(11), Some(99));
    }

    #[test]
    fn profile_picture_slots_alternate_only_after_success() {
        let mut state = ProfilePictureState::default();
        for (index, expected_slot) in [0, 1, 0, 1].into_iter().enumerate() {
            let request = ProfilePictureRequest {
                identity: index as u64 + 1,
                source: ProfilePictureSource::Pester(index),
            };
            state.request(request);
            assert_eq!(
                state.attempt(0, |_, slot| {
                    assert_eq!(slot, expected_slot);
                    Some(slot as u64 + 1)
                }),
                Ok(Some(expected_slot as u64 + 1))
            );
        }
    }

    #[test]
    fn chinese_profiles_and_messages_are_translated() {
        assert_eq!(crate::vise::i18n::translate_for("zh-CN", "Pester"), "撩我");
        assert_eq!(
            crate::vise::i18n::translate_for(
                "zh-CN",
                "Profile picture is not ready. Please try again."
            ),
            "个人照片尚未加载，请稍后重试。"
        );
        for profile in PESTER_PROFILES.iter().chain(PESTER_MALE_PROFILES.iter()) {
            let english_match = profile.matched_cstr.to_str().unwrap();
            assert!(
                english_match.contains("Use the message prompt"),
                "{}",
                profile.display_name
            );
            assert!(
                !english_match.contains(" / Enter"),
                "{}",
                profile.display_name
            );
            assert_ne!(
                crate::vise::i18n::translate_for("zh-CN", profile.display_name),
                profile.display_name,
                "untranslated profile name {}",
                profile.display_name
            );
            let card_name = localized_card_name(profile);
            assert!(
                !card_name
                    .to_string_lossy()
                    .starts_with(profile.display_name),
                "untranslated card name {}",
                profile.display_name
            );
            let matched = format!(
                "You and {} matched on Pester! Use the message prompt to contact them on WhatUp!",
                profile.display_name
            );
            let matched = crate::vise::i18n::translate_owned_for("zh-CN", &matched);
            assert!(matched.contains("使用消息提示"), "{}", profile.display_name);
            assert!(
                !matched.contains(profile.display_name),
                "untranslated match message {}",
                profile.display_name
            );
            for text in [
                profile.occupation_cstr,
                profile.bio_cstr,
                profile.chat_opening_cstr,
                profile.chat_resp_cstr,
                profile.chat_reply_crib_cstr,
                profile.chat_reply_spot_cstr,
            ] {
                let english = text.to_str().unwrap();
                assert_ne!(
                    crate::vise::i18n::translate_for("zh-CN", english),
                    english,
                    "{}",
                    profile.display_name
                );
                assert_eq!(crate::vise::i18n::translate_for("en", english), english);
            }
        }
    }

    fn joaat_cs(s: &str) -> u32 {
        let mut h = 0u32;
        for &b in s.as_bytes() {
            h = h.wrapping_add(b as u32);
            h = h.wrapping_add(h << 10);
            h ^= h >> 6;
        }
        h = h.wrapping_add(h << 3);
        h ^= h >> 11;
        h = h.wrapping_add(h << 15);
        h
    }

    fn joaat_ci(s: &str) -> u32 {
        joaat_cs(&s.to_ascii_lowercase())
    }

    #[test]
    fn pester_datamodel_and_transition_hashes_match_verified_game_strings() {
        assert_eq!(HASH_UI_DATING_APP, joaat_cs("UiDatingApp"));
        assert_eq!(
            HASH_BACK_PROMPT_TEXT_LABEL,
            joaat_cs("_backPromptTextLabel")
        );
        assert_eq!(HASH_PROFILE_NAME_TEXT, joaat_cs("_profileNameText"));
        assert_eq!(HASH_OCCUPATION_TEXT, joaat_cs("_occupationText"));
        assert_eq!(HASH_BIO_TEXT, joaat_cs("_bioText"));
        assert_eq!(HASH_MATCHED_TEXT, joaat_cs("_matchedText"));
        assert_eq!(
            HASH_PROFILE_TILED_TEX_ID,
            joaat_cs("_profileTiledTextureId")
        );
        assert_eq!(
            HASH_FRONT_PROFILE_TILED_TEX_ID,
            joaat_cs("_frontProfileTiledTextureId")
        );
        assert_eq!(
            HASH_REAR_PROFILE_TILED_TEX_ID,
            joaat_cs("_rearProfileTiledTextureId")
        );
        assert_eq!(HASH_ROOT_PESTER, joaat_cs("PesterRoot"));
        assert_eq!(HASH_STRUCT_PESTER_DATING, joaat_cs("PesterDatingApp"));
        assert_eq!(HASH_FIELD_DATING, joaat_cs("_dating"));
        assert_eq!(TRANS_TO_APP_DATING, joaat_ci("to_app_dating"));
        assert_eq!(TRANS_TO_DATING_APP_MATCH, joaat_ci("to_dating_app_match"));
        assert_eq!(TRANS_EXIT_APP, joaat_ci("exit_app"));
        assert_eq!(EV_LIKE_CI, joaat_ci("LIKE"));
        assert_eq!(EV_LIKE_CS, joaat_cs("LIKE"));
        assert_eq!(EV_DISLIKE_CI, joaat_ci("DISLIKE"));
        assert_eq!(EV_DISLIKE_CS, joaat_cs("DISLIKE"));
    }

    #[test]
    fn swipe_classifier_handles_like_dislike_and_exit_cleanly() {
        assert_eq!(
            classify_swipe_event(0xB841_988C, EV_LIKE_CI),
            SwipeAction::Like
        );
        assert_eq!(classify_swipe_event(EV_LIKE_CS, 0), SwipeAction::Like);
        assert_eq!(
            classify_swipe_event(0xB841_988C, EV_DISLIKE_CI),
            SwipeAction::Dislike
        );
        assert_eq!(classify_swipe_event(EV_DISLIKE_CS, 0), SwipeAction::Dislike);
        assert_eq!(
            classify_swipe_event(0xB841_988C, EV_EXIT_CI),
            SwipeAction::Exit
        );
        assert_eq!(
            classify_swipe_event(0xB841_988C, 0x1234_5678),
            SwipeAction::Ignore
        );
    }

    #[test]
    fn rates_card_maps_native_actions_to_the_three_tiers() {
        use crate::ui::phone::fappages::LuciaListingTier;
        for (hash, tier) in [
            (EV_DISLIKE_CI, LuciaListingTier::Standard),
            (EV_DISLIKE_CS, LuciaListingTier::Standard),
            (EV_LIKE_CI, LuciaListingTier::VipHighRoller),
            (EV_LIKE_CS, LuciaListingTier::VipHighRoller),
            (EV_EXIT_CI, LuciaListingTier::Paused),
            (EV_EXIT_CS, LuciaListingTier::Paused),
            (EV_TEMP_EXIT_CI, LuciaListingTier::Paused),
            (EV_TEMP_EXIT_CS, LuciaListingTier::Paused),
        ] {
            assert_eq!(rate_for_swipe(classify_swipe_event(0, hash)), Some(tier));
        }
        assert_eq!(rate_for_swipe(classify_swipe_event(0, 0)), None);
        assert_eq!(
            crate::vise::i18n::translate_for(
                "zh-CN",
                "Dislike: Standard ($250-$450)\nLike: VIP ($400-$750)\nBack: Pause listing",
            ),
            "左侧不喜欢：标准费率（$250-$450）\n右侧喜欢：VIP 费率（$400-$750）\n返回：暂停广告"
        );
    }

    #[test]
    fn all_50_pester_profiles_are_free_and_unique() {
        assert_eq!(PESTER_PROFILES.len(), PROFILE_COUNT);
        assert_eq!(PROFILE_COUNT, 50);
        let mut seen_photos = std::collections::HashSet::new();
        let mut seen_outfits = std::collections::HashSet::new();
        let mut seen_names = std::collections::HashSet::new();
        let mut seen_labels = std::collections::HashSet::new();
        // Ensure zero overlap with Fappages' 10 dancers
        for esc in &crate::ui::phone::fappages::FAPPAGES_ADS {
            if let Some(oid) = esc.outfit_id {
                seen_outfits.insert((esc.model_key, oid));
            }
            seen_names.insert(esc.display_name);
        }
        for (i, p) in PESTER_PROFILES.iter().enumerate() {
            assert_ne!(p.model_key, 0, "profile {i} missing model_key");
            assert!(p.outfit_id.is_some(), "profile {i} missing outfit_id");
            assert!(
                seen_photos.insert(p.portrait_tex_id),
                "duplicate portrait tex on profile {i}"
            );
            assert!(
                seen_outfits.insert((p.model_key, p.outfit_id.unwrap())),
                "duplicate ped/outfit on profile {i} '{}'",
                p.display_name
            );
            assert!(
                seen_names.insert(p.display_name),
                "duplicate name on profile {i} '{}'",
                p.display_name
            );
            let idx = i as u32;
            for lbl in [
                TXT_PESTER_NAME_BASE + idx,
                TXT_PESTER_CARD_NAME_BASE + idx,
                TXT_PESTER_OCC_BASE + idx,
                TXT_PESTER_BIO_BASE + idx,
                TXT_PESTER_MATCHED_BASE + idx,
            ] {
                assert!(
                    seen_labels.insert(lbl),
                    "duplicate label hash {lbl:#x} on profile {i}"
                );
            }
            let spec = p.to_companion_spec(i);
            assert_eq!(
                spec.rate_usd, 0,
                "Pester date {} must be free ($0)",
                p.display_name
            );
            assert!(!spec.is_mandy_bootycall);
            assert!(!spec.requires_pipework);
        }
        assert_eq!(PESTER_MALE_PROFILES.len(), MALE_PROFILE_COUNT);
        let mut seen_male_outfits = std::collections::HashSet::new();
        for (i, p) in PESTER_MALE_PROFILES.iter().enumerate() {
            assert_ne!(p.model_key, 0, "male profile {i} missing model_key");
            assert_ne!(p.portrait_tex_id, 0, "male profile {i} missing portrait");
            assert!(p.outfit_id.is_some(), "male profile {i} missing outfit_id");
            assert!(
                seen_male_outfits.insert((p.model_key, p.outfit_id.unwrap())),
                "duplicate male ped/outfit on profile {i}"
            );
            let prof = PESTER_MALE_NUDE_PROFILES[i];
            assert!(
                !prof.is_jason && prof.genitals != 0,
                "male profile {i} missing male genital profile"
            );
        }
    }
}
