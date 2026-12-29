//! **Fappages** — 100% native in-game Backpages Parody Smartphone App for VISF.
//!
//! Zero savegame mutation, zero external textures, zero fake UI overlays:
//! - Registers the native `"Fappages"` phone tile through VISE Game UI with an embedded `"FP"`
//!   RGBA icon; VISE owns picture insertion, Home Grid insertion, focus, and launch events.
//! - Uses the game's native `app_news` (`to_app_news = 0xC2B1_577A`) — zero splash screen and zero hardcoded
//!   news logos — as an authentic classic mobile Backpage (`m.backpage.com`) classifieds feed:
//!   - Row 0 (`BreakingNews` -> `hero_article_card_list_item`): `"SPONSORED • TOP AD • FAPPAGES VICE CITY"`
//!     hero listing with full portrait, headline, club/rate subtitle.
//!   - Rows 1..9 (`Standard` -> `article_card_list_item`): compact mobile Backpage classifieds rows
//!     with bold headline, neighborhood/rate/availability, and native `200×200` stripper portrait thumbnail.
//!   - Ad Detail (`app_news_article`, `to_news_article_screen = 0xA7AF_70D9`): clean breadcrumb bar
//!     (`"Fappages > Vice City > Escorts"`), large `768×768` native portrait (`GRID_SML_P_CARD_DANCE_*`
//!     already shipping in `ttdb_ui.ttpf`), and full multi-paragraph rich-text Backpage ad copy.
//! - Native `"Text <Name> to Book ($...)"` `CUiPrompt` on the ad detail page hands straight into VISF's
//!   live-verified native **WhatUp!** chatroom (`phone/mod.rs`) for authentic Backpage `"TEXT ONLY"` booking,
//!   dispatching the real in-game `fr1` stripper ped via `bootycall::request_start_companion` with her
//!   exact skin-tone-matched nipples, areolas, and whitelisted `FEM_GENITALS`!

use std::cell::UnsafeCell;
use std::ffi::CStr;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU32, AtomicU64, Ordering};

use crate::interaction::companion::CompanionSpec;
use crate::people::undress::{
    FemaleNudeProfile, ITEM_GENITALS_DEEP_BROWN, ITEM_GENITALS_FAIR_ASIAN, ITEM_GENITALS_LIGHT_CAU,
    ITEM_GENITALS_OLIVE_LATINA, ITEM_GENITALS_VICKI_TAN, MaleNudeProfile,
};
use crate::runtime::rva::{
    ActiveProtagonist, RVA_CREATE_PAR_DATAMODEL_NODE, RVA_DYNAMIC_LIST_CTOR,
    RVA_DYNAMIC_LIST_GET_PAR_STRUCT, RVA_DYNAMIC_LIST_GET_SLOT, RVA_DYNAMIC_LIST_RESIZE,
    RVA_DYNAMIC_LIST_SET_ELEMENT, RVA_DYNAMIC_LIST_VTABLE, RVA_PAR_ATTR_BINDING_RW,
    RVA_PAR_ATTR_BINDING_RW_VTABLE, RVA_PAR_DATAMODEL_BIND, RVA_PAR_MANAGER_PTR,
    RVA_PAR_REGISTER_STATIC, RVA_PURECALL_STUB, RVA_UI_DATAMODEL_BUILD_PATH,
    RVA_UI_DATAMODEL_MGR_PTR, RVA_UI_DATAMODEL_NOTIFY_PROP, RVA_UI_DATAMODEL_REGISTER_ROOT,
    active_protagonist, base, is_cellphone_active, is_on_mission, is_ped_live, is_valid_ptr,
    local_player_ped, rd, request_cellphone_transition,
};
use crate::util::math::Vec3;

// =================================================================================================
// Verified the Xbox title Club Exterior Pickup Coordinates (`common.rpf/7a4b597030b89851`)
// =================================================================================================

/// The Jack of Hearts (Crosstown, Vice City) — `LOCATION_JACKOFHEARTS_NAME`.
pub const CLUB_JACK_OF_HEARTS_POS: Vec3 = Vec3::new(-676.60, 1231.90, 2.80);
/// Delights Cabaret (Port Gellhorn) — `LOCATION_DELIGHTSCLUB_NAME`.
pub const CLUB_DELIGHTS_POS: Vec3 = Vec3::new(-6361.24, 3588.36, 7.80);
/// NINE1NINE (Downtown North, Vice City) — `LOCATION_NINE1NINE_NAME`.
pub const CLUB_NINE1NINE_POS: Vec3 = Vec3::new(-669.54, 472.70, 4.91);
/// Shore Club (Vice City) — `LOCATION_SHORE_CLUB_NAME` (`common.rpf@132000`).
pub const CLUB_SHORE_CLUB_POS: Vec3 = Vec3::new(-386.07, 1044.62, 3.30);

// =================================================================================================
/// The Crosstown Story Apartment (`nm16_apt_1_gfa_bespoke`, with Lucia's built-in stripper pole).
pub const LUCIA_APARTMENT_POS: Vec3 = Vec3::new(-475.00, 1232.06, 11.10);

/// What kind of paid incall session a Fappages client is requesting from Lucia.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClientRequestKind {
    PoleShow,
    LapDance,
    FullVip,
}

impl ClientRequestKind {
    pub const fn short_label(self) -> &'static str {
        match self {
            Self::PoleShow => "Private Pole Show",
            Self::LapDance => "Private Couch Lap Dance",
            Self::FullVip => "Full VIP Incall",
        }
    }
}

/// Lucia's active Fappages incall listing tier (Row 0 hero card).
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LuciaListingTier {
    Standard = 0,
    VipHighRoller = 1,
    Paused = 2,
}

impl LuciaListingTier {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Standard,
            1 => Self::VipHighRoller,
            _ => Self::Paused,
        }
    }

    pub const fn status_label(self) -> &'static str {
        match self {
            Self::Standard => "ONLINE — Standard Rates ($250-$450)",
            Self::VipHighRoller => "ONLINE — VIP High-Roller Rates ($400-$750)",
            Self::Paused => "PAUSED — Listing Offline",
        }
    }
}

/// Verified stock Lucia avatar in `ttdb_ui.ttpf`.
const TEX_CONTACT_LUCIA_AVATAR: u64 = 0x36EE_9397_EF89_C669;

// Verified Native TiledTextureId Hashes (`the Xbox title\data\ttdb\ui\ttdb_ui.ttpf`, MurmurHash3_x64 ns=2)
// =================================================================================================

const HOME_APP_ICON_RGBA: &[u8] = include_bytes!("../../../../../../assets/apps/fappages.rgba");
const HOME_APP_ICON_NAME: &str = "visf.phone.fappages";
// Replaced by the VISE picture key as soon as Game UI pumps; never resolve a stock TTPF slot.
const TEX_APP_ICON_DATING_SMALL: u64 = 0;
const TEX_CONTACT_VICKI: u64 = 0x9FA9_6A34_6534_3C0D; // 128x128 `CONTACT_VICKI`
const TEX_CONTACT_NICOLE: u64 = 0xB6F5_7F01_60FD_16FC; // 128x128 `CONTACT_NICOLE`

// Native 512x1024 collectible dancer portrait cards in `ttdb_ui.ttpf`:
const PORTRAIT_PRICILLA: u64 = 0xB709_8AE7_3F56_FB6C; // GRID_SML_P_CARD_DANCE_J_C11_V01
const PORTRAIT_MONALISA: u64 = 0x9CFF_D019_BA19_BEF0; // GRID_SML_P_CARD_DANCE_J_C08_V01
const PORTRAIT_VICKI: u64 = 0x4A07_524D_4663_AD30; // GRID_SML_P_CARD_DANCE_D_C01_V01
const PORTRAIT_LEXI: u64 = 0xC071_7576_C9A7_6A75; // GRID_SML_P_CARD_DANCE_J_C09_V01
const PORTRAIT_ZARIA: u64 = 0xE697_5375_22C8_CF9C; // GRID_SML_P_CARD_DANCE_J_C07_V01
const PORTRAIT_VANESSA: u64 = 0xF25D_F05B_BA81_00D7; // GRID_SML_P_CARD_DANCE_J_C10_V01
const PORTRAIT_JADA: u64 = 0x03C6_6C11_6EC7_8520; // GRID_SML_P_CARD_DANCE_J_C12_V01
const PORTRAIT_MALENA: u64 = 0x33D7_0497_4970_EB74; // GRID_SML_P_CARD_DANCE_J_C05_V01
const PORTRAIT_NICOLE: u64 = 0x4463_C1C0_394E_F267; // GRID_SML_P_CARD_DANCE_D_C02_V01
const PORTRAIT_SERENA: u64 = 0xFA7F_8EFC_38EA_66C0; // GRID_SML_P_CARD_DANCE_N_C10_V01

// Verified `BODYNIPPLES` / `AREOLAS` / `STAGE_SKIN` item hashes from `packs.rpf`:
const NIP_LIGHT_CAU: u32 = 0x768F_20FB;
const NIP_VICKI: u32 = 0xC4F3_ABEA;
const NIP_DEEP_BROWN: u32 = 0x42D6_759A;
const NIP_OLIVE_LATINA: u32 = 0xC132_81A0;
const NIP_FAIR_ASIAN: u32 = 0x1E03_60B1;

const AREO_PRICILLA: u32 = 0x5B0D_65BE;
const AREO_VICKI: u32 = 0xB6EB_5CA8;
const AREO_DEEP_A: u32 = 0xB3AC_D627;
const AREO_DEEP_B: u32 = 0xB333_9615;
const AREO_WARM: u32 = 0x7998_A2D4;
const STAGE_SKIN_VICKI: u32 = 0xCE4D_EE0E;

mod data;
pub(crate) use data::*;

static LUCIA_MODE: AtomicBool = AtomicBool::new(false);
/// `true` = Lucia takes paying incall clients on Fappages (earns real cash);
/// `false` = legacy "Hire Male Escorts" mode (Lucia pays cash).
static LUCIA_CLIENT_MODE: AtomicBool = AtomicBool::new(true);
static LUCIA_LISTING_TIER: AtomicU8 = AtomicU8::new(LuciaListingTier::Paused as u8);
static PENDING_LUCIA_LISTING_TIER: AtomicU8 = AtomicU8::new(u8::MAX);
static LAST_CLIENT_PING_MS: AtomicU64 = AtomicU64::new(0);
static NEXT_CLIENT_PING_IDX: AtomicU32 = AtomicU32::new(1);

#[inline]
pub fn is_lucia_mode() -> bool {
    LUCIA_MODE.load(Ordering::Acquire)
}

#[inline]
pub fn is_lucia_client_mode_enabled() -> bool {
    LUCIA_CLIENT_MODE.load(Ordering::Acquire)
}

#[inline]
pub fn is_lucia_client_mode_active() -> bool {
    is_lucia_mode() && is_lucia_client_mode_enabled()
}

pub fn lucia_fappages_mode_choice() -> usize {
    if is_lucia_client_mode_enabled() { 0 } else { 1 }
}

pub fn set_lucia_fappages_mode_choice(idx: usize) {
    let want_clients = idx == 0;
    let prev = LUCIA_CLIENT_MODE.swap(want_clients, Ordering::AcqRel);
    if prev != want_clients && is_lucia_mode() {
        close_fappages_state();
        sync_roster_for_protagonist(true);
        tracing::info!(
            "intimacy/fappages: Lucia Fappages Mode -> {}",
            if want_clients {
                "Take Paying Clients (Earn Cash)"
            } else {
                "Hire Male Escorts (Pay Cash)"
            }
        );
    }
}

pub fn lucia_listing_tier() -> LuciaListingTier {
    LuciaListingTier::from_u8(LUCIA_LISTING_TIER.load(Ordering::Acquire))
}

pub(crate) fn queue_lucia_listing_tier(tier: LuciaListingTier) {
    PENDING_LUCIA_LISTING_TIER.store(tier as u8, Ordering::Release);
}

pub fn effective_ad_rate(idx: usize) -> u32 {
    let i = idx.min(AD_COUNT - 1);
    if is_lucia_client_mode_active() {
        if lucia_listing_tier() == LuciaListingTier::VipHighRoller {
            FAPPAGES_LUCIA_CLIENT_VIP_RATES[i]
        } else {
            FAPPAGES_LUCIA_CLIENT_ADS[i].rate_usd
        }
    } else {
        active_ads()[i].rate_usd
    }
}

#[inline]
pub fn active_ads() -> &'static [FappagesAd; AD_COUNT] {
    if is_lucia_mode() {
        if is_lucia_client_mode_enabled() {
            &FAPPAGES_LUCIA_CLIENT_ADS
        } else {
            &FAPPAGES_MALE_ADS
        }
    } else {
        &FAPPAGES_ADS
    }
}

pub fn lucia_client_ad_to_companion_spec(idx: usize, vip: bool) -> CompanionSpec {
    let i = idx.min(AD_COUNT - 1);
    let ad = &FAPPAGES_LUCIA_CLIENT_ADS[i];
    let mut spec = ad.to_companion_spec(i);
    if i > 0 {
        spec.male_nude_profile = Some(FAPPAGES_LUCIA_CLIENT_PROFILES[i]);
        spec.is_paying_client = true;
        spec.client_request_kind = Some(FAPPAGES_LUCIA_CLIENT_KINDS[i]);
        spec.rate_usd = if vip {
            FAPPAGES_LUCIA_CLIENT_VIP_RATES[i]
        } else {
            ad.rate_usd
        };
    }
    spec
}

pub fn active_ad_to_companion_spec(idx: usize) -> CompanionSpec {
    let i = idx.min(AD_COUNT - 1);
    let lucia = is_lucia_mode();
    let client_mode = is_lucia_client_mode_active();
    if client_mode {
        return lucia_client_ad_to_companion_spec(
            i,
            lucia_listing_tier() == LuciaListingTier::VipHighRoller,
        );
    }
    let ad = &active_ads()[i];
    let mut spec = ad.to_companion_spec(i);
    if lucia {
        spec.male_nude_profile = Some(FAPPAGES_MALE_NUDE_PROFILES[i]);
    }
    spec
}

// =================================================================================================
// DataModel Hashes & Transitions (Verified Against `data.rpf/7586dd004de05e68.rpf`)
// =================================================================================================

// Native `UiHomeScreenApp` + `app_tile` hashes (verified in `data.rpf/7586dd004de05e68.rpf/f1a2138fa194fa06.zmt`)
// Native `UiNewsApp` + card prefab hashes
pub const HASH_UI_NEWS_APP: u32 = 0x004B_2A23; // CS_JOAAT("UiNewsApp")
const HASH_ENABLE_INPUTS: u32 = 0x7199_36F2; // CS_JOAAT("_enableInputs")
const HASH_BACK_PROMPT_TEXT_LABEL: u32 = 0x4B77_7F51; // CS_JOAAT("_backPromptTextLabel")
const HASH_ITEM_SOURCE_ARTICLES_LIST: u32 = 0x7D3D_3FE8; // CS_JOAAT("_itemSourceArticlesList")
const HASH_DETAILS_HEADER_TEXT: u32 = 0x064C_47EE; // CS_JOAAT("_detailsViewHeaderText")
const HASH_DETAILS_IMAGE_TILED_TEX_ID: u32 = 0x6381_3DF3; // CS_JOAAT("_detailsViewImageTiledTextureId")
const HASH_DETAILS_IMAGE_TXD: u32 = 0x1C18_E18E; // CS_JOAAT("_detailsViewImageTxd")
const HASH_DETAILS_IMAGE_TXN: u32 = 0x6204_ED65; // CS_JOAAT("_detailsViewImageTxn")
const HASH_DETAILS_AUTHOR_TILED_TEX_ID: u32 = 0x17B2_B570; // CS_JOAAT("_detailsViewAuthorTiledTextureId")
const HASH_DETAILS_AUTHOR_TXD: u32 = 0xC3C3_5B98; // CS_JOAAT("_detailsViewAuthorTxd")
const HASH_DETAILS_AUTHOR_TXN: u32 = 0x3495_3D3E; // CS_JOAAT("_detailsViewAuthorTxn")
const HASH_DETAILS_AUTHOR_NAME: u32 = 0x6385_5DFE; // CS_JOAAT("_detailsViewAuthorName")
const HASH_DETAILS_BODY_TEXT: u32 = 0x14BB_4C66; // CS_JOAAT("_detailsViewBodyText")

// Card item fields (`hero_article_card_list_item` & `article_card_list_item`)
const HASH_UNIQUE_ID: u32 = 0xD9C6_9813; // CS_JOAAT("_uniqueId")
const HASH_HEADER_TEXT: u32 = 0x4843_DBB2; // CS_JOAAT("_headerText")
const HASH_AUTHOR_NAME: u32 = 0x301D_B532; // CS_JOAAT("_authorName")
const HASH_IMAGE_TILED_TEX_ID: u32 = 0x5FF9_2560; // CS_JOAAT("_imageTiledTextureId")
const HASH_AUTHOR_TILED_TEX_ID: u32 = 0xFCAB_0136; // CS_JOAAT("_authorTiledTextureId")

// Our registered DataModel root & embedded `PAR_TYPE_STRUCT` children
pub const HASH_ROOT_FAPPAGES: u32 = 0x14B8_E63B; // CS_JOAAT("FappagesRoot")
const HASH_STRUCT_NEWS_APP: u32 = 0xF6F9_8BC7; // CS_JOAAT("FappagesNewsApp")
const HASH_STRUCT_AD_ITEM: u32 = 0x03C4_F75D; // CS_JOAAT("FappagesAdItem")

const HASH_FIELD_NEWS: u32 = 0x0B1F_5B0A; // CS_JOAAT("_news")
const HASH_FIELD_ADS: [u32; AD_COUNT] = [
    0xD8BF_F336, // CS_JOAAT("_ad0")
    0xE455_8A61, // CS_JOAAT("_ad1")
    0xF3EB_298C, // CS_JOAAT("_ad2")
    0x05C2_CD3B, // CS_JOAAT("_ad3")
    0xA77E_8FA8, // CS_JOAAT("_ad4")
    0x959F_EBEB, // CS_JOAAT("_ad5")
    0x77CE_B049, // CS_JOAAT("_ad6")
    0x6E45_9D37, // CS_JOAAT("_ad7")
    0x5C9A_F9E2, // CS_JOAAT("_ad8")
    0x4282_C5B2, // CS_JOAAT("_ad9")
];

// `TypeConverter` prefab keys on `app_news_main` (`atHashString` CI-JOAAT)
const HASH_TPL_BREAKING_NEWS_CI: u32 = 0x5CD4_C78B; // CI_JOAAT("BreakingNews")
const HASH_TPL_STANDARD_CI: u32 = 0xBCF0_3FC1; // CI_JOAAT("Standard")

pub const FAPPAGES_AD_ID_BASE: u32 = 0x4641_5000; // "FAP\0" + idx (0..9)

// Cellphone `UIScriptEvent` & transition hashes
const EV_TYPE_ITEM_FOCUSED: u32 = 0x9847_50E7;
const EV_TYPE_ITEM_SELECTED: u32 = 0xB841_988C;
const EV_ACCEPT_CI: u32 = 0x5DAF_DC72;
const EV_ACCEPT_CS: u32 = 0xA67A_ED64;
const EV_EXIT_CI: u32 = 0x728E_4B44;
const EV_EXIT_CS: u32 = 0xBF6F_79CF;
const EV_TEMP_EXIT_CI: u32 = 0xDE4D_21CB;
const EV_TEMP_EXIT_CS: u32 = 0x15CA_731E;

const TRANS_TO_APP_NEWS: u32 = 0xC2B1_577A; // to_app_news
const TRANS_TO_NEWS_ARTICLE: u32 = 0xA7AF_70D9; // to_news_article_screen
/// Verified LinkMap key on `app_news_article` (`5d58d8dc34965439.zmt`): `back` -> `to_news_main`.
const TRANS_ARTICLE_BACK: u32 = 0x3741_8674; // back
const TRANS_EXIT_APP: u32 = 0xF3D4_D121; // exit_app

// Stock labels overridden ONLY while Fappages is open (restored to `None` on close!).
const STOCK_LABEL_BREAKING_NEWS: u32 = 0xFFAF_9F30; // CI_JOAAT("BREAKING_NEWS")
const STOCK_LABEL_CAF_GOBACK: u32 = 0xE82B_A0B6; // CI_JOAAT("CAF_GOBACK")

// Disjoint custom label hash range (`0xBEBE_5300..53FF`)
const TXT_FAPPAGES_APP_NAME: u32 = 0xBEBE_5300;
const TXT_FAPPAGES_BACK: u32 = 0xBEBE_5301;
const TXT_AD_NAME_BASE: u32 = 0xBEBE_5310;
const TXT_AD_HEADLINE_BASE: u32 = 0xBEBE_5320;
const TXT_AD_SUBTITLE_BASE: u32 = 0xBEBE_5330;
const TXT_AD_BODY_BASE: u32 = 0xBEBE_5340;
const TXT_RATE_TITLE_BASE: u32 = 0xBEBE_5350;
const TXT_RATE_STATUS: u32 = 0xBEBE_5354;
const TXT_RATE_SUBTITLE_BASE: u32 = 0xBEBE_5355;
const RATE_ID_BASE: u32 = 0x4641_5100;
const RATE_COUNT: usize = 4;
const RATE_ICONS: [(&str, &[u8]); 3] = [
    (
        "visf.phone.rates.standard",
        include_bytes!("../../../../../../assets/apps/rate-standard.png"),
    ),
    (
        "visf.phone.rates.vip",
        include_bytes!("../../../../../../assets/apps/rate-vip.png"),
    ),
    (
        "visf.phone.rates.pause",
        include_bytes!("../../../../../../assets/apps/rate-pause.png"),
    ),
];

const PAR_TYPE_BOOL: u8 = 0x00;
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
enum FappagesView {
    Closed = 0,
    Feed = 1,
    AdDetail = 2,
    Rates = 3,
    RatePreview = 4,
}

static UNLOCKED_CACHED: AtomicBool = AtomicBool::new(false);
static REGISTERED: AtomicBool = AtomicBool::new(false);
static REGISTERING: AtomicBool = AtomicBool::new(false);
static LOGGED_REG_FAIL: AtomicBool = AtomicBool::new(false);
static VIEW_STATE: AtomicU8 = AtomicU8::new(FappagesView::Closed as u8);
static FOCUSED_AD_IDX: AtomicI32 = AtomicI32::new(0);
static ACTIVE_AD_IDX: AtomicI32 = AtomicI32::new(0);
static PENDING_DETAILS_NOTIFY: AtomicBool = AtomicBool::new(false);
static PENDING_VISE_LAUNCH: AtomicBool = AtomicBool::new(false);
static PENDING_BOOK_CHAT: AtomicBool = AtomicBool::new(false);
static PENDING_RATE_ACTION: AtomicU8 = AtomicU8::new(0);
static RATE_LIST_CONFIGURED: AtomicBool = AtomicBool::new(false);
static RATE_ICON_KEYS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];
static RATE_ICON_NEXT_RETRY_MS: AtomicU64 = AtomicU64::new(0);
static FAPPAGES_PROMPT_SHOWN: AtomicBool = AtomicBool::new(false);
static DETAIL_EVENT_LOG_COUNT: AtomicU32 = AtomicU32::new(0);
static AD_OPENED_AT_MS: AtomicU64 = AtomicU64::new(0);
static BACK_RETURNED_AT_MS: AtomicU64 = AtomicU64::new(0);
static LOGGED_REDIRECTS: AtomicU32 = AtomicU32::new(0);

// =================================================================================================
// `rage::parStructure` + `rage::fwuiDynamicList` ABI (Verified Against `game_scarlett_master.exe`)
// =================================================================================================

#[repr(C, packed)]
#[derive(Copy, Clone)]
struct ParMemberSimpleData {
    extra_attributes: u64,
    extra_data: u64,
    offset: u64,
    name_hash: u32,
    par_type: u8,
    par_subtype: u8,
    flags: u16,
    visit_flags: u16,
    extra_flags: u16,
    init_value: f64,
}

impl ParMemberSimpleData {
    const fn new(name_hash: u32, par_type: u8, init_value: f64) -> Self {
        Self {
            extra_attributes: 0,
            extra_data: 0,
            offset: 0,
            name_hash,
            par_type,
            par_subtype: 0,
            flags: 0x0001,
            visit_flags: 0xFFFF,
            extra_flags: 0,
            init_value,
        }
    }
}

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

#[repr(C, align(8))]
struct DynamicListStorage {
    raw: [u8; 0x138],
}

#[repr(C, align(8))]
struct UiDataModelPathBuf {
    span_ptr: usize,
    span_len: usize,
    hashes: [u32; 48],
    count: i32,
    _pad: i32,
}

impl UiDataModelPathBuf {
    fn pair(h0: u32, h1: u32) -> Self {
        let mut hashes = [0u32; 48];
        hashes[0] = h0;
        hashes[1] = h1;
        Self {
            span_ptr: 0,
            span_len: 2,
            hashes,
            count: 2,
            _pad: 0,
        }
    }

    #[inline]
    fn fix_span_ptr(&mut self) {
        self.span_ptr = self.hashes.as_ptr() as usize;
    }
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
struct AdItemData {
    unique_id: u32,
    header_text: u32,
    author_name: u32,
    _pad: u32,
    image_tiled_tex_id: u64,
    author_tiled_tex_id: u64,
}

#[repr(C, align(8))]
struct NewsAppData {
    enable_inputs: u8,
    _pad: [u8; 3],
    back_prompt_text_label: u32,
    details_header_text: u32,
    details_image_txn: u32,
    details_author_txn: u32,
    details_author_name: u32,
    details_body_text: u32,
    _pad2: u32,
    details_image_tiled_tex_id: u64,
    details_image_txd: u64,
    details_author_tiled_tex_id: u64,
    details_author_txd: u64,
    articles_list: DynamicListStorage,
}

#[repr(C, align(8))]
struct FappagesRootData {
    news: NewsAppData,
    ads: [AdItemData; AD_COUNT],
}

// --- Packed `parStructure` member blobs ---

#[repr(C, packed)]
struct AdItemBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 5],
    m_unique_id: ParMemberStringData,
    m_header: ParMemberStringData,
    m_author: ParMemberStringData,
    m_img_tex: ParMemberStringData,
    m_author_tex: ParMemberStringData,
}

impl AdItemBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 5,
            rel_offsets: [
                core::mem::offset_of!(Self, m_unique_id) as u16,
                core::mem::offset_of!(Self, m_header) as u16,
                core::mem::offset_of!(Self, m_author) as u16,
                core::mem::offset_of!(Self, m_img_tex) as u16,
                core::mem::offset_of!(Self, m_author_tex) as u16,
            ],
            m_unique_id: ParMemberStringData::new(HASH_UNIQUE_ID, PAR_STR_SUBTYPE_HASH32, 0x0000),
            m_header: ParMemberStringData::new(HASH_HEADER_TEXT, PAR_STR_SUBTYPE_HASH32, 0x0000),
            m_author: ParMemberStringData::new(HASH_AUTHOR_NAME, PAR_STR_SUBTYPE_HASH32, 0x0000),
            m_img_tex: ParMemberStringData::new(
                HASH_IMAGE_TILED_TEX_ID,
                PAR_STR_SUBTYPE_HASH64,
                0x0002,
            ),
            m_author_tex: ParMemberStringData::new(
                HASH_AUTHOR_TILED_TEX_ID,
                PAR_STR_SUBTYPE_HASH64,
                0x0002,
            ),
        }
    }
}

#[repr(C, packed)]
struct NewsAppBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 12],
    m_enable_inputs: ParMemberSimpleData,
    m_back_prompt: ParMemberStringData,
    m_details_header: ParMemberStringData,
    m_details_img_tex: ParMemberStringData,
    m_details_img_txd: ParMemberStringData,
    m_details_img_txn: ParMemberStringData,
    m_details_author_tex: ParMemberStringData,
    m_details_author_txd: ParMemberStringData,
    m_details_author_txn: ParMemberStringData,
    m_details_author_name: ParMemberStringData,
    m_details_body: ParMemberStringData,
    m_articles_list: ParMemberStructData,
}

impl NewsAppBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 12,
            rel_offsets: [
                core::mem::offset_of!(Self, m_enable_inputs) as u16,
                core::mem::offset_of!(Self, m_back_prompt) as u16,
                core::mem::offset_of!(Self, m_details_header) as u16,
                core::mem::offset_of!(Self, m_details_img_tex) as u16,
                core::mem::offset_of!(Self, m_details_img_txd) as u16,
                core::mem::offset_of!(Self, m_details_img_txn) as u16,
                core::mem::offset_of!(Self, m_details_author_tex) as u16,
                core::mem::offset_of!(Self, m_details_author_txd) as u16,
                core::mem::offset_of!(Self, m_details_author_txn) as u16,
                core::mem::offset_of!(Self, m_details_author_name) as u16,
                core::mem::offset_of!(Self, m_details_body) as u16,
                core::mem::offset_of!(Self, m_articles_list) as u16,
            ],
            m_enable_inputs: ParMemberSimpleData::new(HASH_ENABLE_INPUTS, PAR_TYPE_BOOL, 1.0),
            m_back_prompt: ParMemberStringData::new(
                HASH_BACK_PROMPT_TEXT_LABEL,
                PAR_STR_SUBTYPE_HASH32,
                0x0000,
            ),
            m_details_header: ParMemberStringData::new(
                HASH_DETAILS_HEADER_TEXT,
                PAR_STR_SUBTYPE_HASH32,
                0x0000,
            ),
            m_details_img_tex: ParMemberStringData::new(
                HASH_DETAILS_IMAGE_TILED_TEX_ID,
                PAR_STR_SUBTYPE_HASH64,
                0x0002,
            ),
            m_details_img_txd: ParMemberStringData::new(
                HASH_DETAILS_IMAGE_TXD,
                PAR_STR_SUBTYPE_HASH64,
                0x0002,
            ),
            m_details_img_txn: ParMemberStringData::new(
                HASH_DETAILS_IMAGE_TXN,
                PAR_STR_SUBTYPE_HASH32,
                0x0000,
            ),
            m_details_author_tex: ParMemberStringData::new(
                HASH_DETAILS_AUTHOR_TILED_TEX_ID,
                PAR_STR_SUBTYPE_HASH64,
                0x0002,
            ),
            m_details_author_txd: ParMemberStringData::new(
                HASH_DETAILS_AUTHOR_TXD,
                PAR_STR_SUBTYPE_HASH64,
                0x0002,
            ),
            m_details_author_txn: ParMemberStringData::new(
                HASH_DETAILS_AUTHOR_TXN,
                PAR_STR_SUBTYPE_HASH32,
                0x0000,
            ),
            m_details_author_name: ParMemberStringData::new(
                HASH_DETAILS_AUTHOR_NAME,
                PAR_STR_SUBTYPE_HASH32,
                0x0000,
            ),
            m_details_body: ParMemberStringData::new(
                HASH_DETAILS_BODY_TEXT,
                PAR_STR_SUBTYPE_HASH32,
                0x0000,
            ),
            m_articles_list: ParMemberStructData::new_embedded(HASH_ITEM_SOURCE_ARTICLES_LIST),
        }
    }
}

#[repr(C, packed)]
struct FappagesRootBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 11],
    m_news: ParMemberStructData,
    m_ad0: ParMemberStructData,
    m_ad1: ParMemberStructData,
    m_ad2: ParMemberStructData,
    m_ad3: ParMemberStructData,
    m_ad4: ParMemberStructData,
    m_ad5: ParMemberStructData,
    m_ad6: ParMemberStructData,
    m_ad7: ParMemberStructData,
    m_ad8: ParMemberStructData,
    m_ad9: ParMemberStructData,
}

impl FappagesRootBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 11,
            rel_offsets: [
                core::mem::offset_of!(Self, m_news) as u16,
                core::mem::offset_of!(Self, m_ad0) as u16,
                core::mem::offset_of!(Self, m_ad1) as u16,
                core::mem::offset_of!(Self, m_ad2) as u16,
                core::mem::offset_of!(Self, m_ad3) as u16,
                core::mem::offset_of!(Self, m_ad4) as u16,
                core::mem::offset_of!(Self, m_ad5) as u16,
                core::mem::offset_of!(Self, m_ad6) as u16,
                core::mem::offset_of!(Self, m_ad7) as u16,
                core::mem::offset_of!(Self, m_ad8) as u16,
                core::mem::offset_of!(Self, m_ad9) as u16,
            ],
            m_news: ParMemberStructData::new_embedded(HASH_FIELD_NEWS),
            m_ad0: ParMemberStructData::new_embedded(HASH_FIELD_ADS[0]),
            m_ad1: ParMemberStructData::new_embedded(HASH_FIELD_ADS[1]),
            m_ad2: ParMemberStructData::new_embedded(HASH_FIELD_ADS[2]),
            m_ad3: ParMemberStructData::new_embedded(HASH_FIELD_ADS[3]),
            m_ad4: ParMemberStructData::new_embedded(HASH_FIELD_ADS[4]),
            m_ad5: ParMemberStructData::new_embedded(HASH_FIELD_ADS[5]),
            m_ad6: ParMemberStructData::new_embedded(HASH_FIELD_ADS[6]),
            m_ad7: ParMemberStructData::new_embedded(HASH_FIELD_ADS[7]),
            m_ad8: ParMemberStructData::new_embedded(HASH_FIELD_ADS[8]),
            m_ad9: ParMemberStructData::new_embedded(HASH_FIELD_ADS[9]),
        }
    }
}

const _: () = {
    assert!(core::mem::size_of::<ParMemberSimpleData>() == 44);
    assert!(core::mem::size_of::<ParMemberStringData>() == 40);
    assert!(core::mem::size_of::<ParMemberStructData>() == 64);
    assert!(core::mem::size_of::<DynamicListStorage>() == 0x138);
    assert!(core::mem::offset_of!(UiDataModelPathBuf, hashes) == 0x10);
    assert!(core::mem::offset_of!(UiDataModelPathBuf, count) == 0xD0);
};

// --- Static instances ---

const fn init_ads_data() -> [AdItemData; AD_COUNT] {
    let mut out = [AdItemData {
        unique_id: 0,
        header_text: 0,
        author_name: 0,
        _pad: 0,
        image_tiled_tex_id: 0,
        author_tiled_tex_id: 0,
    }; AD_COUNT];
    let mut i = 0;
    while i < AD_COUNT {
        out[i] = AdItemData {
            unique_id: FAPPAGES_AD_ID_BASE + i as u32,
            header_text: TXT_AD_HEADLINE_BASE + i as u32,
            author_name: TXT_AD_SUBTITLE_BASE + i as u32,
            _pad: 0,
            image_tiled_tex_id: FAPPAGES_ADS[i].portrait_tex_id,
            author_tiled_tex_id: FAPPAGES_ADS[i].badge_tex_id,
        };
        i += 1;
    }
    out
}

static ROOT_DATA: SyncCell<FappagesRootData> = SyncCell::new(FappagesRootData {
    news: NewsAppData {
        enable_inputs: 1,
        _pad: [0; 3],
        back_prompt_text_label: TXT_FAPPAGES_BACK,
        details_header_text: TXT_AD_HEADLINE_BASE,
        details_image_txn: 0,
        details_author_txn: 0,
        details_author_name: TXT_AD_SUBTITLE_BASE,
        details_body_text: TXT_AD_BODY_BASE,
        _pad2: 0,
        details_image_tiled_tex_id: PORTRAIT_PRICILLA,
        details_image_txd: 0,
        details_author_tiled_tex_id: TEX_APP_ICON_DATING_SMALL,
        details_author_txd: 0,
        articles_list: DynamicListStorage { raw: [0u8; 0x138] },
    },
    ads: init_ads_data(),
});

static DYNAMIC_LIST_VTABLE_CLONE: SyncCell<[usize; 24]> = SyncCell::new([0usize; 24]);

static AD_ITEM_BLOB: SyncCell<AdItemBlob> = SyncCell::new(AdItemBlob::new());
static NEWS_APP_BLOB: SyncCell<NewsAppBlob> = SyncCell::new(NewsAppBlob::new());
static ROOT_BLOB: SyncCell<FappagesRootBlob> = SyncCell::new(FappagesRootBlob::new());

static AD_ITEM_STATIC: SyncCell<ParStructureStaticData<5>> =
    SyncCell::new(ParStructureStaticData {
        par_struct: 0,
        blob_ptr: 0,
        struct_name_hash: HASH_STRUCT_AD_ITEM,
        struct_size: core::mem::size_of::<AdItemData>() as u32,
        flags: 0x0180,
        member_offsets: [
            core::mem::offset_of!(AdItemData, unique_id) as u32,
            core::mem::offset_of!(AdItemData, header_text) as u32,
            core::mem::offset_of!(AdItemData, author_name) as u32,
            core::mem::offset_of!(AdItemData, image_tiled_tex_id) as u32,
            core::mem::offset_of!(AdItemData, author_tiled_tex_id) as u32,
        ],
    });

static NEWS_APP_STATIC: SyncCell<ParStructureStaticData<12>> =
    SyncCell::new(ParStructureStaticData {
        par_struct: 0,
        blob_ptr: 0,
        struct_name_hash: HASH_STRUCT_NEWS_APP,
        struct_size: core::mem::size_of::<NewsAppData>() as u32,
        flags: 0x0180,
        member_offsets: [
            core::mem::offset_of!(NewsAppData, enable_inputs) as u32,
            core::mem::offset_of!(NewsAppData, back_prompt_text_label) as u32,
            core::mem::offset_of!(NewsAppData, details_header_text) as u32,
            core::mem::offset_of!(NewsAppData, details_image_tiled_tex_id) as u32,
            core::mem::offset_of!(NewsAppData, details_image_txd) as u32,
            core::mem::offset_of!(NewsAppData, details_image_txn) as u32,
            core::mem::offset_of!(NewsAppData, details_author_tiled_tex_id) as u32,
            core::mem::offset_of!(NewsAppData, details_author_txd) as u32,
            core::mem::offset_of!(NewsAppData, details_author_txn) as u32,
            core::mem::offset_of!(NewsAppData, details_author_name) as u32,
            core::mem::offset_of!(NewsAppData, details_body_text) as u32,
            core::mem::offset_of!(NewsAppData, articles_list) as u32,
        ],
    });

static ROOT_STATIC: SyncCell<ParStructureStaticData<11>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: HASH_ROOT_FAPPAGES,
    struct_size: core::mem::size_of::<FappagesRootData>() as u32,
    flags: 0x0180,
    member_offsets: [
        core::mem::offset_of!(FappagesRootData, news) as u32,
        (core::mem::offset_of!(FappagesRootData, ads) + 0 * core::mem::size_of::<AdItemData>())
            as u32,
        (core::mem::offset_of!(FappagesRootData, ads) + 1 * core::mem::size_of::<AdItemData>())
            as u32,
        (core::mem::offset_of!(FappagesRootData, ads) + 2 * core::mem::size_of::<AdItemData>())
            as u32,
        (core::mem::offset_of!(FappagesRootData, ads) + 3 * core::mem::size_of::<AdItemData>())
            as u32,
        (core::mem::offset_of!(FappagesRootData, ads) + 4 * core::mem::size_of::<AdItemData>())
            as u32,
        (core::mem::offset_of!(FappagesRootData, ads) + 5 * core::mem::size_of::<AdItemData>())
            as u32,
        (core::mem::offset_of!(FappagesRootData, ads) + 6 * core::mem::size_of::<AdItemData>())
            as u32,
        (core::mem::offset_of!(FappagesRootData, ads) + 7 * core::mem::size_of::<AdItemData>())
            as u32,
        (core::mem::offset_of!(FappagesRootData, ads) + 8 * core::mem::size_of::<AdItemData>())
            as u32,
        (core::mem::offset_of!(FappagesRootData, ads) + 9 * core::mem::size_of::<AdItemData>())
            as u32,
    ],
});

static OWN_ROOT_SP: SyncCell<SharedPtr16> = SyncCell::new(SharedPtr16 { ptr: 0, ctrl: 0 });

// =================================================================================================
// Public Lifecycle & Labels
// =================================================================================================

pub(crate) fn registered() -> bool {
    REGISTERED.load(Ordering::Acquire)
}

#[inline]
pub fn is_enabled() -> bool {
    crate::is_enabled()
}

#[inline]
pub fn should_expose_fappages() -> bool {
    is_enabled() && UNLOCKED_CACHED.load(Ordering::Acquire)
}

#[inline]
pub fn is_open() -> bool {
    VIEW_STATE.load(Ordering::Acquire) != FappagesView::Closed as u8
}

#[inline]
pub fn wants_book_prompt() -> bool {
    VIEW_STATE.load(Ordering::Acquire) == FappagesView::AdDetail as u8 && is_cellphone_active()
}

/// Queues an actionable VISE page after the detail transition settles.
pub fn pump_phone_prompt() {
    if PENDING_BOOK_CHAT.load(Ordering::Acquire)
        || FAPPAGES_PROMPT_SHOWN.load(Ordering::Acquire)
        || crate::is_scene_active()
        || crate::runtime::rva::is_game_paused()
        || crate::now_ms().saturating_sub(AD_OPENED_AT_MS.load(Ordering::Acquire)) < 350
    {
        return;
    }
    if let Some(label) = active_ad_book_prompt_label() {
        let idx = ACTIVE_AD_IDX
            .load(Ordering::Acquire)
            .clamp(0, (AD_COUNT - 1) as i32) as usize;
        let ad = &active_ads()[idx];
        let body = if is_lucia_client_mode_active() && idx == 0 {
            format!("{}\n\n{}", label, lucia_listing_tier().status_label())
        } else {
            crate::vise::i18n::translate_cstr(ad.body_cstr)
                .to_string_lossy()
                .into_owned()
        };
        match crate::ui::native_ui::open_phone_action(
            crate::ui::native_ui::PhoneAction::Fappages,
            ad.display_name,
            &body,
            &label,
        ) {
            crate::ui::native_ui::PhoneActionOpen::Queued => {
                FAPPAGES_PROMPT_SHOWN.store(true, Ordering::Release);
                tracing::info!("intimacy/fappages: queued VISE detail action page for ad #{idx}");
            }
            crate::ui::native_ui::PhoneActionOpen::Failed => {
                FAPPAGES_PROMPT_SHOWN.store(true, Ordering::Release);
            }
            crate::ui::native_ui::PhoneActionOpen::Busy => {}
        }
    }
}

pub fn active_ad_book_prompt_label() -> Option<String> {
    if !wants_book_prompt() {
        return None;
    }
    let idx = ACTIVE_AD_IDX
        .load(Ordering::Acquire)
        .clamp(0, (AD_COUNT - 1) as i32) as usize;
    if is_lucia_client_mode_active() {
        if idx == 0 {
            return Some("Manage My Escort Listing".to_owned());
        }
        let ad = &active_ads()[idx];
        let rate = effective_ad_rate(idx);
        return Some(format!("Accept {} (+${})", ad.display_name, rate));
    }
    let ad = &active_ads()[idx];
    Some(crate::vise::i18n::translate_owned(&format!(
        "Text {} to Book (${})",
        ad.display_name, ad.rate_usd
    )))
}

fn sync_roster_for_protagonist(is_lucia: bool) {
    LUCIA_MODE.store(is_lucia, Ordering::Release);
    ACTIVE_AD_IDX.store(0, Ordering::Release);
    let client_mode = is_lucia && is_lucia_client_mode_enabled();
    let tier = lucia_listing_tier();
    let ads = active_ads();
    for (i, ad) in ads.iter().enumerate() {
        let idx = i as u32;
        crate::vise::pause_entries::set_label(TXT_AD_NAME_BASE + idx, Some(ad.display_name_cstr));
        if client_mode && i == 0 {
            let (hl, sub, body): (&'static CStr, &'static CStr, &'static CStr) = match tier {
                LuciaListingTier::Standard => (
                    c"YOUR AD IS LIVE — LUCIA'S INCALL LISTING (STANDARD $250-$450)",
                    c"ONLINE  |  Apartment Pole, Lap Dance & VIP  |  Manage Listing",
                    c"~g~[MANAGE LISTING] Use the action prompt to change rates or pause the ad!~s~~n~~n~~b~FAPPAGES VICE CITY >> MY ESCORT LISTING >> INCALL~s~~n~~n~Your private incall ad is currently ~g~ONLINE~s~. Scroll down to view 9 verified male clients requesting private apartment pole shows (with live 3D cash tips!), private couch lap dances, and full VIP sessions.~n~~n~~y~HOW IT WORKS:~s~ Open any client request below, accept him on WhatUp!, let him walk into your apartment, then hit your stripper pole, couch, or bed to earn real cash!",
                ),
                LuciaListingTier::VipHighRoller => (
                    c"YOUR AD IS LIVE — LUCIA'S VIP INCALL LISTING ($400-$750)",
                    c"ONLINE (VIP RATES)  |  High-Roller Clients  |  Manage Listing",
                    c"~g~[MANAGE LISTING] Use the action prompt to change rates or pause the ad!~s~~n~~n~~b~FAPPAGES VICE CITY >> MY ESCORT LISTING >> VIP INCALL~s~~n~~n~Your ~y~VIP HIGH-ROLLER~s~ ad is ~g~ONLINE~s~! All 9 incoming client requests below are offering premium payouts ($400-$750 + 3D cash tips).~n~~n~~y~HOW IT WORKS:~s~ Accept a client below on WhatUp!, let him walk into your apartment, then perform on your stripper pole, couch, or bed to earn real cash!",
                ),
                LuciaListingTier::Paused => (
                    c"YOUR AD IS PAUSED — LUCIA'S INCALL LISTING (OFFLINE)",
                    c"PAUSED  |  Incoming Alerts Off  |  Manage Listing",
                    c"~y~[GO ONLINE] Use the action prompt to put your ad back online!~s~~n~~n~~b~FAPPAGES VICE CITY >> MY ESCORT LISTING >> PAUSED~s~~n~~n~Your Fappages listing is currently ~r~PAUSED~s~ so you won't receive random incoming client pings. You can still browse & accept any client request below anytime, or manage your listing to go back online!",
                ),
            };
            crate::vise::pause_entries::set_label(TXT_AD_HEADLINE_BASE + idx, Some(hl));
            crate::vise::pause_entries::set_label(TXT_AD_SUBTITLE_BASE + idx, Some(sub));
            crate::vise::pause_entries::set_label(TXT_AD_BODY_BASE + idx, Some(body));
        } else if client_mode && tier == LuciaListingTier::VipHighRoller {
            let rate = effective_ad_rate(i);
            let kind = FAPPAGES_LUCIA_CLIENT_KINDS[i];
            let tips = if kind == ClientRequestKind::PoleShow {
                " + TIPS"
            } else {
                ""
            };
            let headline = format!(
                "{} — {} (+${rate} VIP{tips})",
                ad.display_name,
                kind.short_label()
            );
            crate::ui::native_ui::set_localized_label(TXT_AD_HEADLINE_BASE + idx, &headline);

            let subtitle = format!(
                "VIP Request: {}  |  Pays +${rate} Cash  |  Ready Now",
                kind.short_label()
            );
            crate::ui::native_ui::set_localized_label(TXT_AD_SUBTITLE_BASE + idx, &subtitle);

            let extra = match kind {
                ClientRequestKind::PoleShow => {
                    " plus live 3D cash tips at your pole (and +$250 if upgraded to full VIP)"
                }
                ClientRequestKind::LapDance => " (plus +$250 if upgraded to a full VIP session)",
                ClientRequestKind::FullVip => " straight into your wallet on completion",
            };
            let body = format!(
                "~g~[ACCEPT VIP CLIENT — EARN +${rate}] Use the action prompt to reply on WhatUp!~s~~n~~n~~b~VIP HIGH-ROLLER REQUEST >> {}~s~~n~~n~{} saw your VIP Fappages listing and is ready to come over to your apartment right now for a {} — paying ~g~+${rate} cash~s~{}.",
                kind.short_label(),
                ad.display_name,
                kind.short_label(),
                extra
            );
            crate::ui::native_ui::set_localized_label(TXT_AD_BODY_BASE + idx, &body);
        } else {
            crate::vise::pause_entries::set_label(
                TXT_AD_HEADLINE_BASE + idx,
                Some(ad.headline_cstr),
            );
            crate::vise::pause_entries::set_label(
                TXT_AD_SUBTITLE_BASE + idx,
                Some(ad.subtitle_cstr),
            );
            crate::vise::pause_entries::set_label(TXT_AD_BODY_BASE + idx, Some(ad.body_cstr));
        }
        unsafe {
            let root = &mut *ROOT_DATA.get();
            root.ads[i].image_tiled_tex_id = ad.portrait_tex_id;
            root.ads[i].author_tiled_tex_id = ad.badge_tex_id;
        }
    }
    load_ad_into_details(0);
}

/// Registers all static Fappages Backpage classifieds text labels via `crate::vise::pause_entries`.
pub fn register_labels() {
    crate::vise::pause_entries::set_label(
        TXT_FAPPAGES_APP_NAME,
        Some(crate::vise::i18n::translate_cstr(c"Fappages")),
    );
    crate::vise::pause_entries::set_label(
        TXT_FAPPAGES_BACK,
        Some(crate::vise::i18n::translate_cstr(c"Back")),
    );
    sync_roster_for_protagonist(is_lucia_mode());
}

const NEWS_LABELS: [u32; 2] = [STOCK_LABEL_BREAKING_NEWS, STOCK_LABEL_CAF_GOBACK];
const NEWS_OVERRIDE_RETRY_MS: u64 = 2_000;

struct NewsOverrides {
    active: [bool; 2],
    retry_at: u64,
}

impl NewsOverrides {
    const fn new() -> Self {
        Self {
            active: [false; 2],
            retry_at: 0,
        }
    }

    fn clear_now(&mut self, clear: &mut impl FnMut(u32) -> Result<(), i32>) -> bool {
        for (index, hash) in NEWS_LABELS.into_iter().enumerate() {
            if self.active[index] {
                match clear(hash) {
                    Ok(()) => self.active[index] = false,
                    Err(status) => tracing::warn!(
                        "intimacy/fappages: VISE text_clear({hash:#x}) failed: status={status}"
                    ),
                }
            }
        }
        !self.active.contains(&true)
    }

    fn clear(&mut self, now: u64, mut clear: impl FnMut(u32) -> Result<(), i32>) -> bool {
        if !self.active.contains(&true) {
            return true;
        }
        if now < self.retry_at {
            return false;
        }
        let cleared = self.clear_now(&mut clear);
        self.retry_at = if cleared {
            0
        } else {
            now.saturating_add(NEWS_OVERRIDE_RETRY_MS)
        };
        cleared
    }

    fn activate(
        &mut self,
        now: u64,
        texts: [&CStr; 2],
        mut set: impl FnMut(u32, &CStr) -> Result<(), i32>,
        mut clear: impl FnMut(u32) -> Result<(), i32>,
    ) -> bool {
        if now < self.retry_at {
            return false;
        }
        for (index, (hash, text)) in NEWS_LABELS.into_iter().zip(texts).enumerate() {
            match set(hash, text) {
                Ok(()) => self.active[index] = true,
                Err(status) => {
                    tracing::warn!(
                        "intimacy/fappages: VISE text_override({hash:#x}) failed: status={status}"
                    );
                    self.clear_now(&mut clear);
                    self.retry_at = now.saturating_add(NEWS_OVERRIDE_RETRY_MS);
                    return false;
                }
            }
        }
        self.retry_at = 0;
        true
    }
}

static NEWS_OVERRIDES: Mutex<NewsOverrides> = Mutex::new(NewsOverrides::new());

fn activate_stock_news_overrides() -> bool {
    let banner = if is_lucia_client_mode_active() {
        c"MY LISTING  |  PAYING CLIENT REQUESTS  |  FAPPAGES"
    } else {
        c"SPONSORED  |  TOP AD  |  FAPPAGES VICE CITY"
    };
    let crumb = if is_lucia_client_mode_active() {
        c"Fappages > My Listing > Clients"
    } else if is_lucia_mode() {
        c"Fappages > Vice City > Men"
    } else {
        c"Fappages > Vice City > Escorts"
    };
    let Ok(mut state) = NEWS_OVERRIDES.lock() else {
        tracing::error!("intimacy/fappages: news override state mutex poisoned");
        return false;
    };
    state.activate(
        crate::now_ms(),
        [
            crate::vise::i18n::translate_cstr(banner),
            crate::vise::i18n::translate_cstr(crumb),
        ],
        crate::ui::vise_bridge::override_stock_text,
        crate::ui::vise_bridge::clear_stock_text,
    )
}

fn clear_stock_news_overrides() -> bool {
    let Ok(mut state) = NEWS_OVERRIDES.lock() else {
        tracing::error!("intimacy/fappages: news override state mutex poisoned");
        return false;
    };
    state.clear(crate::now_ms(), crate::ui::vise_bridge::clear_stock_text)
}

fn close_fappages_state() {
    let was_open =
        VIEW_STATE.swap(FappagesView::Closed as u8, Ordering::AcqRel) != FappagesView::Closed as u8;
    PENDING_BOOK_CHAT.store(false, Ordering::Release);
    PENDING_RATE_ACTION.store(0, Ordering::Release);
    if FAPPAGES_PROMPT_SHOWN.swap(false, Ordering::AcqRel) {
        crate::ui::native_ui::cancel_phone_action(crate::ui::native_ui::PhoneAction::Fappages);
    }
    PENDING_DETAILS_NOTIFY.store(false, Ordering::Release);
    if was_open {
        tracing::info!("intimacy/fappages: closed Fappages -> queued vanilla News label restore");
    }
}

fn return_from_ad_detail() {
    if VIEW_STATE
        .compare_exchange(
            FappagesView::AdDetail as u8,
            FappagesView::Feed as u8,
            Ordering::AcqRel,
            Ordering::Acquire,
        )
        .is_err()
    {
        return;
    }
    BACK_RETURNED_AT_MS.store(crate::now_ms(), Ordering::Release);
    let ok = request_cellphone_transition(TRANS_ARTICLE_BACK);
    tracing::info!("intimacy/fappages: returned from ad detail -> back (0x3741_8674, ok={ok})");
}

// =================================================================================================
// DataModel & `rage::fwuiDynamicList` Registration (Runs Once on the Xbox title UI Thread)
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

/// Concrete override for `rage::fwuiDynamicList::vtable[4]` (`+0x20`, `PopulateRange`).
/// Binds row 0 to `BreakingNews` (`hero_article_card_list_item`) and rows 1..9 to `Standard`
/// (`article_card_list_item`), each using a 2-element path `[FappagesRoot, _ad{idx}]` so
/// `CParDataModelProperty::vtable[+0x98]` (`GetBindingAccess`) returns `4 (READ_WRITE)`.
unsafe extern "win64" fn fappages_dynamic_list_populate_range(
    this: usize,
    start_idx: u32,
    end_idx: u32,
) {
    let b = base();
    if b == 0 || !is_valid_ptr(this) {
        return;
    }
    let get_slot: unsafe extern "win64" fn(usize, u32) -> u32 =
        unsafe { core::mem::transmute(b + RVA_DYNAMIC_LIST_GET_SLOT) };
    let set_elem: unsafe extern "win64" fn(usize, u32, u32, *const UiDataModelPathBuf, *const u32) =
        unsafe { core::mem::transmute(b + RVA_DYNAMIC_LIST_SET_ELEMENT) };
    let total = unsafe { rd::<u32>(this + 0x128) }
        .unwrap_or(AD_COUNT as u32)
        .min(AD_COUNT as u32);
    if total == 0 {
        return;
    }

    let populate_one = |idx: u32| {
        let i = idx as usize;
        if i >= AD_COUNT {
            return;
        }
        let slot = unsafe { get_slot(this, idx) };
        if slot == u32::MAX {
            return;
        }
        let mut path = UiDataModelPathBuf::pair(HASH_ROOT_FAPPAGES, HASH_FIELD_ADS[i]);
        path.fix_span_ptr();
        let prefab_hash = if idx == 0 && !RATE_LIST_CONFIGURED.load(Ordering::Acquire) {
            HASH_TPL_BREAKING_NEWS_CI
        } else {
            HASH_TPL_STANDARD_CI
        };
        unsafe { set_elem(this, idx, slot, &path, &prefab_hash) };
    };

    if start_idx < end_idx {
        let clamped_end = end_idx.min(total);
        for idx in start_idx..clamped_end {
            populate_one(idx);
        }
    } else if start_idx != 0 || end_idx != 0 {
        for idx in start_idx..total {
            populate_one(idx);
        }
        for idx in 0..end_idx.min(total) {
            populate_one(idx);
        }
    }
}

unsafe fn init_articles_dynamic_list(b: usize) -> Option<usize> {
    let get_par_struct: unsafe extern "win64" fn() -> usize =
        unsafe { core::mem::transmute(b + RVA_DYNAMIC_LIST_GET_PAR_STRUCT) };
    let dyn_list_par = unsafe { get_par_struct() };
    if !is_valid_ptr(dyn_list_par) {
        tracing::warn!(
            "intimacy/fappages: fwuiDynamicList::GetStaticParStructure returned invalid ptr"
        );
        return None;
    }

    let src_vt = b + RVA_DYNAMIC_LIST_VTABLE;
    let expected_purecall = b + RVA_PURECALL_STUB;
    let actual_slot4 = unsafe { rd::<usize>(src_vt + 4 * 8) }.unwrap_or(0);
    if actual_slot4 != expected_purecall {
        tracing::warn!(
            "intimacy/fappages: ABORTED fwuiDynamicList vtable clone — slot[4]={actual_slot4:#x} != purecall={expected_purecall:#x}"
        );
        return None;
    }
    let clone_vt = DYNAMIC_LIST_VTABLE_CLONE.get();
    unsafe {
        for i in 0..24 {
            (*clone_vt)[i] = rd::<usize>(src_vt + i * 8).unwrap_or(0);
        }
        (*clone_vt)[4] = fappages_dynamic_list_populate_range as *const () as usize;
    }

    let list_ptr =
        unsafe { core::ptr::addr_of_mut!((*ROOT_DATA.get()).news.articles_list) as usize };
    let ctor: unsafe extern "win64" fn(usize) -> usize =
        unsafe { core::mem::transmute(b + RVA_DYNAMIC_LIST_CTOR) };
    unsafe {
        ctor(list_ptr);
        (list_ptr as *mut usize).write(clone_vt as usize);
    }

    let resize_elems: unsafe extern "win64" fn(usize, u32) =
        unsafe { core::mem::transmute(b + RVA_DYNAMIC_LIST_RESIZE) };
    unsafe { resize_elems(list_ptr + 0x100, AD_COUNT as u32) };

    let elem_count = unsafe { rd::<u32>(list_ptr + 0x104) }.unwrap_or(0);
    let elem_data = unsafe { rd::<usize>(list_ptr + 0x108) }.unwrap_or(0);
    if elem_count != AD_COUNT as u32 || !is_valid_ptr(elem_data) {
        tracing::warn!(
            "intimacy/fappages: fwuiDynamicList ResizeElements failed (count={elem_count}, data={elem_data:#x})"
        );
        return None;
    }

    unsafe {
        ((list_ptr + 0x118) as *mut u32).write(0);
        ((list_ptr + 0x11C) as *mut u32).write(AD_COUNT as u32);
        ((list_ptr + 0x120) as *mut u32).write(0);
        ((list_ptr + 0x124) as *mut u32).write(0);
        ((list_ptr + 0x128) as *mut u32).write(AD_COUNT as u32);
        fappages_dynamic_list_populate_range(list_ptr, 0, AD_COUNT as u32);
    }

    Some(dyn_list_par)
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
            tracing::warn!("intimacy/fappages: rw_attr vtable mismatch — aborting registration");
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
        let Some(dyn_list_par) = init_articles_dynamic_list(b) else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };

        let Some(ad_ps) = register_par_structure(
            b,
            AD_ITEM_STATIC.get(),
            AD_ITEM_BLOB.get() as *mut u8,
            rw_attr_ptr,
        ) else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };

        let nb = NEWS_APP_BLOB.get();
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*nb).m_articles_list.structure_ptr),
            dyn_list_par as u64,
        );
        let Some(news_ps) =
            register_par_structure(b, NEWS_APP_STATIC.get(), nb as *mut u8, rw_attr_ptr)
        else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };

        let rb = ROOT_BLOB.get();
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_news.structure_ptr),
            news_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_ad0.structure_ptr),
            ad_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_ad1.structure_ptr),
            ad_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_ad2.structure_ptr),
            ad_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_ad3.structure_ptr),
            ad_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_ad4.structure_ptr),
            ad_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_ad5.structure_ptr),
            ad_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_ad6.structure_ptr),
            ad_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_ad7.structure_ptr),
            ad_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_ad8.structure_ptr),
            ad_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_ad9.structure_ptr),
            ad_ps as u64,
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
            HASH_ROOT_FAPPAGES,
            root_ps,
            ROOT_DATA.get() as usize,
            OWN_ROOT_SP.get(),
        )
    };

    if ok {
        REGISTERED.store(true, Ordering::Release);
        tracing::info!(
            "intimacy/fappages: registered FappagesRoot + fwuiDynamicList ({AD_COUNT} Backpage stripper ads)"
        );
    } else {
        tracing::warn!("intimacy/fappages: failed to register FappagesRoot DataModel");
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

fn resize_news_list(count: usize) -> bool {
    let b = base();
    if b == 0 || !registered() {
        return false;
    }
    let list = unsafe { core::ptr::addr_of_mut!((*ROOT_DATA.get()).news.articles_list) as usize };
    let resize: unsafe extern "win64" fn(usize, u32) =
        unsafe { core::mem::transmute(b + RVA_DYNAMIC_LIST_RESIZE) };
    let previous = unsafe { rd::<u32>(list + 0x104) }.unwrap_or(0);
    unsafe { resize(list + 0x100, count as u32) };
    let actual = unsafe { rd::<u32>(list + 0x104) }.unwrap_or(0);
    let data = unsafe { rd::<usize>(list + 0x108) }.unwrap_or(0);
    if actual != count as u32 || !is_valid_ptr(data) {
        tracing::error!(
            "intimacy[listing-rates]: list resize failed requested={count} actual={actual} data={data:#x}"
        );
        if previous != 0 {
            unsafe { resize(list + 0x100, previous) };
            let restored = unsafe { rd::<u32>(list + 0x104) }.unwrap_or(0);
            let restored_data = unsafe { rd::<usize>(list + 0x108) }.unwrap_or(0);
            if restored != previous || !is_valid_ptr(restored_data) {
                tracing::error!(
                    "intimacy[listing-rates]: list rollback failed expected={previous} actual={restored}"
                );
                close_fappages_state();
                let ok = request_cellphone_transition(TRANS_EXIT_APP);
                tracing::error!("intimacy[listing-rates]: exiting damaged list ok={ok}");
            } else {
                refresh_news_list();
            }
        }
        return false;
    }
    unsafe {
        ((list + 0x118) as *mut u32).write(0);
        ((list + 0x11C) as *mut u32).write(count as u32);
        ((list + 0x120) as *mut u32).write(0);
        ((list + 0x124) as *mut u32).write(0);
        ((list + 0x128) as *mut u32).write(count as u32);
    }
    true
}

fn refresh_news_list() {
    let list = unsafe { core::ptr::addr_of_mut!((*ROOT_DATA.get()).news.articles_list) as usize };
    let count = if RATE_LIST_CONFIGURED.load(Ordering::Acquire) {
        RATE_COUNT
    } else {
        AD_COUNT
    };
    unsafe { fappages_dynamic_list_populate_range(list, 0, count as u32) };
    notify_datamodel_property(&[
        HASH_ROOT_FAPPAGES,
        HASH_FIELD_NEWS,
        HASH_ITEM_SOURCE_ARTICLES_LIST,
    ]);
    for i in 0..count {
        for field in [
            HASH_UNIQUE_ID,
            HASH_HEADER_TEXT,
            HASH_AUTHOR_NAME,
            HASH_IMAGE_TILED_TEX_ID,
            HASH_AUTHOR_TILED_TEX_ID,
        ] {
            notify_datamodel_property(&[HASH_ROOT_FAPPAGES, HASH_FIELD_ADS[i], field]);
        }
    }
}

fn show_rate_list() -> bool {
    let keys = RATE_ICON_KEYS
        .each_ref()
        .map(|key| key.load(Ordering::Acquire));
    if keys.contains(&0) {
        tracing::warn!("intimacy[listing-rates]: icons not ready; cannot open list");
        return false;
    }
    if !resize_news_list(RATE_COUNT) {
        return false;
    }
    let labels = [c"Ad preview", c"Standard", c"VIP", c"Pause"];
    for (i, label) in labels.into_iter().enumerate() {
        crate::vise::pause_entries::set_label(TXT_RATE_TITLE_BASE + i as u32, Some(label));
    }
    for (i, label) in [c"$250-$450", c"$400-$750", c"Offline"]
        .into_iter()
        .enumerate()
    {
        crate::vise::pause_entries::set_label(TXT_RATE_SUBTITLE_BASE + i as u32, Some(label));
    }
    let status = match lucia_listing_tier() {
        LuciaListingTier::Standard => "Active: Standard",
        LuciaListingTier::VipHighRoller => "Active: VIP",
        LuciaListingTier::Paused => "Currently paused",
    };
    crate::vise::pause_entries::set_dynamic_label(
        TXT_RATE_STATUS,
        Some(&crate::vise::i18n::translate_owned(status)),
    );
    unsafe {
        let root = &mut *ROOT_DATA.get();
        for i in 0..RATE_COUNT {
            root.ads[i] = AdItemData {
                unique_id: RATE_ID_BASE + i as u32,
                header_text: TXT_RATE_TITLE_BASE + i as u32,
                author_name: if i == 0 {
                    TXT_RATE_STATUS
                } else {
                    TXT_RATE_SUBTITLE_BASE + (i - 1) as u32
                },
                _pad: 0,
                image_tiled_tex_id: if i == 0 {
                    TEX_CONTACT_LUCIA_AVATAR
                } else {
                    keys[i - 1]
                },
                author_tiled_tex_id: 0,
            };
        }
    }
    FOCUSED_AD_IDX.store(0, Ordering::Release);
    VIEW_STATE.store(FappagesView::Rates as u8, Ordering::Release);
    RATE_LIST_CONFIGURED.store(true, Ordering::Release);
    BACK_RETURNED_AT_MS.store(crate::now_ms(), Ordering::Release);
    refresh_news_list();
    tracing::info!(
        "intimacy[listing-rates]: showing preview and three rates tier={:?}",
        lucia_listing_tier()
    );
    true
}

fn restore_feed_list() -> bool {
    if !RATE_LIST_CONFIGURED.load(Ordering::Acquire) {
        return true;
    }
    if !resize_news_list(AD_COUNT) {
        return false;
    }
    unsafe { (*ROOT_DATA.get()).ads = init_ads_data() };
    RATE_LIST_CONFIGURED.store(false, Ordering::Release);
    sync_roster_for_protagonist(is_lucia_mode());
    FOCUSED_AD_IDX.store(0, Ordering::Release);
    VIEW_STATE.store(FappagesView::Feed as u8, Ordering::Release);
    BACK_RETURNED_AT_MS.store(crate::now_ms(), Ordering::Release);
    refresh_news_list();
    tracing::info!("intimacy[listing-rates]: restored Fappages feed");
    true
}

// =================================================================================================
// Native Hooks Called Cleanly From `phone/mod.rs` (Zero Duplicate Detours!)
// =================================================================================================

#[inline]
fn is_fappages_news_prop(prop_hash: u32) -> bool {
    matches!(
        prop_hash,
        HASH_ENABLE_INPUTS
            | HASH_BACK_PROMPT_TEXT_LABEL
            | HASH_ITEM_SOURCE_ARTICLES_LIST
            | HASH_DETAILS_HEADER_TEXT
            | HASH_DETAILS_IMAGE_TILED_TEX_ID
            | HASH_DETAILS_IMAGE_TXD
            | HASH_DETAILS_IMAGE_TXN
            | HASH_DETAILS_AUTHOR_TILED_TEX_ID
            | HASH_DETAILS_AUTHOR_TXD
            | HASH_DETAILS_AUTHOR_TXN
            | HASH_DETAILS_AUTHOR_NAME
            | HASH_DETAILS_BODY_TEXT
    )
}

/// Called from `phone/mod.rs::hook_ui_datamodel_path_canonicalize`.
/// While Fappages is open (`VIEW_STATE != Closed`), redirects `UiNewsApp.<prop>` to
/// `[FappagesRoot, _news, <prop>]` so link & unlink stay 100% symmetric and the game's real News app
/// remains completely untouched whenever Fappages is closed.
pub unsafe fn maybe_redirect_news_path(path_ptr: usize) -> bool {
    if !is_open() || !should_expose_fappages() || !is_valid_ptr(path_ptr) {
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
    if h0 != HASH_UI_NEWS_APP {
        return false;
    }
    let Some(h1) = (unsafe { rd::<u32>(span_ptr + 4) }) else {
        return false;
    };
    if !is_fappages_news_prop(h1) || !ensure_registered_ui_thread() {
        return false;
    }

    unsafe {
        let hashes_ptr = (path_ptr + 0x10) as *mut u32;
        core::ptr::write(hashes_ptr.add(0), HASH_ROOT_FAPPAGES);
        core::ptr::write(hashes_ptr.add(1), HASH_FIELD_NEWS);
        core::ptr::write(hashes_ptr.add(2), h1);
        core::ptr::write(path_ptr as *mut usize, hashes_ptr as usize);
        core::ptr::write((path_ptr + 0x08) as *mut usize, 3usize);
        core::ptr::write((path_ptr + 0xD0) as *mut i32, 3i32);
    }

    if LOGGED_REDIRECTS.load(Ordering::Relaxed) < 32 {
        LOGGED_REDIRECTS.fetch_add(1, Ordering::Relaxed);
        tracing::info!(
            "intimacy/fappages: routed UiNewsApp.{h1:#010x} -> FappagesRoot._news.{h1:#010x}"
        );
    }
    true
}

fn ad_badge_key(badge: u64, icon: Option<u64>) -> u64 {
    if badge == 0 { icon.unwrap_or(0) } else { badge }
}

fn load_ad_into_details(idx: usize) {
    let idx = idx.min(AD_COUNT - 1);
    let ad = &active_ads()[idx];
    ACTIVE_AD_IDX.store(idx as i32, Ordering::Release);
    unsafe {
        let root = &mut *ROOT_DATA.get();
        root.news.details_header_text = TXT_AD_HEADLINE_BASE + idx as u32;
        root.news.details_author_name = TXT_AD_SUBTITLE_BASE + idx as u32;
        root.news.details_body_text = TXT_AD_BODY_BASE + idx as u32;
        root.news.details_image_tiled_tex_id = ad.portrait_tex_id;
        // Labels are initialized before VISE's first game tick registers the picture.
        let icon = crate::ui::vise_bridge::phone_app_picture_key(
            crate::ui::vise_bridge::PhoneApp::Fappages,
        );
        root.news.details_author_tiled_tex_id = ad_badge_key(ad.badge_tex_id, icon);
        root.news.details_image_txd = 0;
        root.news.details_image_txn = 0;
        root.news.details_author_txd = 0;
        root.news.details_author_txn = 0;
    }
    PENDING_DETAILS_NOTIFY.store(true, Ordering::Release);
}

#[inline]
fn ad_index_from_uid(uid: u32) -> Option<usize> {
    if uid >= FAPPAGES_AD_ID_BASE && uid < FAPPAGES_AD_ID_BASE + AD_COUNT as u32 {
        Some((uid - FAPPAGES_AD_ID_BASE) as usize)
    } else {
        None
    }
}

#[inline]
fn is_exit_event_hash(h: u32) -> bool {
    matches!(
        h,
        EV_EXIT_CI | EV_EXIT_CS | EV_TEMP_EXIT_CI | EV_TEMP_EXIT_CS
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FeedAction {
    Ignore,
    FocusAd(usize),
    OpenAd(usize),
    ExitFeed,
}

fn launch_from_home() -> bool {
    if !activate_stock_news_overrides() {
        return false;
    }
    if !restore_feed_list() {
        tracing::error!("intimacy[listing-rates]: unable to restore Fappages feed");
        let _ = clear_stock_news_overrides();
        return false;
    }
    FOCUSED_AD_IDX.store(0, Ordering::Release);
    sync_roster_for_protagonist(is_lucia_mode());
    load_ad_into_details(0);
    VIEW_STATE.store(FappagesView::Feed as u8, Ordering::Release);
    let ok = request_cellphone_transition(TRANS_TO_APP_NEWS);
    if !ok {
        VIEW_STATE.store(FappagesView::Closed as u8, Ordering::Release);
        let _ = clear_stock_news_overrides();
    }
    tracing::info!("intimacy/fappages: launched VISE Fappages tile (ok={ok})");
    ok
}

pub(crate) fn try_return_from_chat() -> bool {
    registered()
        && should_expose_fappages()
        && is_cellphone_active()
        && VIEW_STATE.load(Ordering::Acquire) == FappagesView::Closed as u8
        && launch_from_home()
}

pub(crate) fn pump_vise_home_app() {
    let overrides_ready = if VIEW_STATE.load(Ordering::Acquire) == FappagesView::Closed as u8 {
        clear_stock_news_overrides()
    } else {
        true
    };
    let desired = should_expose_fappages();
    if desired
        && is_cellphone_active()
        && RATE_ICON_KEYS
            .iter()
            .any(|key| key.load(Ordering::Acquire) == 0)
        && crate::now_ms() >= RATE_ICON_NEXT_RETRY_MS.load(Ordering::Acquire)
    {
        RATE_ICON_NEXT_RETRY_MS.store(crate::now_ms().saturating_add(2_000), Ordering::Release);
        for (i, (name, png)) in RATE_ICONS.iter().enumerate() {
            if RATE_ICON_KEYS[i].load(Ordering::Acquire) == 0 {
                if let Some(key) = crate::ui::vise_bridge::load_png_picture(name, png) {
                    RATE_ICON_KEYS[i].store(key, Ordering::Release);
                    tracing::info!("intimacy[listing-rates]: loaded icon {name} key={key:#018x}");
                } else {
                    tracing::warn!("intimacy[listing-rates]: unable to load icon {name}; retrying");
                }
            }
        }
    }
    let launched = crate::ui::vise_bridge::pump_phone_app(
        crate::ui::vise_bridge::PhoneApp::Fappages,
        desired,
        "visf.fappages",
        "Fappages",
        HOME_APP_ICON_NAME,
        HOME_APP_ICON_RGBA,
    );
    if launched {
        PENDING_VISE_LAUNCH.store(true, Ordering::Release);
    }
    if !RATE_LIST_CONFIGURED.load(Ordering::Acquire)
        && let Some(icon_key) = crate::ui::vise_bridge::phone_app_picture_key(
            crate::ui::vise_bridge::PhoneApp::Fappages,
        )
    {
        unsafe {
            let root = &mut *ROOT_DATA.get();
            let idx = ACTIVE_AD_IDX
                .load(Ordering::Acquire)
                .clamp(0, (AD_COUNT - 1) as i32) as usize;
            root.news.details_author_tiled_tex_id =
                ad_badge_key(active_ads()[idx].badge_tex_id, Some(icon_key));
            for (ad, source) in root.ads.iter_mut().zip(active_ads()) {
                ad.author_tiled_tex_id = ad_badge_key(source.badge_tex_id, Some(icon_key));
            }
        }
    }
    if !desired || !is_cellphone_active() {
        PENDING_VISE_LAUNCH.store(false, Ordering::Release);
    }
    if PENDING_VISE_LAUNCH.load(Ordering::Acquire)
        && registered()
        && desired
        && overrides_ready
        && VIEW_STATE.load(Ordering::Acquire) == FappagesView::Closed as u8
        && launch_from_home()
    {
        PENDING_VISE_LAUNCH.store(false, Ordering::Release);
    }
}

/// Pure classifier for `app_news_main` (`FappagesView::Feed`) events (unit-tested offline).
/// Checks `EXIT` **before** `EV_TYPE_ITEM_SELECTED` because the game's `uiScreenHotkeyBehavior` emits
/// `event_hash == EV_TYPE_ITEM_SELECTED (0xB841_988C)` with `hash_param == EXIT (0x728E_4B44)` on Back!
fn classify_feed_event(event_hash: u32, hash_param: u32, focused_idx: usize) -> FeedAction {
    if event_hash == EV_TYPE_ITEM_FOCUSED {
        if let Some(idx) = ad_index_from_uid(hash_param) {
            return FeedAction::FocusAd(idx);
        }
        return FeedAction::Ignore;
    }
    if is_exit_event_hash(hash_param) || is_exit_event_hash(event_hash) {
        return FeedAction::ExitFeed;
    }
    let is_accept = hash_param == EV_ACCEPT_CI
        || hash_param == EV_ACCEPT_CS
        || event_hash == EV_ACCEPT_CI
        || event_hash == EV_ACCEPT_CS
        || (event_hash == EV_TYPE_ITEM_SELECTED && ad_index_from_uid(hash_param).is_some());
    if is_accept {
        let idx = ad_index_from_uid(hash_param).unwrap_or(focused_idx.min(AD_COUNT - 1));
        return FeedAction::OpenAd(idx);
    }
    FeedAction::Ignore
}

fn classify_rate_event(event_hash: u32, hash_param: u32, focused_idx: usize) -> FeedAction {
    let index = hash_param
        .checked_sub(RATE_ID_BASE)
        .filter(|&i| i < RATE_COUNT as u32)
        .map(|i| i as usize);
    if event_hash == EV_TYPE_ITEM_FOCUSED {
        return index.map_or(FeedAction::Ignore, FeedAction::FocusAd);
    }
    if is_exit_event_hash(hash_param) || is_exit_event_hash(event_hash) {
        return FeedAction::ExitFeed;
    }
    if matches!(event_hash, EV_ACCEPT_CI | EV_ACCEPT_CS)
        || matches!(hash_param, EV_ACCEPT_CI | EV_ACCEPT_CS)
    {
        return if focused_idx < RATE_COUNT {
            FeedAction::OpenAd(focused_idx)
        } else {
            FeedAction::Ignore
        };
    }
    if event_hash == EV_TYPE_ITEM_SELECTED {
        return index.map_or(FeedAction::Ignore, FeedAction::OpenAd);
    }
    FeedAction::Ignore
}

fn rate_action_tier(action: u8) -> Option<LuciaListingTier> {
    match action {
        4 => Some(LuciaListingTier::Standard),
        5 => Some(LuciaListingTier::VipHighRoller),
        6 => Some(LuciaListingTier::Paused),
        _ => None,
    }
}

/// Handles `CELLPHONE` channel `UIScriptEvent`s for Fappages home tile + feed + ad detail.
/// Returns `true` if the event was consumed by Fappages (caller should NOT pass it to vanilla).
pub fn handle_cellphone_event(event_hash: u32, hash_param: u32) -> bool {
    if !should_expose_fappages() {
        return false;
    }

    let view = VIEW_STATE.load(Ordering::Acquire);

    // Home tile focus and launch are owned by VISE.
    if view == FappagesView::Closed as u8 {
        return false;
    }

    if PENDING_RATE_ACTION.load(Ordering::Acquire) != 0 {
        return true;
    }

    if view == FappagesView::Rates as u8 {
        let focused = FOCUSED_AD_IDX.load(Ordering::Acquire).max(0) as usize;
        match classify_rate_event(event_hash, hash_param, focused) {
            FeedAction::FocusAd(idx) => FOCUSED_AD_IDX.store(idx as i32, Ordering::Release),
            FeedAction::ExitFeed => {
                tracing::info!("intimacy[listing-rates]: back without changing tier");
                PENDING_RATE_ACTION.store(2, Ordering::Release);
            }
            FeedAction::OpenAd(idx) => {
                if crate::now_ms().saturating_sub(BACK_RETURNED_AT_MS.load(Ordering::Acquire))
                    >= 250
                {
                    tracing::info!("intimacy[listing-rates]: selected row={idx}");
                    PENDING_RATE_ACTION.store(3 + idx as u8, Ordering::Release);
                }
            }
            FeedAction::Ignore => return false,
        }
        return true;
    }

    // 2. Inside Fappages Feed (`app_news_main`)
    if view == FappagesView::Feed as u8 {
        let cur_focused = FOCUSED_AD_IDX
            .load(Ordering::Acquire)
            .clamp(0, (AD_COUNT - 1) as i32) as usize;
        match classify_feed_event(event_hash, hash_param, cur_focused) {
            FeedAction::FocusAd(idx) => {
                FOCUSED_AD_IDX.store(idx as i32, Ordering::Release);
                return true;
            }
            FeedAction::ExitFeed => {
                close_fappages_state();
                let ok = request_cellphone_transition(TRANS_EXIT_APP);
                tracing::info!("intimacy/fappages: exited Fappages feed -> exit_app (ok={ok})");
                return true;
            }
            FeedAction::OpenAd(idx) => {
                let now = crate::now_ms();
                if now.saturating_sub(BACK_RETURNED_AT_MS.load(Ordering::Acquire)) < 250 {
                    return true;
                }
                if idx == 0 && is_lucia_client_mode_active() {
                    PENDING_RATE_ACTION.store(1, Ordering::Release);
                    return true;
                }
                load_ad_into_details(idx);
                AD_OPENED_AT_MS.store(now, Ordering::Release);
                DETAIL_EVENT_LOG_COUNT.store(0, Ordering::Release);
                VIEW_STATE.store(FappagesView::AdDetail as u8, Ordering::Release);
                PENDING_BOOK_CHAT.store(true, Ordering::Release);
                return true;
            }
            FeedAction::Ignore => return false,
        }
    }

    // 3. Inside Fappages Ad Detail (`app_news_article`)
    if view == FappagesView::RatePreview as u8 {
        if is_exit_event_hash(hash_param) || is_exit_event_hash(event_hash) {
            let ok = request_cellphone_transition(TRANS_ARTICLE_BACK);
            if ok {
                VIEW_STATE.store(FappagesView::Rates as u8, Ordering::Release);
                BACK_RETURNED_AT_MS.store(crate::now_ms(), Ordering::Release);
            } else {
                tracing::error!("intimacy[listing-rates]: unable to return from ad preview");
                crate::people::undress::request_toast(
                    "FAPPAGES",
                    "Unable to return to the listing. Please try again.",
                    4.0,
                );
            }
            tracing::info!("intimacy[listing-rates]: preview back ok={ok}");
            return true;
        }
        return false;
    }

    if view == FappagesView::AdDetail as u8 {
        if event_hash != EV_TYPE_ITEM_FOCUSED
            && DETAIL_EVENT_LOG_COUNT.fetch_add(1, Ordering::Relaxed) < 20
        {
            tracing::info!(
                "intimacy/fappages: detail event={event_hash:#010x} param={hash_param:#010x}"
            );
        }
        if is_exit_event_hash(hash_param) || is_exit_event_hash(event_hash) {
            if FAPPAGES_PROMPT_SHOWN.swap(false, Ordering::AcqRel) {
                crate::ui::native_ui::cancel_phone_action(
                    crate::ui::native_ui::PhoneAction::Fappages,
                );
            }
            return_from_ad_detail();
            return true;
        }
        return false;
    }

    false
}

/// Handles the VISE detail-page confirmation and opens the selected booking flow.
pub fn on_book_prompt_triggered() {
    if VIEW_STATE.load(Ordering::Acquire) != FappagesView::AdDetail as u8 {
        return;
    }
    let idx = ACTIVE_AD_IDX
        .load(Ordering::Acquire)
        .clamp(0, (AD_COUNT - 1) as i32) as usize;
    if is_lucia_client_mode_active() && idx == 0 {
        return_from_ad_detail();
        PENDING_RATE_ACTION.store(1, Ordering::Release);
        return;
    }
    close_fappages_state();
    crate::ui::phone::open_escort_booking_chat(idx);
    tracing::info!(
        "intimacy/fappages: 'Accept / Text to Book' triggered for ad #{idx} '{}' (client_mode={}) -> opening native WhatUp! chat",
        active_ads()[idx].display_name,
        is_lucia_client_mode_active()
    );
}

/// Per-frame main-thread tick (called right after `phone::tick()`).
pub fn tick() {
    if !is_enabled() {
        UNLOCKED_CACHED.store(false, Ordering::Release);
        close_fappages_state();
        return;
    }

    let player_ped = local_player_ped().filter(|&p| is_ped_live(p));
    let protag = player_ped.and_then(|_| active_protagonist());
    let unlocked = protag.is_some() && !is_on_mission();
    if let Some(p) = protag {
        let want_lucia = p == ActiveProtagonist::Lucia;
        if want_lucia != LUCIA_MODE.load(Ordering::Acquire) {
            close_fappages_state();
            sync_roster_for_protagonist(want_lucia);
            tracing::info!(
                "intimacy/fappages: switched active roster -> {}",
                if want_lucia {
                    "Lucia (Men's Edition)"
                } else {
                    "Jason (Escorts)"
                }
            );
        }
    }
    let prev = UNLOCKED_CACHED.swap(unlocked, Ordering::AcqRel);
    if unlocked != prev {
        tracing::info!("intimacy/fappages: gate state -> unlocked={unlocked}");
    }
    if !unlocked {
        PENDING_LUCIA_LISTING_TIER.store(u8::MAX, Ordering::Release);
        close_fappages_state();
        return;
    }

    if FAPPAGES_PROMPT_SHOWN.load(Ordering::Acquire) {
        let action = crate::ui::native_ui::PhoneAction::Fappages;
        if let Some(choice) = crate::ui::native_ui::take_phone_action(action) {
            FAPPAGES_PROMPT_SHOWN.store(false, Ordering::Release);
            tracing::info!("intimacy/fappages: VISE detail action selected {choice:?}");
            match choice {
                crate::ui::native_ui::KitchenChoice::Bikini => on_book_prompt_triggered(),
                _ => return_from_ad_detail(),
            }
        } else if !crate::ui::native_ui::phone_action_active(action) {
            FAPPAGES_PROMPT_SHOWN.store(false, Ordering::Release);
            tracing::error!("intimacy/fappages: VISE detail action page failed to open");
            crate::people::undress::request_toast(
                "FAPPAGES",
                "Unable to open the selection. Please try again.",
                4.0,
            );
            if VIEW_STATE.load(Ordering::Acquire) == FappagesView::AdDetail as u8 {
                return_from_ad_detail();
            }
        }
    }

    // If the player pocketed the phone, restore the vanilla News screen state.
    if !is_cellphone_active() {
        if is_open() {
            close_fappages_state();
        }
    }
    let rate_action = PENDING_RATE_ACTION.swap(0, Ordering::AcqRel);
    if rate_action != 0 && is_cellphone_active() && is_open() {
        if rate_action == 1 {
            if !show_rate_list() {
                tracing::error!("intimacy[listing-rates]: unable to open rate list");
                crate::people::undress::request_toast(
                    "FAPPAGES",
                    "Rate settings unavailable. Please try again.",
                    5.0,
                );
            }
        } else if rate_action == 3 {
            load_ad_into_details(0);
            VIEW_STATE.store(FappagesView::RatePreview as u8, Ordering::Release);
            let ok = request_cellphone_transition(TRANS_TO_NEWS_ARTICLE);
            if !ok {
                VIEW_STATE.store(FappagesView::Rates as u8, Ordering::Release);
                tracing::error!("intimacy[listing-rates]: unable to open ad preview");
                crate::people::undress::request_toast(
                    "FAPPAGES",
                    "Unable to open ad preview. Please try again.",
                    4.0,
                );
            }
            tracing::info!("intimacy[listing-rates]: preview open ok={ok}");
        } else if restore_feed_list() {
            if let Some(tier) = rate_action_tier(rate_action) {
                queue_lucia_listing_tier(tier);
            }
            tracing::info!("intimacy[listing-rates]: returned to feed action={rate_action}");
        } else {
            tracing::error!(
                "intimacy[listing-rates]: unable to return to feed action={rate_action}"
            );
            crate::people::undress::request_toast(
                "FAPPAGES",
                "Unable to return to the listing. Please try again.",
                5.0,
            );
        }
    }
    if PENDING_BOOK_CHAT.load(Ordering::Acquire) {
        on_book_prompt_triggered();
        PENDING_BOOK_CHAT.store(false, Ordering::Release);
    }

    // Handle completed Lucia Fappages Listing Tier modal choice.
    let modal_tier = crate::ui::native_ui::take_lucia_listing_choice().map(|choice| match choice {
        crate::ui::native_ui::KitchenChoice::Bikini => LuciaListingTier::Standard,
        crate::ui::native_ui::KitchenChoice::Nude => LuciaListingTier::VipHighRoller,
        crate::ui::native_ui::KitchenChoice::Decline => LuciaListingTier::Paused,
    });
    let pending = PENDING_LUCIA_LISTING_TIER.swap(u8::MAX, Ordering::AcqRel);
    if let Some(new_tier) =
        modal_tier.or_else(|| (pending != u8::MAX).then(|| LuciaListingTier::from_u8(pending)))
    {
        LUCIA_LISTING_TIER.store(new_tier as u8, Ordering::Release);
        if !RATE_LIST_CONFIGURED.load(Ordering::Acquire) {
            sync_roster_for_protagonist(is_lucia_mode());
            if VIEW_STATE.load(Ordering::Acquire) == FappagesView::Feed as u8 {
                refresh_news_list();
            }
        }
        LAST_CLIENT_PING_MS.store(crate::now_ms(), Ordering::Release);
        crate::people::undress::request_toast("FAPPAGES LISTING", new_tier.status_label(), 4.0);
        tracing::info!("intimacy/fappages: Lucia listing tier updated -> {new_tier:?}");
    }

    // Periodic incoming Fappages client notification pings while Lucia's listing is Online in free-roam.
    if is_lucia_client_mode_active()
        && lucia_listing_tier() != LuciaListingTier::Paused
        && !is_cellphone_active()
        && !crate::is_scene_active()
        && !crate::ui::native_ui::is_modal_open()
        && crate::interaction::companion::active_companion_ped().is_none()
        && !crate::interaction::escort::is_active_dance_or_solicit_fast()
        && !crate::interaction::strip_club::is_on_shift()
    {
        let now = crate::now_ms();
        let last = LAST_CLIENT_PING_MS.load(Ordering::Relaxed);
        if last == 0 {
            // Wait ~45s after first entering free-roam before the first ambient ping.
            LAST_CLIENT_PING_MS.store(now.saturating_sub(65_000), Ordering::Relaxed);
        } else if now.saturating_sub(last) >= 110_000 {
            LAST_CLIENT_PING_MS.store(now, Ordering::Release);
            let slot = 1
                + ((NEXT_CLIENT_PING_IDX.fetch_add(1, Ordering::Relaxed) as usize)
                    % (AD_COUNT - 1));
            let ad = &FAPPAGES_LUCIA_CLIENT_ADS[slot];
            let kind = FAPPAGES_LUCIA_CLIENT_KINDS[slot];
            let rate = effective_ad_rate(slot);
            crate::runtime::rva::play_text_alert_sound();
            crate::people::undress::request_toast(
                "FAPPAGES CLIENT REQUEST",
                &format!(
                    "{} wants a {} at your apartment (+${rate}). Open Fappages on your phone to accept!",
                    ad.display_name,
                    kind.short_label()
                ),
                5.0,
            );
            tracing::info!(
                "intimacy/fappages: incoming client alert -> '{}' ({:?}, +${rate})",
                ad.display_name,
                kind
            );
        }
    }

    // Flush deferred detail-view DataModel notifications safely from main thread (`tid != ui_owner_tid`).
    if PENDING_DETAILS_NOTIFY.swap(false, Ordering::AcqRel) && is_open() {
        notify_datamodel_property(&[
            HASH_ROOT_FAPPAGES,
            HASH_FIELD_NEWS,
            HASH_DETAILS_HEADER_TEXT,
        ]);
        notify_datamodel_property(&[
            HASH_ROOT_FAPPAGES,
            HASH_FIELD_NEWS,
            HASH_DETAILS_AUTHOR_NAME,
        ]);
        notify_datamodel_property(&[HASH_ROOT_FAPPAGES, HASH_FIELD_NEWS, HASH_DETAILS_BODY_TEXT]);
        notify_datamodel_property(&[
            HASH_ROOT_FAPPAGES,
            HASH_FIELD_NEWS,
            HASH_DETAILS_IMAGE_TILED_TEX_ID,
        ]);
        notify_datamodel_property(&[
            HASH_ROOT_FAPPAGES,
            HASH_FIELD_NEWS,
            HASH_DETAILS_AUTHOR_TILED_TEX_ID,
        ]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexy_model_name_and_booking_text_are_localized() {
        let ad = FAPPAGES_ADS
            .iter()
            .find(|ad| ad.model_key == 0xEF81_C48F_4BD4_0ADD)
            .unwrap();
        assert_eq!(ad.display_name, "Lexy Campbell");
        assert_eq!(ad.display_name_cstr.to_str().unwrap(), ad.display_name);
        assert_eq!(
            crate::vise::i18n::translate_for("zh-CN", ad.display_name),
            "莱西·坎贝尔"
        );
        assert_eq!(
            crate::vise::i18n::translate_for("zh-CN", ad.chat_resp_cstr.to_str().unwrap()),
            "预约莱西·坎贝尔（$250）——见面吧！"
        );
    }

    #[test]
    fn news_text_overrides_are_installed_and_cleared() {
        let mut state = NewsOverrides::new();
        let mut installed = Vec::new();
        assert!(state.activate(
            0,
            [c"Banner", c"Breadcrumb"],
            |hash, text| {
                installed.push((hash, text.to_owned()));
                Ok(())
            },
            |_| panic!("successful activation must not clear"),
        ));
        assert_eq!(
            installed,
            vec![
                (STOCK_LABEL_BREAKING_NEWS, c"Banner".to_owned()),
                (STOCK_LABEL_CAF_GOBACK, c"Breadcrumb".to_owned()),
            ]
        );
        let mut cleared = Vec::new();
        assert!(state.clear(1, |hash| {
            cleared.push(hash);
            Ok(())
        }));
        assert_eq!(cleared, NEWS_LABELS);
        assert_eq!(state.active, [false, false]);
    }

    #[test]
    fn partial_news_override_failure_retries_cleanup_before_reopening() {
        let mut state = NewsOverrides::new();
        assert!(!state.activate(
            100,
            [c"Banner", c"Breadcrumb"],
            |hash, _| if hash == STOCK_LABEL_CAF_GOBACK {
                Err(7)
            } else {
                Ok(())
            },
            |_| Err(7),
        ));
        assert_eq!(state.active, [true, false]);
        assert!(!state.clear(2_099, |_| panic!("retried too early")));
        assert!(state.clear(2_100, |hash| {
            assert_eq!(hash, STOCK_LABEL_BREAKING_NEWS);
            Ok(())
        }));
        assert!(state.activate(2_100, [c"Banner", c"Breadcrumb"], |_, _| Ok(()), |_| Ok(())));
    }

    #[test]
    fn details_initialize_before_picture_and_resolve_badges_afterwards() {
        assert_eq!(
            crate::ui::vise_bridge::phone_app_picture_key(
                crate::ui::vise_bridge::PhoneApp::Fappages
            ),
            None
        );
        load_ad_into_details(0);
        assert_eq!(
            unsafe { (*ROOT_DATA.get()).news.details_author_tiled_tex_id },
            0
        );
        assert_eq!(ad_badge_key(0, Some(123)), 123);
        assert_eq!(ad_badge_key(456, None), 456);
        assert_eq!(ad_badge_key(456, Some(123)), 456);
    }

    #[test]
    fn lucia_listing_defaults_offline() {
        assert_eq!(
            LUCIA_LISTING_TIER.load(Ordering::Acquire),
            LuciaListingTier::Paused as u8
        );
        assert_eq!(LuciaListingTier::from_u8(255), LuciaListingTier::Paused);
        assert_eq!(
            FAPPAGES_LUCIA_CLIENT_ADS[0].headline_cstr,
            c"YOUR AD IS PAUSED — LUCIA'S INCALL LISTING (OFFLINE)"
        );
    }

    #[test]
    fn chinese_ads_and_messages_are_translated() {
        assert_eq!(
            crate::vise::i18n::translate_for("zh-CN", "Fappages"),
            "约啪"
        );
        for ad in FAPPAGES_ADS
            .iter()
            .chain(FAPPAGES_MALE_ADS.iter())
            .chain(FAPPAGES_LUCIA_CLIENT_ADS.iter())
        {
            let body = ad.body_cstr.to_str().unwrap();
            let translated_body = crate::vise::i18n::translate_for("zh-CN", body);
            for text in [body, translated_body] {
                assert!(
                    !text.contains("INPUT_CELLPHONE_SELECT"),
                    "{}",
                    ad.display_name
                );
                assert!(!text.contains(" / Enter"), "{}", ad.display_name);
            }
            assert_ne!(
                crate::vise::i18n::translate_for("zh-CN", ad.display_name),
                ad.display_name,
                "untranslated display name for {}",
                ad.display_name
            );
            for text in [
                ad.headline_cstr,
                ad.subtitle_cstr,
                ad.body_cstr,
                ad.chat_opening_cstr,
                ad.chat_resp_cstr,
                ad.chat_reply_crib_cstr,
                ad.chat_reply_club_cstr,
            ] {
                let english = text.to_str().unwrap();
                if english.is_empty() {
                    continue;
                }
                assert_ne!(
                    crate::vise::i18n::translate_for("zh-CN", english),
                    english,
                    "{}",
                    ad.display_name
                );
            }
        }
        assert_eq!(
            crate::vise::i18n::translate_for(
                "zh-CN",
                "SPONSORED  |  TOP AD  |  FAPPAGES VICE CITY"
            ),
            "赞助广告  |  头条广告  |  约啪 罪恶城"
        );
        assert_eq!(
            crate::vise::i18n::translate_for(
                "zh-CN",
                "MY LISTING  |  PAYING CLIENT REQUESTS  |  FAPPAGES"
            ),
            "我的刊登  |  付费客户请求  |  约啪"
        );
        assert_eq!(
            crate::vise::i18n::translate_for("zh-CN", "Fappages > Vice City > Escorts"),
            "约啪 > 罪恶城 > 陪伴"
        );
        assert_eq!(
            crate::vise::i18n::translate_for("zh-CN", "Fappages > Vice City > Men"),
            "约啪 > 罪恶城 > 男士"
        );
        assert_eq!(
            crate::vise::i18n::translate_for("zh-CN", "Fappages > My Listing > Clients"),
            "约啪 > 我的刊登 > 客户"
        );
        assert_eq!(
            crate::vise::i18n::translate_for("zh-CN", "FAPPAGES CLIENT REQUEST"),
            "约啪客户请求"
        );
        assert_eq!(
            crate::vise::i18n::translate_owned_for(
                "zh-CN",
                "Mateo wants a Private Pole Show at your apartment (+$400). Open Fappages on your phone to accept!"
            ),
            "马特奥想在你的公寓预约私人钢管舞表演（+$400）。打开手机上的约啪即可接受！"
        );
        assert_ne!(
            crate::vise::i18n::translate_owned_for("zh-CN", "Manage My Escort Listing"),
            "Manage My Escort Listing"
        );
        assert_ne!(
            crate::vise::i18n::translate_owned_for("zh-CN", "Accept Mateo (+$250)"),
            "Accept Mateo (+$250)"
        );
        for source in [
            "YOUR AD IS LIVE — LUCIA'S VIP INCALL LISTING ($400-$750)",
            "ONLINE (VIP RATES)  |  High-Roller Clients  |  Manage Listing",
            "YOUR AD IS PAUSED — LUCIA'S INCALL LISTING (OFFLINE)",
            "PAUSED  |  Incoming Alerts Off  |  Manage Listing",
        ] {
            assert_ne!(
                crate::vise::i18n::translate_for("zh-CN", source),
                source,
                "untranslated listing label: {source}"
            );
        }

        let vip_headline = "Mateo — Private Pole Show (+$400 VIP + TIPS)";
        assert_ne!(
            crate::vise::i18n::translate_owned_for("zh-CN", vip_headline),
            vip_headline
        );
        let vip_subtitle = "VIP Request: Private Pole Show  |  Pays +$400 Cash  |  Ready Now";
        assert_ne!(
            crate::vise::i18n::translate_owned_for("zh-CN", vip_subtitle),
            vip_subtitle
        );
        for extra in [
            " plus live 3D cash tips at your pole (and +$250 if upgraded to full VIP)",
            " (plus +$250 if upgraded to a full VIP session)",
            " straight into your wallet on completion",
        ] {
            let vip_body = format!(
                "~g~[ACCEPT VIP CLIENT — EARN +$400] Use the action prompt to reply on WhatUp!~s~~n~~n~~b~VIP HIGH-ROLLER REQUEST >> Private Pole Show~s~~n~~n~Mateo saw your VIP Fappages listing and is ready to come over to your apartment right now for a Private Pole Show — paying ~g~+$400 cash~s~{extra}."
            );
            assert_ne!(
                crate::vise::i18n::translate_owned_for("zh-CN", &vip_body),
                vip_body,
                "untranslated VIP body suffix: {extra}"
            );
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
    fn datamodel_and_transition_hashes_match_verified_game_strings() {
        assert_eq!(HASH_UI_NEWS_APP, joaat_cs("UiNewsApp"));
        assert_eq!(
            HASH_ITEM_SOURCE_ARTICLES_LIST,
            joaat_cs("_itemSourceArticlesList")
        );
        assert_eq!(HASH_DETAILS_HEADER_TEXT, joaat_cs("_detailsViewHeaderText"));
        assert_eq!(
            HASH_DETAILS_IMAGE_TILED_TEX_ID,
            joaat_cs("_detailsViewImageTiledTextureId")
        );
        assert_eq!(HASH_DETAILS_AUTHOR_NAME, joaat_cs("_detailsViewAuthorName"));
        assert_eq!(HASH_DETAILS_BODY_TEXT, joaat_cs("_detailsViewBodyText"));
        assert_eq!(HASH_ROOT_FAPPAGES, joaat_cs("FappagesRoot"));
        assert_eq!(HASH_FIELD_NEWS, joaat_cs("_news"));
        assert_eq!(HASH_TPL_BREAKING_NEWS_CI, joaat_ci("BreakingNews"));
        assert_eq!(HASH_TPL_STANDARD_CI, joaat_ci("Standard"));
        assert_eq!(STOCK_LABEL_BREAKING_NEWS, joaat_ci("BREAKING_NEWS"));
        assert_eq!(STOCK_LABEL_CAF_GOBACK, joaat_ci("CAF_GOBACK"));
        assert_eq!(TRANS_TO_APP_NEWS, joaat_ci("to_app_news"));
        assert_eq!(TRANS_TO_NEWS_ARTICLE, joaat_ci("to_news_article_screen"));
        assert_eq!(TRANS_ARTICLE_BACK, joaat_ci("back"));
        assert_eq!(TRANS_EXIT_APP, joaat_ci("exit_app"));
        for i in 0..AD_COUNT {
            assert_eq!(HASH_FIELD_ADS[i], joaat_cs(&format!("_ad{i}")));
        }
    }

    #[test]
    fn all_ten_ads_have_nonzero_models_portraits_and_skin_tone_genitals() {
        assert_eq!(FAPPAGES_ADS.len(), AD_COUNT);
        for (i, ad) in FAPPAGES_ADS.iter().enumerate() {
            assert_ne!(ad.model_key, 0, "ad {i} missing model_key");
            assert_ne!(ad.portrait_tex_id, 0, "ad {i} missing portrait");
            assert_ne!(ad.nude_profile.nipples, 0, "ad {i} missing nipples");
            assert_ne!(ad.nude_profile.genitals, 0, "ad {i} missing genitals");
            assert!(
                !ad.nude_profile.is_mandy,
                "ad {i} should not be flagged is_mandy"
            );
            let spec = ad.to_companion_spec(i);
            assert!(!spec.requires_pipework);
            assert!(!spec.is_mandy_bootycall);
        }
        assert_eq!(FAPPAGES_MALE_ADS.len(), AD_COUNT);
        for (i, ad) in FAPPAGES_MALE_ADS.iter().enumerate() {
            assert_ne!(ad.model_key, 0, "male ad {i} missing model_key");
            assert_ne!(ad.portrait_tex_id, 0, "male ad {i} missing portrait");
            assert!(ad.rate_usd >= 150, "male ad {i} missing rate_usd");
            let prof = FAPPAGES_MALE_NUDE_PROFILES[i];
            assert!(
                !prof.is_jason && prof.genitals != 0,
                "male ad {i} missing male genital profile"
            );
        }
        // Every Lucia paying client (Rows 1..9) must use a live-verified `mr1` model key.
        const VERIFIED_CLIENT_MODELS: &[u64] = &[
            0x7138_15A9_15DB_4A0A, // a_m_x_aa_local_swim_mixed_high_00
            0x4554_DD75_44D4_916D, // a_m_x_aa_activewear_sport_mixed_mid_00
            0x7412_52EF_7531_1613, // cs_hotel_playboy
            0x6711_F5AB_D530_E273, // a_m_x_aa_tourist_swim_mixed_high_00
            0xFC9A_0835_7559_795F, // cs_giorgio_gallo
            0x8137_9303_F4EC_ADD1, // cs_omar_dawoud
            0xBB81_32D8_0F85_861B, // cs_dj_tipdollaz
            0x91D8_F38C_8213_4E06, // a_m_x_aa_tourist_nightlife_mixed_mid_00
        ];
        assert_eq!(FAPPAGES_LUCIA_CLIENT_ADS.len(), AD_COUNT);
        for (i, ad) in FAPPAGES_LUCIA_CLIENT_ADS.iter().enumerate().skip(1) {
            assert!(
                VERIFIED_CLIENT_MODELS.contains(&ad.model_key),
                "client '{}' (#{i}) uses unverified model_key {:#018x}",
                ad.display_name,
                ad.model_key
            );
            assert_ne!(
                ad.portrait_tex_id, 0,
                "client '{}' missing portrait",
                ad.display_name
            );
        }
    }

    #[test]
    fn ad_uid_roundtrips_cleanly() {
        for i in 0..AD_COUNT {
            assert_eq!(ad_index_from_uid(FAPPAGES_AD_ID_BASE + i as u32), Some(i));
        }
        assert_eq!(
            ad_index_from_uid(FAPPAGES_AD_ID_BASE + AD_COUNT as u32),
            None
        );
        assert_eq!(ad_index_from_uid(0), None);
    }

    #[test]
    fn feed_exit_never_reopens_focused_ad_when_hotkey_sends_item_selected() {
        // the game's Back hotkey sends `EV_TYPE_ITEM_SELECTED` with `hash_param == EXIT`: MUST exit, NEVER open!
        assert_eq!(
            classify_feed_event(EV_TYPE_ITEM_SELECTED, EV_EXIT_CI, 8),
            FeedAction::ExitFeed
        );
        assert_eq!(
            classify_feed_event(EV_TYPE_ITEM_SELECTED, EV_EXIT_CS, 8),
            FeedAction::ExitFeed
        );
        assert_eq!(
            classify_feed_event(0x4A86_5EDE, EV_EXIT_CI, 3),
            FeedAction::ExitFeed
        );
        // Selecting an ad via ACCEPT or direct item select opens that ad cleanly
        assert_eq!(
            classify_feed_event(0x4A86_5EDE, EV_ACCEPT_CI, 2),
            FeedAction::OpenAd(2)
        );
        assert_eq!(
            classify_feed_event(EV_TYPE_ITEM_SELECTED, FAPPAGES_AD_ID_BASE + 5, 2),
            FeedAction::OpenAd(5)
        );
        // Focusing an ad updates focused index
        assert_eq!(
            classify_feed_event(EV_TYPE_ITEM_FOCUSED, FAPPAGES_AD_ID_BASE + 7, 0),
            FeedAction::FocusAd(7)
        );
    }

    #[test]
    fn rate_list_opens_preview_selects_tiers_and_back_cancels() {
        assert_eq!(
            classify_rate_event(EV_TYPE_ITEM_SELECTED, RATE_ID_BASE, 2),
            FeedAction::OpenAd(0)
        );
        assert_eq!(rate_action_tier(3), None);
        for (i, tier) in [
            LuciaListingTier::Standard,
            LuciaListingTier::VipHighRoller,
            LuciaListingTier::Paused,
        ]
        .into_iter()
        .enumerate()
        {
            let row = i + 1;
            assert_eq!(
                classify_rate_event(EV_TYPE_ITEM_FOCUSED, RATE_ID_BASE + row as u32, 0),
                FeedAction::FocusAd(row)
            );
            assert_eq!(
                classify_rate_event(EV_TYPE_ITEM_SELECTED, RATE_ID_BASE + row as u32, 0),
                FeedAction::OpenAd(row)
            );
            assert_eq!(
                classify_rate_event(EV_ACCEPT_CI, 0, row),
                FeedAction::OpenAd(row)
            );
            assert_eq!(rate_action_tier(3 + row as u8), Some(tier));
        }
        assert_eq!(
            classify_rate_event(EV_TYPE_ITEM_SELECTED, EV_EXIT_CI, 2),
            FeedAction::ExitFeed
        );
        assert_eq!(rate_action_tier(2), None);
        assert_eq!(
            classify_rate_event(EV_TYPE_ITEM_SELECTED, RATE_ID_BASE + 4, 0),
            FeedAction::Ignore
        );
        assert_eq!(
            classify_rate_event(EV_TYPE_ITEM_SELECTED, FAPPAGES_AD_ID_BASE, 0),
            FeedAction::Ignore
        );
        assert_eq!(
            classify_rate_event(EV_ACCEPT_CI, 0, RATE_COUNT),
            FeedAction::Ignore
        );
    }

    #[test]
    fn rate_labels_are_compact_and_localized() {
        for label in [
            "Ad preview",
            "Standard",
            "VIP",
            "Pause",
            "Offline",
            "Active: Standard",
            "Active: VIP",
            "Currently paused",
        ] {
            let translated = crate::vise::i18n::translate_for("zh-CN", label);
            assert!(translated.chars().count() <= 8, "{label}: {translated}");
            if label != "VIP" {
                assert_ne!(translated, label, "{label} is not translated");
            }
        }
    }
}
