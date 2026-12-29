//! Native in-game Smartphone Integration for date conversations (`app_text_messenger`).
//!
//! Zero savegame mutation, zero GC script heap mutation, zero fake UI fallbacks:
//! - Gates Mandy's phone availability strictly at the runtime UI layer on:
//!   1. `uiUnlockEvaluatorMission::Evaluate(0, 0xC851_3199)` (`com_kbos_neighb` / Pipework completed)
//!   2. Local player is Jason (`is_jason_ped`)
//!   3. Free-roam only (`!is_on_mission()`, `[CProgressionMgr + 0x78] == 0`)
//! - Registers real Rockstar `rage::parStructure` + `CParDataModelNode` roots once on the game's UI thread
//!   (`IntimacyMandyContact`, `IntimacyMandyConv`, `IntimacyMandyMsg0..3`, `IntimacyMandyBody0..3`,
//!   `IntimacyMandyResp0`) via `parStructure::RegisterStatic` (`0x140C884B0`), `CreateParDataModelNode`
//!   (`0x1414E7310`), `CParDataModelNode::Bind` (`0x141B18240`), and `UIDataModelMgr::RegisterRoot` (`0x141B18260`).
//! - Injects custom conversations natively into `UiTextMessengerApp._conversationsDataList`
//!   by detouring `rage::fwuiUIItemCreatorConversion::OnFullRefresh` (`0x14100C570`) and appending at the
//!   end of the container via `CreateAndInsertUIItem` (`0x141998390`) — preserving all vanilla contact and
//!   conversation indices 100% intact.
//! - Intercepts `UIScriptEventMgr::PushEvent` (`0x141B96760`) on channel `CELLPHONE` strictly for Mandy's
//!   unique `_objectId` (`0x4D41_4E44`) and native selectable WhatUp! `Response` bubble `_uId` (`0x4D41_5231`),
//!   playing the game's authentic `Text_Alert` chime (`Phone_SoundSet_Default`) via `PlaySoundFrontend` (`0x1443DD870`).

use std::cell::{Cell, UnsafeCell};
use std::ffi::{CStr, CString};
use std::sync::atomic::{
    AtomicBool, AtomicI32, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering,
};
use std::sync::{Mutex, OnceLock};

use crate::people::undress::{FemaleNudeProfile, MaleNudeProfile};
use crate::runtime::rva::{
    JASON_MODEL_KEY, LUCIA_MODEL_KEY, RVA_CREATE_PAR_DATAMODEL_NODE, RVA_HASH64_NS,
    RVA_PAR_ATTR_BINDING_RW, RVA_PAR_ATTR_BINDING_RW_VTABLE, RVA_PAR_DATAMODEL_BIND,
    RVA_PAR_MANAGER_PTR, RVA_PAR_REGISTER_STATIC, RVA_UI_DATAMODEL_BUILD_PATH,
    RVA_UI_DATAMODEL_MGR_PTR, RVA_UI_DATAMODEL_NOTIFY_PROP, RVA_UI_DATAMODEL_REGISTER_ROOT,
    RVA_UI_GET_CONTAINER_IFACE_ID, RVA_UI_ITEM_CREATOR_CLEAR_ITEMS,
    RVA_UI_ITEM_CREATOR_CREATE_ITEM, RVA_UI_PATH_DATA_CONTEXT_VTABLE, base, is_cellphone_active,
    is_jason_ped, is_lucia_ped, is_on_mission, is_ped_live, is_pipework_completed, is_valid_ptr,
    local_player_ped, play_text_alert_sound, rd, request_cellphone_transition,
};
use crate::util::math::Vec3;

pub static ORIG_UI_ITEM_CREATOR_FULL_REFRESH: AtomicUsize = AtomicUsize::new(0);
pub static ORIG_UI_ITEM_CREATOR_COLL_CHANGED: AtomicUsize = AtomicUsize::new(0);
pub static ORIG_UI_OBJ_TEMPLATE_FULL_REFRESH: AtomicUsize = AtomicUsize::new(0);
pub static ORIG_UI_DATAMODEL_PATH_CANONICALIZE: AtomicUsize = AtomicUsize::new(0);
pub static ORIG_UI_SCRIPT_EVENT_PUSH: AtomicUsize = AtomicUsize::new(0);

// --- Stock game hashes verified directly from `data.rpf` (`7586dd004de05e68.rpf` & `american.rpf`) ---
/// Stock localized string `"Mandy"` in `american.rpf`.
pub const HASH_LABEL_MANDY: u32 = 0x2CF6_1041;

/// DataModel root & property CS-JOAAT hashes.
const HASH_UI_CONTACTS_APP: u32 = 0xC863_AC9E; // CS_JOAAT("UiContactsApp")
const HASH_CONTACTS_DATA_LIST: u32 = 0x08E2_EDBA; // CS_JOAAT("_contactsDataList")
const HASH_UI_HOMESCREEN_APP: u32 = 0x5AF9_E133;
const HASH_HOMESCREEN_DYNAMIC_APP_LIST: u32 = 0x5BB4_C195;

const HASH_UI_TEXT_MESSENGER_APP: u32 = 0xFACE_6FBE; // CS_JOAAT("UiTextMessengerApp")
const HASH_CONVERSATIONS_DATA_LIST: u32 = 0xB00A_3B5E; // CS_JOAAT("_conversationsDataList")
const HASH_CONVERSATION_VIEW_DATA_LIST: u32 = 0x6914_D740; // CS_JOAAT("_conversationViewDataList")
const HASH_CONVERSATION_VIEW_IS_TYPING: u32 = 0x3C91_65CC; // CS_JOAAT("_conversationViewIsTyping")
const HASH_GROUP_MEMBER_COUNT: u32 = 0x7CEC_D7BD; // CS_JOAAT("_groupMemberCount")
const HASH_ACCEPT_PROMPT_LABEL: u32 = 0x4F42_49EF; // CS_JOAAT("_acceptPromptLabel")
const HASH_ACCEPT_PROMPT_VISIBILITY: u32 = 0x1488_AF49; // CS_JOAAT("_acceptPromptVisibility")
const HASH_BACK_PROMPT_LABEL: u32 = 0xC8B7_F3BE; // CS_JOAAT("_backPromptLabel")
const HASH_ENABLE_INPUTS: u32 = 0x7199_36F2; // CS_JOAAT("_enableInputs")
const HASH_MEDIA_MODAL_TILED_TEXTURE_ID: u32 = 0x5A43_B670;
const HASH_MEDIA_MODAL_PORTRAIT_TILED_TEXTURE_ID: u32 = 0x89B6_4AD7;
const HASH_MEDIA_MODAL_LANDSCAPE_TILED_TEXTURE_ID: u32 = 0xF91C_755D;
const HASH_MEDIA_MODAL_TEXTURE_DICTIONARY: u32 = 0xB081_24C3;
const HASH_MEDIA_MODAL_TEXTURE: u32 = 0x8730_B2CC;
const HASH_IS_MEDIA_VIDEO: u32 = 0xBB7B_B224;
const HASH_NEXT_IMAGE_PROMPT_VISIBLE: u32 = 0xF6E2_AA85;
const HASH_MEDIA_MODAL_BACK_BUTTON_VISIBLE: u32 = 0xB9DA_5A95;

// Item DataModel member CS-JOAAT hashes
const HASH_OBJECT_ID: u32 = 0x3F76_48D4; // CS_JOAAT("_objectId")
const HASH_CONTACT_NAME_LABEL: u32 = 0x5067_F600; // CS_JOAAT("_contactNameLabel")
const HASH_CONTACT_ICON_TEX_ID: u32 = 0x4EE4_707D; // CS_JOAAT("_contactIconTiledTextureId")
const HASH_NEW_CONTACT_VISIBLE: u32 = 0x7AAB_EA23; // CS_JOAAT("_newContactVisible")

const HASH_HAS_UNREAD_MESSAGES: u32 = 0x03E5_94BD; // CS_JOAAT("_hasUnreadMessages")
const HASH_ICON_TILED_TEX_ID: u32 = 0xF104_43C6; // CS_JOAAT("_iconTiledTextureId")
const HASH_HEADER_LABEL: u32 = 0x93F1_7AA6; // CS_JOAAT("_headerLabel")
const HASH_HEADER_RAW_TEXT: u32 = 0x9CA0_BD54; // CS_JOAAT("_headerRawText")
const HASH_BODY_LABEL: u32 = 0x918E_6D3E; // CS_JOAAT("_bodyLabel")
const HASH_BODY_RAW_TEXT: u32 = 0x839A_6092; // CS_JOAAT("_bodyRawText")
const HASH_SHOW_APP_ICON: u32 = 0xBC54_19D1; // CS_JOAAT("_showAppIcon")

const HASH_UID: u32 = 0x3E73_8A0D; // CS_JOAAT("_uId")
const HASH_SHOW_SENDER: u32 = 0xCBA6_3599; // CS_JOAAT("_showSender")
const HASH_SENDER_NAME: u32 = 0xA433_09D0; // CS_JOAAT("_senderName")
const HASH_SENDER_COLOR_INDEX: u32 = 0x3E0C_FD89; // CS_JOAAT("_senderColorIndex")
const HASH_SENDER_TILED_TEX_ID: u32 = 0xF7E4_7244; // CS_JOAAT("_senderTiledTextureId")
const HASH_IS_END_OF_BLOCK: u32 = 0x989B_F6BF; // CS_JOAAT("_isEndOfBlock")
const HASH_DYNAMIC_CONTENT_LIST: u32 = 0xD405_7215; // CS_JOAAT("_dynamicContentList")

const HASH_PRIMARY_TEXT: u32 = 0x99D9_E34E; // CS_JOAAT("_primaryText")
const HASH_PRIMARY_RAW_TEXT: u32 = 0xD356_E051; // CS_JOAAT("_primaryRawText")
const HASH_PRIMARY_TILED_TEXTURE_ID: u32 = 0x00DF_46EB; // CS_JOAAT("_primaryTiledTextureId")
const HASH_PRIMARY_TXD: u32 = 0xC762_890A; // CS_JOAAT("_primaryTxd")
const HASH_PRIMARY_TXN: u32 = 0x9048_1AD2; // CS_JOAAT("_primaryTxn")

const HASH_RESPONSE_TEXT: u32 = 0x4A99_0DEB; // CS_JOAAT("_responseText")
const HASH_RESPONSE_RAW_TEXT: u32 = 0x958B_F39F; // CS_JOAAT("_responseRawText")

// DataTemplate lookup keys (checked both CS & CI against live `DataTemplates` SwissTable)
const HASH_TPL_INCOMING_CS: u32 = 0xA51F_28D6; // CS_JOAAT("IncomingMessage")
const HASH_TPL_INCOMING_CI: u32 = 0xAF22_8F9C; // CI_JOAAT("IncomingMessage")
const HASH_TPL_OUTGOING_CS: u32 = 0x6851_355F; // CS_JOAAT("OutgoingMessage")
const HASH_TPL_OUTGOING_CI: u32 = 0x0CB3_592C; // CI_JOAAT("OutgoingMessage")
const HASH_TPL_RESPONSE_CS: u32 = 0x3186_3B16; // CS_JOAAT("Response")
const HASH_TPL_RESPONSE_CI: u32 = 0x1219_DB73; // CI_JOAAT("Response")
const HASH_TPL_BODYTEXT_CS: u32 = 0xEE5C_C3BD; // CS_JOAAT("BodyText")
const HASH_TPL_BODYTEXT_CI: u32 = 0xB4B8_174D; // CI_JOAAT("BodyText")
const HASH_TPL_CARD_IMAGE_LARGE_CS: u32 = 0x47CD_726B; // CS_JOAAT("Card_Image_Large")
const HASH_TPL_CARD_IMAGE_LARGE_CI: u32 = 0x3F7C_8B46; // CI_JOAAT("Card_Image_Large")

// Our single registered parent DataModel root (`IntimacyMandyRoot`) + embedded `PAR_TYPE_STRUCT` field hashes.
// Wrapping every item struct as a `PAR_TYPE_STRUCT` child gives each item a 2-element path `[IntimacyMandyRoot, _field]`
// that resolves to `CParDataModelProperty` (`vtable 0x1461AB1B0`), whose `vtable[+0x98]` (`GetBindingAccess`) returns
// `4` (`READ_WRITE`) from `RVA_PAR_ATTR_BINDING_RW` — whereas a 1-element root `CParDataModelNode + 0x20` hardcodes
// `vtable[+0x98] = 1` (`0x140426320`) and is rejected by `CanLinkProperties` (`0x1422F4600`) for `ObjectDataTemplateConversion`!
const HASH_ROOT_MANDY: u32 = 0x8BDF_708D; // CS_JOAAT("IntimacyMandyRoot")
const HASH_STRUCT_MANDY_CONTACT: u32 = 0xE8D0_F8F0; // CS_JOAAT("IntimacyMandyContact")
const HASH_STRUCT_MANDY_CONV: u32 = 0xD5E4_11C8; // CS_JOAAT("IntimacyMandyConv")
const HASH_STRUCT_MANDY_CHAT: u32 = 0x309E_B483; // CS_JOAAT("IntimacyMandyChat")
const HASH_STRUCT_MANDY_RESP: u32 = 0x0721_90A7; // CS_JOAAT("IntimacyMandyResp0")
const HASH_STRUCT_MANDY_IMAGE: u32 = joaat_cs_const("IntimacyMandyImage");
const HASH_STRUCT_MANDY_MEDIA: u32 = joaat_cs_const("IntimacyMandyMedia");

const HASH_FIELD_CONTACT: u32 = 0x494A_A4D4; // CS_JOAAT("_contact")
const HASH_FIELD_CONV: u32 = 0x1F11_670F; // CS_JOAAT("_conv")
const HASH_FIELD_CHAT: u32 = 0x421E_53A6; // CS_JOAAT("_chat")
const HASH_FIELD_MSGS: [u32; 4] = [
    0x151E_4021, // CS_JOAAT("_msg0")
    0xC712_240A, // CS_JOAAT("_msg1")
    0xB9D0_0986, // CS_JOAAT("_msg2")
    0xEBA5_ED31, // CS_JOAAT("_msg3")
];
const HASH_FIELD_BODIES: [u32; 4] = [
    0x168F_02A8, // CS_JOAAT("_body0")
    0xEAA9_AAE2, // CS_JOAAT("_body1")
    0x39C6_C917, // CS_JOAAT("_body2")
    0x1435_FDFA, // CS_JOAAT("_body3")
];
const HASH_FIELD_RESP0: u32 = 0x0D3A_0CD6; // CS_JOAAT("_resp0")
const HASH_FIELD_RESP1: u32 = 0x16EC_203A; // CS_JOAAT("_resp1")
const HASH_FIELD_IMAGE0: u32 = 0x3E38_736C; // CS_JOAAT("_image0")
const HASH_FIELD_MEDIA: u32 = joaat_cs_const("_media");

const fn joaat_cs_const(s: &str) -> u32 {
    let bytes = s.as_bytes();
    let mut h = 0u32;
    let mut i = 0;
    while i < bytes.len() {
        h = h.wrapping_add(bytes[i] as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
        i += 1;
    }

    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h = h.wrapping_add(h << 15);
    h
}

fn mark_chat_closed() {
    MANDY_CHAT_OPEN.store(false, Ordering::Release);
    crate::ui::phone::pester::release_chat_picture();
}

fn exit_custom_chatroom(reason: &str) -> bool {
    mark_chat_closed();
    MEDIA_MODAL_OPEN.store(false, Ordering::Release);
    PENDING_CHAT_REFRESH.store(false, Ordering::Release);
    PENDING_TRANSITION_HASH.store(0, Ordering::Release);
    PENDING_TRANSITION2_HASH.store(0, Ordering::Release);
    LAST_FOCUSED_OBJ_ID.store(0, Ordering::Release);
    let escort_idx = ACTIVE_ESCORT_IDX.swap(-1, Ordering::AcqRel);
    let invite_sent = APP_CHAT_INVITE_SENT.swap(false, Ordering::AcqRel);
    let destination = chat_return_destination(escort_idx, invite_sent);
    let was_escort = escort_idx >= 0;
    if was_escort {
        reset_escort_chat_transients();
        restore_mandy_chat_identity();
    }
    let from_contacts = ENTERED_CHAT_FROM_CONTACTS.swap(false, Ordering::AcqRel);
    let back_trans = if from_contacts {
        TRANS_TO_APP_CONTACTS
    } else {
        TRANS_TO_TEXT_MESSENGER_MAIN
    };
    let ok = request_cellphone_transition(back_trans);
    match (destination, ok) {
        (ChatReturnDestination::App(app), true) => {
            RETURN_APP_DEADLINE_MS.store(crate::now_ms().saturating_add(6_000), Ordering::Release);
            RETURN_APP_NEXT_ATTEMPT_MS.store(0, Ordering::Release);
            queue_deferred_transition(TRANS_EXIT_APP, 0, DEFERRED_TRANSITION_STEP_MS);
            PENDING_RETURN_APP.store(app as u8 + 1, Ordering::Release);
            tracing::info!("intimacy/phone: returning from WhatUp! to {app:?} via phone home");
        }
        (ChatReturnDestination::Home, true) => {
            PENDING_RETURN_APP.store(0, Ordering::Release);
            queue_deferred_transition(TRANS_EXIT_APP, 0, DEFERRED_TRANSITION_STEP_MS);
            tracing::info!("intimacy/phone: returning from WhatUp! to phone home after invitation");
        }
        (ChatReturnDestination::App(app), false) => {
            tracing::warn!("intimacy/phone: cannot leave WhatUp! to return to {app:?}");
            crate::people::undress::request_toast(
                "WhatUp!",
                "Unable to return to the app. Please reopen it.",
                4.0,
            );
        }
        (ChatReturnDestination::Home, false) => {
            tracing::warn!("intimacy/phone: cannot leave WhatUp! to return to phone home");
            crate::people::undress::request_toast(
                "WhatUp!",
                "Unable to return to phone home. Please try again.",
                4.0,
            );
        }
        (ChatReturnDestination::Original, _) => {}
    }
    tracing::info!(
        "intimacy/phone: exited WhatUp! chatroom ({reason}, was_escort={was_escort}, invite_sent={invite_sent}, destination={destination:?}) -> {back_trans:#010x} (from_contacts={from_contacts}, ok={ok})"
    );
    ok
}

pub const STORY_MALE_COUNT: usize = 6;
const HASH_FIELD_STORY_CONVS: [u32; STORY_MALE_COUNT] = [
    joaat_cs_const("_storyConv0"),
    joaat_cs_const("_storyConv1"),
    joaat_cs_const("_storyConv2"),
    joaat_cs_const("_storyConv3"),
    joaat_cs_const("_storyConv4"),
    joaat_cs_const("_storyConv5"),
];
const HASH_FIELD_JASON_LUCIA_CONTACT: u32 = joaat_cs_const("_jasonLuciaContact");
const HASH_FIELD_JASON_LUCIA_CONV: u32 = joaat_cs_const("_jasonLuciaConv");

// Unique `_objectId` / `_uId` identifiers (never collide with stock game hashes)
pub const MANDY_OBJ_ID: u32 = 0x4D41_4E44; // "MAND"
pub const JASON_LUCIA_OBJ_ID: u32 = 0x4C55_4341; // "LUCA" (Jason's WhatUp! contact for Lucia)
pub const STORY_MALE_OBJ_ID_BASE: u32 = 0x4C55_4330; // "LUC0" .. "LUC5"
pub const MANDY_RESP_INVITE_UID: u32 = 0x4D41_5231; // "MAR1"
pub const MANDY_RESP_PHOTO_UID: u32 = 0x4D41_5232; // "MAR2"
const MANDY_PHOTO_MSG_UID: u32 = MANDY_MSG_UID_BASE + 3;
const MANDY_MSG_UID_BASE: u32 = 0x4D41_4D30; // "MAM0"

// Disjoint custom label hash range for Lucia's 6 story male contacts & Jason's Lucia contact (`0xBEBE_5500..553F`)
const TXT_STORY_MALE_NAME_BASE: u32 = 0xBEBE_5500; // +0..5
const TXT_STORY_MALE_PREVIEW_BASE: u32 = 0xBEBE_5510; // +0..5
const TXT_JASON_LUCIA_NAME: u32 = 0xBEBE_5520;
const TXT_JASON_LUCIA_PREVIEW: u32 = 0xBEBE_5521;
const TXT_MANDY_NAME: u32 = 0xBEBE_5522;
const TXT_JASON_LUCIA_DATE_NAME: u32 = 0xBEBE_5523;
const TXT_MANDY_DATE_NAME: u32 = 0xBEBE_5524;

fn mandy_name_label(translated_name: Option<&CStr>) -> u32 {
    if translated_name.is_some() {
        TXT_MANDY_NAME
    } else {
        HASH_LABEL_MANDY
    }
}

fn active_mandy_name_label() -> u32 {
    mandy_name_label(crate::vise::i18n::translated_cstr(RAW_NAME_MANDY))
}

// Verified stock `CONTACT_*` avatars in `ttdb_ui.ttpf` (`mm3_64` seed=0):
const TEX_CONTACT_RAUL: u64 = 0x3FC3_CFB1_629F_4537;
const TEX_CONTACT_BOOBIE: u64 = 0xE02F_129F_C333_E4E6;
const TEX_CONTACT_DREQUAN: u64 = 0x4D3B_B9A7_594A_DA64;
const TEX_CONTACT_BRIAN: u64 = 0x52C5_8681_45F2_89AF;
const TEX_CONTACT_DEFAULT: u64 = 0x5463_2661_C874_78B8;
const TEX_CONTACT_JASON_AVATAR: u64 = 0x5D6B_EE33_AE68_1F21;
const TEX_CONTACT_LUCIA_AVATAR: u64 = 0x36EE_9397_EF89_C669;

// Verified Leonida story male pickup coordinates (`common.rpf@132000`):
const POS_RAULS_HOUSEBOAT: Vec3 = Vec3::new(1304.50, -59.50, 2.40);
const POS_BRIANS_BOATWORKS: Vec3 = Vec3::new(-2519.24, -5888.08, 3.70);
const POS_RUSTY_ANCHOR: Vec3 = Vec3::new(-2246.22, -5274.10, 4.10);

#[derive(Clone, Copy)]
pub struct StoryMaleContact {
    pub display_name: &'static str,
    pub display_name_cstr: &'static CStr,
    pub preview_cstr: &'static CStr,
    pub model_key: u64,
    pub avatar_tex_id: u64,
    pub pickup_pos: Vec3,
    pub pickup_area_name: &'static str,
    pub male_nude_profile: MaleNudeProfile,
    pub chat_opening_cstr: &'static CStr,
    pub chat_resp_cstr: &'static CStr,
    pub chat_lucia_msg_cstr: &'static CStr,
    pub chat_reply_crib_cstr: &'static CStr,
    pub chat_reply_spot_cstr: &'static CStr,
}

impl StoryMaleContact {
    pub const fn name_label_hash(&self, idx: usize) -> u32 {
        TXT_STORY_MALE_NAME_BASE + idx as u32
    }

    pub const fn to_companion_spec(
        &self,
        idx: usize,
    ) -> crate::interaction::companion::CompanionSpec {
        crate::interaction::companion::CompanionSpec {
            display_name: self.display_name,
            model_key: self.model_key,
            outfit_id: None,
            prompt_name_hash: self.name_label_hash(idx),
            pickup_pos: self.pickup_pos,
            pickup_area_name: self.pickup_area_name,
            requires_pipework: false,
            is_mandy_bootycall: false,
            rate_usd: 0,
            nude_profile: FemaleNudeProfile::lucia_default(),
            male_nude_profile: Some(self.male_nude_profile),
            is_paying_client: false,
            client_request_kind: None,
        }
    }
}

fn reset_escort_chat_transients() {
    APP_CHAT_INVITE_SENT.store(false, Ordering::Release);
    CHAT_STATE.store(ChatState::ReadyToInvite as u8, Ordering::Release);
    TYPING_DONE_AT_MS.store(0, Ordering::Release);
    TYPING_ESCORT_IDX.store(-1, Ordering::Release);
    PHOTO_ESCORT_IDX.store(-2, Ordering::Release);
    ACTIVE_PHOTO_TEX_ID.store(0, Ordering::Release);
}

fn effective_chat_state(state: ChatState, photo_available: bool, photo_tex_id: u64) -> ChatState {
    if state == ChatState::PhotoReceived && (!photo_available || photo_tex_id == 0) {
        ChatState::ReadyToInvite
    } else {
        state
    }
}

pub const STORY_MALE_CONTACTS: [StoryMaleContact; STORY_MALE_COUNT] = [
    // [0] Raul Bautista (`cs_raul`, `mr1_lat`, 45 outfits)
    StoryMaleContact {
        display_name: "Raul",
        display_name_cstr: c"Raul Bautista",
        preview_cstr: c"No job tonight, Lucia. Come unwind with me.",
        model_key: 0x0520_920F_DF95_1443,
        avatar_tex_id: TEX_CONTACT_RAUL,
        pickup_pos: POS_RAULS_HOUSEBOAT,
        pickup_area_name: "his houseboat on the bay",
        male_nude_profile: MaleNudeProfile::tan_latino(),
        chat_opening_cstr: c"Lucia. Everything's quiet on the bay tonight — text me if you want to forget the score for a while.",
        chat_resp_cstr: c"Come over to my place, Raul.",
        chat_lucia_msg_cstr: c"Forget business tonight — want to come over to my place?",
        chat_reply_crib_cstr: c"Say no more, chica. Heading straight to your place now.",
        chat_reply_spot_cstr: c"Swing by my houseboat on the bay — I'll be out front.",
    },
    // [1] Boobie Ike (`cs_boobie_ike`, `mr1_afr`, 18 outfits, built-in `0x557E_EA34` genitals)
    StoryMaleContact {
        display_name: "Boobie",
        display_name_cstr: c"Boobie Ike",
        preview_cstr: c"VIP room's open whenever you wanna slide through ;)",
        model_key: 0x1AC3_3233_2A7E_7C3F,
        avatar_tex_id: TEX_CONTACT_BOOBIE,
        pickup_pos: crate::ui::phone::fappages::CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "The Jack of Hearts in Crosstown",
        male_nude_profile: MaleNudeProfile::deep_brown(),
        chat_opening_cstr: c"Lucia! Boobie got the club handled tonight — hit me up if you want some real Vice City company.",
        chat_resp_cstr: c"Slide through to my place, Boobie.",
        chat_lucia_msg_cstr: c"Got the night free — wanna come spend it at my place?",
        chat_reply_crib_cstr: c"Say less mama — on my way to your door right now.",
        chat_reply_spot_cstr: c"Pull up outside Jack of Hearts Crosstown — I'll step straight out.",
    },
    // [2] Dre'Quan Priest (`cs_drequan`, `mr1_afr`, 36 outfits)
    StoryMaleContact {
        display_name: "Dre'Quan",
        display_name_cstr: c"Dre'Quan Priest",
        preview_cstr: c"Studio's wrapped — hit me if you're up late.",
        model_key: 0x7BEC_E054_2858_499B,
        avatar_tex_id: TEX_CONTACT_DREQUAN,
        pickup_pos: crate::ui::phone::fappages::CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "The Jack of Hearts in Crosstown",
        male_nude_profile: MaleNudeProfile::deep_brown(),
        chat_opening_cstr: c"Yo Lucia, just wrapped at the studio. If you need a break from the madness, text me.",
        chat_resp_cstr: c"Come hang at my place, Dre'Quan.",
        chat_lucia_msg_cstr: c"Definitely need a break — want to come over to mine?",
        chat_reply_crib_cstr: c"Bet. Heading straight over to your crib now ;)",
        chat_reply_spot_cstr: c"Come scoop me outside Jack of Hearts Crosstown.",
    },
    // [3] Brian Heder (`cs_brian_heder`, `mr1_cau`, 20 outfits)
    StoryMaleContact {
        display_name: "Brian",
        display_name_cstr: c"Brian Heder",
        preview_cstr: c"Keys are quiet tonight. Let's have a drink.",
        model_key: 0xB691_2A80_ED6C_91A8,
        avatar_tex_id: TEX_CONTACT_BRIAN,
        pickup_pos: POS_BRIANS_BOATWORKS,
        pickup_area_name: "Brian's Boatworks in Key Lento",
        male_nude_profile: MaleNudeProfile::caucasian(),
        chat_opening_cstr: c"Hey Lucia. Lori's out of town and the boatyard's locked up — text me if you want some company.",
        chat_resp_cstr: c"Come over to my place, Brian.",
        chat_lucia_msg_cstr: c"Sounds good to me — want to come over to my place?",
        chat_reply_crib_cstr: c"Grabbing a bottle and heading right up to your place.",
        chat_reply_spot_cstr: c"Swing by Brian's Boatworks in Key Lento — I'll be out front.",
    },
    // [4] Cal Hampton (`cs_cal`, `mr1_cau`, 45 outfits)
    StoryMaleContact {
        display_name: "Cal",
        display_name_cstr: c"Cal Hampton",
        preview_cstr: c"Off the scanners for once... wanna hang?",
        model_key: 0x78B2_6FDE_4636_0CD8,
        avatar_tex_id: TEX_CONTACT_DEFAULT,
        pickup_pos: POS_RUSTY_ANCHOR,
        pickup_area_name: "The Rusty Anchor in Key Lento",
        male_nude_profile: MaleNudeProfile::caucasian(),
        chat_opening_cstr: c"Hey Lucia, finally stepped away from the radios. If you're bored, hit me up.",
        chat_resp_cstr: c"Come over to my place, Cal.",
        chat_lucia_msg_cstr: c"I could use the company — wanna come over to my place?",
        chat_reply_crib_cstr: c"Whoa, seriously? I'm already on my way over!",
        chat_reply_spot_cstr: c"I'm outside The Rusty Anchor in Key Lento — pick me up!",
    },
    // [5] Jason Duval (`player_story000_01`, `mr1_cau`, native `0x7D49_E472` genitals)
    StoryMaleContact {
        display_name: "Jason",
        display_name_cstr: c"Jason",
        preview_cstr: c"Miss you already babe. Text me when you're free ;)",
        model_key: JASON_MODEL_KEY,
        avatar_tex_id: TEX_CONTACT_JASON_AVATAR,
        pickup_pos: POS_RUSTY_ANCHOR,
        pickup_area_name: "The Rusty Anchor in Key Lento",
        male_nude_profile: MaleNudeProfile::jason_native(),
        chat_opening_cstr: c"Hey babe, been thinking about you all day. Text me whenever you want me all to yourself ;)",
        chat_resp_cstr: c"Get over here, Jason ;)",
        chat_lucia_msg_cstr: c"Stop talking and get over to my place right now ;)",
        chat_reply_crib_cstr: c"Heading straight to your door right now babe ;)",
        chat_reply_spot_cstr: c"Come pick me up outside The Rusty Anchor — I'm waiting.",
    },
];

#[inline]
fn story_male_index_from_obj_id(obj_id: u32) -> Option<usize> {
    if obj_id >= STORY_MALE_OBJ_ID_BASE && obj_id < STORY_MALE_OBJ_ID_BASE + STORY_MALE_COUNT as u32
    {
        Some((obj_id - STORY_MALE_OBJ_ID_BASE) as usize)
    } else {
        None
    }
}

// `UIScriptEventMgr` channels, engine `ev[0]` event types (`0x142A52A70`), and RBF0 `ev[2]` HashParameters
const CHANNEL_CELLPHONE_CI: u32 = 0xC44A_10D7;
const CHANNEL_CELLPHONE_CS: u32 = 0xF8B7_61CE;

// Verified engine `UIScriptEvent.event_hash` (`ev[0]`) values from `0x142A52A70` & `0x14233A700`:
const EV_TYPE_ITEM_FOCUSED: u32 = 0x9847_50E7;
const EV_TYPE_ITEM_UNFOCUSED: u32 = 0xDA4D_50F6;
const EV_TYPE_ITEM_SELECTED: u32 = 0xB841_988C;
#[cfg(test)]
const EV_TYPE_HOTKEY: u32 = 0x4A86_5EDE;

// Verified RBF0 `ScriptEventOp.HashParameter` (`ev[2]`) values (match both CI & CS variants):
const EV_ACCEPT_CI: u32 = 0x5DAF_DC72;
const EV_ACCEPT_CS: u32 = 0xA67A_ED64;
const EV_OPEN_WHATUP_CI: u32 = 0x8FCC_FF07;
const EV_OPEN_WHATUP_CS: u32 = 0xBC08_B0B4;
const EV_CALL_CI: u32 = 0x6273_D2ED;
const EV_CALL_CS: u32 = 0xE3ED_334C;
const EV_EXIT_CI: u32 = 0x728E_4B44;
const EV_EXIT_CS: u32 = 0xBF6F_79CF;
const EV_TEMP_EXIT_CI: u32 = 0xDE4D_21CB;
const EV_TEMP_EXIT_CS: u32 = 0x15CA_731E;
const EV_LAUNCH_FOCUSED_CI: u32 = 0xE15D_E0A1;
const EV_LAUNCH_FOCUSED_CS: u32 = 0x9C7D_AD63;

// Cellphone UIApp transitions (`data.rpf` `phone_launcher` & `app_text_messenger`)
const TRANS_TO_APP_CONTACTS: u32 = 0x5A77_E648;
const TRANS_TO_APP_TEXT_MESSENGER: u32 = 0xAEBD_6A85;
const TRANS_TO_TEXT_MESSENGER_MAIN: u32 = 0x696A_83F2;
const TRANS_TO_TEXT_MESSENGER_CHATROOM: u32 = 0x8893_0F92;
const TRANS_TO_TEXT_MESSENGER_MEDIA_MODAL: u32 = 0x6052_C20F;
const TRANS_EXIT_APP: u32 = 0xF3D4_D121;
const MAX_DEFERRED_TRANSITION_RETRIES: u8 = 25;
const DEFERRED_TRANSITION_RETRY_MS: u64 = 80;
const DEFERRED_TRANSITION_STEP_MS: u64 = 220;

// Disjoint custom label hashes served via `crate::vise::pause_entries::set_label` (`native_ui.rs` uses `0xBEBE_5000..5004`)
const TXT_PREVIEW_IDLE: u32 = 0xBEBE_5100;
const TXT_PREVIEW_INVITED: u32 = 0xBEBE_5101;
const TXT_MSG_OPENING: u32 = 0xBEBE_5102;
const TXT_RESP_INVITE: u32 = 0xBEBE_5103;
const TXT_MSG_JASON_INVITE: u32 = 0xBEBE_5104;
const TXT_MSG_MANDY_REPLY: u32 = 0xBEBE_5105;
const TXT_MSG_TYPING_STATUS: u32 = 0xBEBE_5106;
const TXT_RESP_INVITE_AGAIN: u32 = 0xBEBE_5107;
const TXT_PREVIEW_FOLLOWUP: u32 = 0xBEBE_5108;
const TXT_MSG_FOLLOWUP: u32 = 0xBEBE_5109;
const TXT_PROMPT_SEND: u32 = 0xBEBE_510A;
const TXT_PROMPT_BACK: u32 = 0xBEBE_510B;
const TXT_RESP_PHOTO: u32 = 0xBEBE_510C;
const TXT_MSG_REQUEST_PHOTO: u32 = 0xBEBE_510D;

// Disjoint dynamic label hashes for Fappages escort WhatUp! booking chat (`0xBEBE_5360..5364`)
const TXT_ESCORT_OPENING: u32 = 0xBEBE_5360;
const TXT_ESCORT_RESP: u32 = 0xBEBE_5361;
const TXT_ESCORT_JASON_MSG: u32 = 0xBEBE_5362;
const TXT_ESCORT_REPLY: u32 = 0xBEBE_5363;
const TXT_ESCORT_RESP_AGAIN: u32 = 0xBEBE_5364;
const RAW_ESCORT_JASON_MSG: &CStr = c"Saw your Fappages ad — I'm ready to book tonight.";
const RAW_ESCORT_RESP_AGAIN: &CStr = c"Book again / head over?";
const RAW_LUCIA_CLIENT_MSG_CRIB: &CStr =
    c"Come on up to my apartment — door's unlocked. Bring cash ;)";
const RAW_LUCIA_CLIENT_MSG_SPOT: &CStr =
    c"Meet me at my Crosstown apartment — I'm heading back now ;)";
const RAW_LUCIA_CLIENT_RESP_AGAIN: &CStr = c"Invite him over again ;)";
const RAW_PESTER_JASON_MSG: &CStr = c"Hey! Saw we matched on Pester — let's link up!";
const RAW_PESTER_RESP_AGAIN: &CStr = c"Still down to hang out?";
const PESTER_CHAT_OFFSET: i32 = 1000;
// Keep the contact identity through the typing delay even after the phone closes
// or the player switches from Strangers back to Pester.
const STRANGERS_CHAT_OFFSET: i32 = 1500;
const RAW_STRANGERS_JASON_MSG: &CStr = c"Hey, good meeting you! Want to hang out again?";
const STORY_MALE_CHAT_OFFSET: i32 = 2000;
const JASON_LUCIA_CHAT_IDX: i32 = 3000;

const RAW_LUCIA_NAME: &CStr = c"Lucia";
const RAW_LUCIA_DATE_NAME: &CStr = c"Lucia (Date)";
const RAW_LUCIA_PREVIEW: &CStr = c"Where you at babe? Come spend some time with me ;)";
const RAW_LUCIA_OPENING: &CStr =
    c"Hey babe ;) Done running around Leonida yet? Text me whenever you want me all to yourself.";
const RAW_LUCIA_RESP: &CStr = c"Get over here, Lucia ;)";
const RAW_LUCIA_JASON_MSG: &CStr =
    c"Drop what you're doing — want to spend some alone time together?";
const RAW_LUCIA_REPLY_CRIB: &CStr = c"Say less babe ;) Heading straight over to you right now!";
const RAW_LUCIA_REPLY_SPOT: &CStr = c"Come scoop me outside The Rusty Anchor — I'll be waiting ;)";

fn jason_lucia_companion_spec() -> crate::interaction::companion::CompanionSpec {
    crate::interaction::companion::CompanionSpec {
        display_name: "Lucia",
        model_key: LUCIA_MODEL_KEY,
        outfit_id: None,
        prompt_name_hash: TXT_JASON_LUCIA_NAME,
        pickup_pos: POS_RUSTY_ANCHOR,
        pickup_area_name: "The Rusty Anchor in Key Lento",
        requires_pipework: false,
        is_mandy_bootycall: false,
        rate_usd: 0,
        nude_profile: FemaleNudeProfile::lucia_default(),
        male_nude_profile: None,
        is_paying_client: false,
        client_request_kind: None,
    }
}

struct ActivePartnerInfo {
    display_name: &'static str,
    name_label_hash: u32,
    portrait_tex_id: u64,
    photo_tex_ids: [u64; 1],
    profile_detail_cstr: Option<&'static CStr>,
    chat_opening_cstr: &'static CStr,
    chat_resp_cstr: &'static CStr,
    chat_jason_cstr: &'static CStr,
    chat_reply_crib_cstr: &'static CStr,
    chat_reply_spot_cstr: &'static CStr,
    chat_resp_again_cstr: &'static CStr,
    companion_spec: crate::interaction::companion::CompanionSpec,
}

static FAPPAGES_CHAT_TEXTS: [OnceLock<(CString, CString)>;
    crate::ui::phone::fappages::AD_COUNT * 12] =
    [const { OnceLock::new() }; crate::ui::phone::fappages::AD_COUNT * 12];

fn fappages_chat_detail(
    headline: &str,
    subtitle: &str,
    body: &str,
    vip_notice: Option<&str>,
) -> String {
    let body = body.split_once("~n~~n~").map_or(body, |(_, body)| body);
    let listing = format!("{headline}~n~{subtitle}~n~~n~{body}");
    match vip_notice {
        Some(notice) => format!("{notice}~n~~n~{listing}"),
        None => listing,
    }
}

fn fappages_chat_texts(idx: usize) -> (&'static CStr, &'static CStr) {
    let ad = &crate::ui::phone::fappages::active_ads()[idx];
    let client_mode = crate::ui::phone::fappages::is_lucia_client_mode_active();
    let vip = client_mode
        && crate::ui::phone::fappages::lucia_listing_tier()
            == crate::ui::phone::fappages::LuciaListingTier::VipHighRoller;
    let mode = if client_mode {
        2
    } else if crate::ui::phone::fappages::is_lucia_mode() {
        1
    } else {
        0
    };
    let language = usize::from(crate::vise::i18n::is_chinese());
    let cache_idx =
        idx + crate::ui::phone::fappages::AD_COUNT * (mode + 3 * (usize::from(vip) + 2 * language));
    let (detail, response) = FAPPAGES_CHAT_TEXTS[cache_idx].get_or_init(|| {
        let body = crate::vise::i18n::translate_cstr(ad.body_cstr).to_string_lossy();
        let headline = crate::vise::i18n::translate_cstr(ad.headline_cstr).to_string_lossy();
        let subtitle = crate::vise::i18n::translate_cstr(ad.subtitle_cstr).to_string_lossy();
        let (detail, response) = if vip {
            let rate = crate::ui::phone::fappages::effective_ad_rate(idx);
            let notice = crate::vise::i18n::translate_owned(&format!(
                "Current VIP payment: ${rate}. The listing below shows standard rates."
            ));
            let response = crate::vise::i18n::translate_owned(&format!(
                "Accept {} (+${rate} VIP) — Come to my apartment",
                ad.display_name
            ));
            (
                fappages_chat_detail(&headline, &subtitle, &body, Some(&notice)),
                response,
            )
        } else {
            (
                fappages_chat_detail(&headline, &subtitle, &body, None),
                crate::vise::i18n::translate_cstr(ad.chat_resp_cstr)
                    .to_string_lossy()
                    .into_owned(),
            )
        };
        (
            CString::new(detail).expect("Fappages detail must not contain NUL bytes"),
            CString::new(response).expect("Fappages response must not contain NUL bytes"),
        )
    });
    (detail.as_c_str(), response.as_c_str())
}

fn active_partner_info(slot_idx: i32) -> Option<ActivePartnerInfo> {
    if slot_idx == JASON_LUCIA_CHAT_IDX {
        return Some(ActivePartnerInfo {
            display_name: "Lucia",
            name_label_hash: TXT_JASON_LUCIA_NAME,
            portrait_tex_id: TEX_CONTACT_LUCIA_AVATAR,
            photo_tex_ids: [0],
            profile_detail_cstr: None,
            chat_opening_cstr: RAW_LUCIA_OPENING,
            chat_resp_cstr: RAW_LUCIA_RESP,
            chat_jason_cstr: RAW_LUCIA_JASON_MSG,
            chat_reply_crib_cstr: RAW_LUCIA_REPLY_CRIB,
            chat_reply_spot_cstr: RAW_LUCIA_REPLY_SPOT,
            chat_resp_again_cstr: RAW_RESP_INVITE_AGAIN,
            companion_spec: jason_lucia_companion_spec(),
        });
    }
    if slot_idx >= STORY_MALE_CHAT_OFFSET
        && ((slot_idx - STORY_MALE_CHAT_OFFSET) as usize) < STORY_MALE_COUNT
    {
        let idx = (slot_idx - STORY_MALE_CHAT_OFFSET) as usize;
        let sm = &STORY_MALE_CONTACTS[idx];
        return Some(ActivePartnerInfo {
            display_name: sm.display_name,
            name_label_hash: sm.name_label_hash(idx),
            portrait_tex_id: sm.avatar_tex_id,
            photo_tex_ids: [0],
            profile_detail_cstr: None,
            chat_opening_cstr: sm.chat_opening_cstr,
            chat_resp_cstr: sm.chat_resp_cstr,
            chat_jason_cstr: sm.chat_lucia_msg_cstr,
            chat_reply_crib_cstr: sm.chat_reply_crib_cstr,
            chat_reply_spot_cstr: sm.chat_reply_spot_cstr,
            chat_resp_again_cstr: RAW_RESP_INVITE_AGAIN,
            companion_spec: sm.to_companion_spec(idx),
        });
    }
    if slot_idx >= 0 && (slot_idx as usize) < crate::ui::phone::fappages::AD_COUNT {
        let idx = slot_idx as usize;
        let ad = &crate::ui::phone::fappages::active_ads()[idx];
        let (detail, response) = fappages_chat_texts(idx);
        let client_mode = crate::ui::phone::fappages::is_lucia_client_mode_active();
        let sent_msg = if client_mode {
            RAW_LUCIA_CLIENT_MSG_CRIB
        } else {
            RAW_ESCORT_JASON_MSG
        };
        let resp_again = if client_mode {
            RAW_LUCIA_CLIENT_RESP_AGAIN
        } else {
            RAW_ESCORT_RESP_AGAIN
        };
        return Some(ActivePartnerInfo {
            display_name: ad.display_name,
            name_label_hash: ad.name_label_hash(idx),
            portrait_tex_id: ad.portrait_tex_id,
            photo_tex_ids: if crate::ui::phone::fappages::is_lucia_mode() {
                [0]
            } else {
                [ad.portrait_tex_id]
            },
            profile_detail_cstr: Some(detail),
            chat_opening_cstr: ad.chat_opening_cstr,
            chat_resp_cstr: response,
            chat_jason_cstr: sent_msg,
            chat_reply_crib_cstr: ad.chat_reply_crib_cstr,
            chat_reply_spot_cstr: ad.chat_reply_club_cstr,
            chat_resp_again_cstr: resp_again,
            companion_spec: crate::ui::phone::fappages::active_ad_to_companion_spec(idx),
        });
    }
    if (PESTER_CHAT_OFFSET..STORY_MALE_CHAT_OFFSET).contains(&slot_idx) {
        let stranger = slot_idx >= STRANGERS_CHAT_OFFSET;
        let (p, idx) = if stranger {
            let slot = (slot_idx - STRANGERS_CHAT_OFFSET) as usize;
            (
                crate::people::strangers::chat_profile(&crate::people::strangers::roster(), slot)?,
                slot,
            )
        } else {
            let idx = (slot_idx - PESTER_CHAT_OFFSET) as usize;
            (
                *crate::ui::phone::pester::standard_profiles().get(idx)?,
                idx,
            )
        };
        let portrait_tex_id =
            crate::ui::phone::pester::picture_key_for(p.portrait_tex_id).unwrap_or(0);
        return Some(ActivePartnerInfo {
            display_name: p.display_name,
            name_label_hash: p.name_label_hash(idx),
            portrait_tex_id,
            photo_tex_ids: if crate::ui::phone::pester::is_lucia_mode() {
                [0]
            } else {
                [portrait_tex_id]
            },
            profile_detail_cstr: Some(p.bio_cstr),
            chat_opening_cstr: p.chat_opening_cstr,
            chat_resp_cstr: p.chat_resp_cstr,
            chat_jason_cstr: if stranger {
                RAW_STRANGERS_JASON_MSG
            } else {
                RAW_PESTER_JASON_MSG
            },
            chat_reply_crib_cstr: p.chat_reply_crib_cstr,
            chat_reply_spot_cstr: p.chat_reply_spot_cstr,
            chat_resp_again_cstr: RAW_PESTER_RESP_AGAIN,
            companion_spec: if stranger {
                p.to_companion_spec(idx)
            } else {
                crate::ui::phone::pester::active_profile_to_companion_spec(idx)
            },
        });
    }
    None
}

fn active_partner_photo_count(slot_idx: i32) -> usize {
    active_partner_info(slot_idx)
        .map(|partner| partner.photo_tex_ids.iter().filter(|&&id| id != 0).count())
        .unwrap_or(0)
}

fn choose_active_partner_photo(slot_idx: i32) -> u64 {
    let count = active_partner_photo_count(slot_idx);
    if count == 0 {
        return 0;
    }
    let index = PHOTO_RANDOM_STATE
        .fetch_add(0x9E37_79B9, Ordering::Relaxed)
        .wrapping_add(crate::now_ms() as u32)
        .wrapping_mul(0x85EB_CA6B)
        % count as u32;
    active_partner_info(slot_idx)
        .and_then(|partner| {
            partner
                .photo_tex_ids
                .iter()
                .filter(|&&id| id != 0)
                .nth(index as usize)
                .copied()
        })
        .unwrap_or(0)
}

fn active_partner_photo_binding(slot_idx: i32, texture_id: u64) -> Option<(u64, u32)> {
    if texture_id == 0
        || !active_partner_info(slot_idx)
            .is_some_and(|partner| partner.photo_tex_ids.contains(&texture_id))
    {
        return None;
    }
    if slot_idx >= 0 && (slot_idx as usize) < crate::ui::phone::fappages::AD_COUNT {
        return Some((
            texture_id,
            crate::ui::phone::fappages::PORTRAIT_TEXTURE_NAME_HASHES[slot_idx as usize],
        ));
    }
    if slot_idx >= PESTER_CHAT_OFFSET && slot_idx < STORY_MALE_CHAT_OFFSET {
        let is_stranger = slot_idx >= STRANGERS_CHAT_OFFSET;
        let idx = if is_stranger {
            (slot_idx - STRANGERS_CHAT_OFFSET) as usize
        } else {
            (slot_idx - PESTER_CHAT_OFFSET) as usize
        };
        return Some((
            texture_id,
            if is_stranger || crate::ui::phone::pester::active_picture_key() == texture_id {
                0
            } else {
                crate::ui::phone::pester::PORTRAIT_TEXTURE_NAME_HASHES[idx]
            },
        ));
    }
    None
}

fn set_chat_photo_binding(image: &mut MandyImageData, texture_id: u64, texture_name_hash: u32) {
    if texture_name_hash == 0 {
        image.primary_tiled_texture_id = texture_id;
        image.primary_txd = 0;
        image.primary_txn = 0;
    } else {
        image.primary_tiled_texture_id = 0;
        image.primary_txd = texture_id;
        image.primary_txn = texture_name_hash;
    }
}

fn photo_request_matches_active(request_idx: i32, active_idx: i32) -> bool {
    request_idx == active_idx && active_idx >= 0
}

// `rage::parMember` ABI constants verified in `game_scarlett_master.exe` & `sixm-client/src/phone_ui.rs`
const PAR_TYPE_BOOL: u8 = 0x00;
const PAR_TYPE_INT32: u8 = 0x05;
const PAR_TYPE_STRING: u8 = 0x0B;
const PAR_TYPE_STRUCT: u8 = 0x0C;
const PAR_STR_SUBTYPE_POINTER: u8 = 0x01;
const PAR_STR_SUBTYPE_HASH32: u8 = 0x07;
const PAR_STR_SUBTYPE_HASH64: u8 = 0x0E;
const PAR_STRUCT_SUBTYPE_EMBEDDED: u8 = 0x00;

const RAW_NAME_MANDY: &CStr = c"Mandy";
const RAW_MANDY_DATE_NAME: &CStr = c"Mandy (Date)";
const RAW_PREVIEW_IDLE: &CStr = c"Text me anytime you want some company ;)";
const RAW_PREVIEW_INVITED: &CStr = c"Hell yes. Come pick me up ;)";
const RAW_MSG_OPENING: &CStr =
    c"Hey Jason, thanks again for fixing my sink. Text me anytime you want some company ;)";
const RAW_RESP_INVITE: &CStr = c"Want to come over to my place?";
const RAW_MSG_JASON_INVITE: &CStr = c"Want to come over to my place?";
const RAW_MSG_MANDY_REPLY: &CStr = c"Hell yes. Come pick me up, or I'll head right over ;)";
const RAW_MSG_TYPING: &CStr = c"Mandy is typing...";
const RAW_RESP_INVITE_AGAIN: &CStr = c"Still down to come over?";
const RAW_PREVIEW_FOLLOWUP: &CStr = c"That was amazing... text me anytime for round two ;)";
const RAW_MSG_FOLLOWUP: &CStr = c"That was amazing, Jason... text me anytime you want round two ;)";
const RAW_RESP_PHOTO: &CStr = c"Send me a photo ;)";
const RAW_MSG_REQUEST_PHOTO: &CStr = c"Send me a photo ;)";

fn localized_raw(text: &'static CStr) -> *const std::ffi::c_char {
    crate::vise::i18n::translate_cstr(text).as_ptr()
}

fn localize_default_raw(slot: &mut *const std::ffi::c_char, text: &'static CStr) {
    if *slot == text.as_ptr() {
        *slot = localized_raw(text);
    }
}

/// Conversation progression state for Mandy's WhatUp! thread.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatState {
    /// Opening message from Mandy + selectable native `"Want to come over to my place?"` response bubble.
    ReadyToInvite = 0,
    /// Jason sent his text; Mandy is typing for ~1.5 s.
    MandyTyping = 1,
    /// Mandy replied with `Text_Alert` chime and accepted the bootycall invite.
    InviteAccepted = 2,
    /// Jason requested a photo and the contact is preparing it.
    PhotoTyping = 3,
    /// The contact sent an image card; both response options are available again.
    PhotoReceived = 4,
}

impl ChatState {
    fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::MandyTyping,
            2 => Self::InviteAccepted,
            3 => Self::PhotoTyping,
            4 => Self::PhotoReceived,
            _ => Self::ReadyToInvite,
        }
    }
}

impl ChatState {
    fn is_typing(self) -> bool {
        matches!(self, Self::MandyTyping | Self::PhotoTyping)
    }
}

// --- Runtime state ---
static UNLOCKED_CACHED: AtomicBool = AtomicBool::new(false);
static JASON_FREEROAM_UNLOCKED: AtomicBool = AtomicBool::new(false);
static LUCIA_UNLOCKED_CACHED: AtomicBool = AtomicBool::new(false);
static LAST_PIPEWORK_DONE: AtomicBool = AtomicBool::new(false);
static LAST_UNLOCK_POLL_MS: AtomicU64 = AtomicU64::new(0);
static LAST_GATE_SIG: AtomicU64 = AtomicU64::new(u64::MAX);
static LAST_CELLPHONE_ACTIVE: AtomicBool = AtomicBool::new(false);
static LOGGED_PHONE_REFRESHES: AtomicU32 = AtomicU32::new(0);
static LOGGED_OBJ_TEMPLATE_REFRESHES: AtomicU32 = AtomicU32::new(0);
static LOGGED_REG_FAIL: AtomicBool = AtomicBool::new(false);

static REGISTERED: AtomicBool = AtomicBool::new(false);
static REGISTERING: AtomicBool = AtomicBool::new(false);

static MANDY_CHAT_OPEN: AtomicBool = AtomicBool::new(false);
static MEDIA_MODAL_OPEN: AtomicBool = AtomicBool::new(false);
static APP_CHAT_INVITE_SENT: AtomicBool = AtomicBool::new(false);
/// `-1` = Mandy's stock Bootycall chatroom; `0..AD_COUNT` = Fappages escort WhatUp! booking chatroom.
static ACTIVE_ESCORT_IDX: AtomicI32 = AtomicI32::new(-1);
static MANDY_AVATAR_TEX_ID: AtomicU64 = AtomicU64::new(0);
#[derive(Default)]
struct PendingInvites(
    std::collections::VecDeque<(u64, bool, crate::interaction::companion::CompanionSpec)>,
);

impl PendingInvites {
    fn push(&mut self, now: u64, female: bool, spec: crate::interaction::companion::CompanionSpec) {
        self.0.push_back((now.saturating_add(1500), female, spec));
    }

    fn take_due(
        &mut self,
        now: u64,
        female: bool,
    ) -> Option<crate::interaction::companion::CompanionSpec> {
        while self.0.front().is_some_and(|&(due, _, _)| due <= now) {
            let (_, owner, spec) = self.0.pop_front()?;
            if owner == female {
                return Some(spec);
            }
        }
        None
    }
}

static INVITES: Mutex<PendingInvites> =
    Mutex::new(PendingInvites(std::collections::VecDeque::new()));

static PHOTO_RANDOM_STATE: AtomicU32 = AtomicU32::new(0x6D2B_79F5);
static ACTIVE_PHOTO_TEX_ID: AtomicU64 = AtomicU64::new(0);
static PHOTO_ESCORT_IDX: AtomicI32 = AtomicI32::new(-2);
static IN_CONTACTS_SCREEN: AtomicBool = AtomicBool::new(false);
static ENTERED_CHAT_FROM_CONTACTS: AtomicBool = AtomicBool::new(false);
static LAST_FOCUSED_OBJ_ID: AtomicU32 = AtomicU32::new(0);
static CHAT_STATE: AtomicU8 = AtomicU8::new(ChatState::ReadyToInvite as u8);
static TYPING_DONE_AT_MS: AtomicU64 = AtomicU64::new(0);
/// Escort index latched when `SendMandyInvite` begins the 1.5 s typing timer so backing out of
/// WhatUp! mid-typing still dispatches the texted escort rather than falling back to Mandy.
static TYPING_ESCORT_IDX: AtomicI32 = AtomicI32::new(-1);
static PENDING_TRANSITION_AT_MS: AtomicU64 = AtomicU64::new(0);
static PENDING_TRANSITION_HASH: AtomicU32 = AtomicU32::new(0);
/// Second queued transition step (used for 3-step `app_news -> exit_app -> to_app_text_messenger -> to_text_messenger_chatroom`).
static PENDING_TRANSITION2_HASH: AtomicU32 = AtomicU32::new(0);
static PENDING_TRANSITION_RETRIES: AtomicU8 = AtomicU8::new(0);
static PENDING_RETURN_APP: AtomicU8 = AtomicU8::new(0);
static RETURN_APP_DEADLINE_MS: AtomicU64 = AtomicU64::new(0);
static RETURN_APP_NEXT_ATTEMPT_MS: AtomicU64 = AtomicU64::new(0);
static PENDING_CHAT_REFRESH: AtomicBool = AtomicBool::new(false);
static LOGGED_PHONE_EVENTS: AtomicU32 = AtomicU32::new(0);
static LOGGED_CHAT_REDIRECTS: AtomicU32 = AtomicU32::new(0);

thread_local! {
    static IN_REFRESH_HOOK: Cell<bool> = const { Cell::new(false) };
    static IN_BODY_HOOK: Cell<bool> = const { Cell::new(false) };
    static IN_EVENT_HOOK: Cell<bool> = const { Cell::new(false) };
}

pub fn enabled() -> bool {
    true
}

pub fn is_bootycall_enabled() -> bool {
    enabled()
}

/// Preserve every completed app reply until the companion manager accepts it.
pub fn take_companion_invite_accepted() -> Option<crate::interaction::companion::CompanionSpec> {
    let player = local_player_ped().filter(|&p| is_ped_live(p))?;
    if is_on_mission() {
        clear_accepted_invites();
        return None;
    }
    INVITES
        .lock()
        .ok()?
        .take_due(crate::now_ms(), is_lucia_ped(player))
}

pub(crate) fn clear_accepted_invites() {
    if let Ok(mut queue) = INVITES.lock() {
        queue.0.clear();
    }
}

#[inline]
fn is_escort_chat_active() -> bool {
    let idx = ACTIVE_ESCORT_IDX.load(Ordering::Acquire);
    if idx == JASON_LUCIA_CHAT_IDX {
        should_expose_jason_lucia()
    } else if idx >= STORY_MALE_CHAT_OFFSET {
        ((idx - STORY_MALE_CHAT_OFFSET) as usize) < STORY_MALE_COUNT
            && should_expose_lucia_contacts()
    } else if idx >= STRANGERS_CHAT_OFFSET {
        crate::people::strangers::enabled()
            && crate::ui::phone::pester::should_expose_pester()
            && !crate::ui::phone::pester::is_lucia_mode()
            && active_partner_info(idx).is_some()
    } else if idx >= PESTER_CHAT_OFFSET {
        ((idx - PESTER_CHAT_OFFSET) as usize) < crate::ui::phone::pester::standard_profiles().len()
            && crate::ui::phone::pester::should_expose_pester()
    } else if idx >= 0 {
        (idx as usize) < crate::ui::phone::fappages::AD_COUNT
            && crate::ui::phone::fappages::should_expose_fappages()
    } else {
        false
    }
}

fn source_app_for_chat(idx: i32) -> Option<crate::ui::vise_bridge::PhoneApp> {
    if (0..crate::ui::phone::fappages::AD_COUNT as i32).contains(&idx) {
        Some(crate::ui::vise_bridge::PhoneApp::Fappages)
    } else if (PESTER_CHAT_OFFSET..STRANGERS_CHAT_OFFSET).contains(&idx) {
        Some(crate::ui::vise_bridge::PhoneApp::Pester)
    } else if (STRANGERS_CHAT_OFFSET..STORY_MALE_CHAT_OFFSET).contains(&idx) {
        Some(crate::ui::vise_bridge::PhoneApp::Strangers)
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChatReturnDestination {
    Original,
    Home,
    App(crate::ui::vise_bridge::PhoneApp),
}

fn chat_return_destination(idx: i32, invite_sent: bool) -> ChatReturnDestination {
    match source_app_for_chat(idx) {
        Some(
            crate::ui::vise_bridge::PhoneApp::Fappages | crate::ui::vise_bridge::PhoneApp::Pester,
        ) if invite_sent => ChatReturnDestination::Home,
        Some(app) => ChatReturnDestination::App(app),
        None => ChatReturnDestination::Original,
    }
}

fn pending_return_app(value: u8) -> Option<crate::ui::vise_bridge::PhoneApp> {
    match value {
        1 => Some(crate::ui::vise_bridge::PhoneApp::Fappages),
        2 => Some(crate::ui::vise_bridge::PhoneApp::Pester),
        3 => Some(crate::ui::vise_bridge::PhoneApp::Strangers),
        4 => Some(crate::ui::vise_bridge::PhoneApp::Rates),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReturnLaunch {
    NativeFappages,
    NativePester,
    NativeRates,
    Vise(crate::ui::vise_bridge::PhoneApp),
}

fn return_launch(app: crate::ui::vise_bridge::PhoneApp) -> ReturnLaunch {
    match app {
        crate::ui::vise_bridge::PhoneApp::Fappages => ReturnLaunch::NativeFappages,
        crate::ui::vise_bridge::PhoneApp::Pester => ReturnLaunch::NativePester,
        crate::ui::vise_bridge::PhoneApp::Rates => ReturnLaunch::NativeRates,
        _ => ReturnLaunch::Vise(app),
    }
}

fn return_attempt_after_transition(
    pending: u32,
    app: Option<crate::ui::vise_bridge::PhoneApp>,
    now: u64,
) -> Option<u64> {
    (pending == TRANS_EXIT_APP
        && matches!(
            app,
            Some(
                crate::ui::vise_bridge::PhoneApp::Fappages
                    | crate::ui::vise_bridge::PhoneApp::Pester
                    | crate::ui::vise_bridge::PhoneApp::Rates
            )
        ))
    .then(|| now.saturating_add(DEFERRED_TRANSITION_RETRY_MS))
}

pub(crate) fn return_to_app_after_exit(app: crate::ui::vise_bridge::PhoneApp) {
    RETURN_APP_DEADLINE_MS.store(crate::now_ms().saturating_add(6_000), Ordering::Release);
    RETURN_APP_NEXT_ATTEMPT_MS.store(
        crate::now_ms().saturating_add(DEFERRED_TRANSITION_STEP_MS),
        Ordering::Release,
    );
    PENDING_RETURN_APP.store(app as u8 + 1, Ordering::Release);
}

pub(crate) fn pump_vise_return_app() {
    let Some(app) = pending_return_app(PENDING_RETURN_APP.load(Ordering::Acquire)) else {
        return;
    };
    if !is_cellphone_active() {
        PENDING_RETURN_APP.store(0, Ordering::Release);
        clear_deferred_transitions();
        tracing::info!("intimacy/phone: cancelled return to {app:?}; phone closed");
        return;
    }
    let now = crate::now_ms();
    if now >= RETURN_APP_DEADLINE_MS.load(Ordering::Acquire) {
        PENDING_RETURN_APP.store(0, Ordering::Release);
        clear_deferred_transitions();
        tracing::warn!("intimacy/phone: timed out returning to {app:?}");
        crate::people::undress::request_toast(
            if app == crate::ui::vise_bridge::PhoneApp::Rates {
                "FAPPAGES"
            } else {
                "WhatUp!"
            },
            "Unable to return to the app. Please reopen it.",
            4.0,
        );
        return;
    }
    if PENDING_TRANSITION_HASH.load(Ordering::Acquire) != 0
        || now < RETURN_APP_NEXT_ATTEMPT_MS.load(Ordering::Acquire)
    {
        return;
    }
    let native_opened = match return_launch(app) {
        ReturnLaunch::NativeFappages => Some(crate::ui::phone::fappages::try_return_from_chat()),
        ReturnLaunch::NativePester => Some(crate::ui::phone::pester::try_return_from_chat()),
        ReturnLaunch::NativeRates => Some(crate::ui::phone::pester::try_open_rates()),
        ReturnLaunch::Vise(_) => None,
    };
    if let Some(opened) = native_opened {
        RETURN_APP_NEXT_ATTEMPT_MS.store(
            now.saturating_add(DEFERRED_TRANSITION_RETRY_MS),
            Ordering::Release,
        );
        if opened {
            PENDING_RETURN_APP.store(0, Ordering::Release);
            tracing::info!("intimacy/phone: queued native {app:?} return after exit_app");
        }
        return;
    }
    RETURN_APP_NEXT_ATTEMPT_MS.store(now.saturating_add(150), Ordering::Release);
    match crate::ui::vise_bridge::phone_home_has_focus() {
        Ok(true) => {}
        Ok(false) => return,
        Err(status) if crate::ui::vise_bridge::phone_open_retryable(status) => return,
        Err(status) => {
            PENDING_RETURN_APP.store(0, Ordering::Release);
            tracing::error!("intimacy/phone: VISE home state unavailable status={status}");
            crate::people::undress::request_toast(
                "WhatUp!",
                "Unable to return to the app. Please reopen it.",
                4.0,
            );
            return;
        }
    }
    match crate::ui::vise_bridge::open_registered_phone_app(app) {
        Ok(()) => {
            PENDING_RETURN_APP.store(0, Ordering::Release);
            tracing::info!("intimacy/phone: VISE queued return to {app:?}");
        }
        Err(status) if crate::ui::vise_bridge::phone_open_retryable(status) => {}
        Err(status) => {
            PENDING_RETURN_APP.store(0, Ordering::Release);
            tracing::error!("intimacy/phone: VISE return to {app:?} failed status={status}");
            crate::people::undress::request_toast(
                "WhatUp!",
                "Unable to return to the app. Please reopen it.",
                4.0,
            );
        }
    }
}

/// Restores Mandy's stock header/avatar/sender fields in `ROOT_DATA` after an escort booking chat closes.
fn restore_mandy_chat_identity() {
    let mandy_tex = MANDY_AVATAR_TEX_ID.load(Ordering::Acquire);
    unsafe {
        let root = &mut *ROOT_DATA.get();
        root.chat.header_label = active_mandy_name_label();
        if mandy_tex != 0 {
            root.chat.icon_tex_id = mandy_tex;
            for m in root.msgs.iter_mut() {
                m.sender_tex_id = mandy_tex;
            }
        }
        for m in root.msgs.iter_mut() {
            m.sender_name = active_mandy_name_label();
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DeferredStepOutcome {
    Advanced {
        next_hash: u32,
        next_at_ms: u64,
        next_retries: u8,
    },
    Retry {
        retry_at_ms: u64,
        retries_left: u8,
    },
    TimedOut,
}

fn resolve_deferred_transition_step(
    ok: bool,
    now_ms: u64,
    retries_left: u8,
    next_step: u32,
) -> DeferredStepOutcome {
    if ok {
        if next_step != 0 {
            DeferredStepOutcome::Advanced {
                next_hash: next_step,
                next_at_ms: now_ms.saturating_add(DEFERRED_TRANSITION_STEP_MS),
                next_retries: MAX_DEFERRED_TRANSITION_RETRIES,
            }
        } else {
            DeferredStepOutcome::Advanced {
                next_hash: 0,
                next_at_ms: 0,
                next_retries: 0,
            }
        }
    } else if retries_left > 0 {
        DeferredStepOutcome::Retry {
            retry_at_ms: now_ms.saturating_add(DEFERRED_TRANSITION_RETRY_MS),
            retries_left: retries_left - 1,
        }
    } else {
        DeferredStepOutcome::TimedOut
    }
}

fn should_refresh_after_transition(pending: u32, next: u32, chat_open: bool) -> bool {
    pending == TRANS_TO_TEXT_MESSENGER_CHATROOM && next == 0 && chat_open
}

fn queue_deferred_transition(first: u32, second: u32, delay_ms: u64) {
    PENDING_TRANSITION2_HASH.store(second, Ordering::Release);
    PENDING_TRANSITION_RETRIES.store(MAX_DEFERRED_TRANSITION_RETRIES, Ordering::Release);
    PENDING_TRANSITION_AT_MS.store(crate::now_ms().saturating_add(delay_ms), Ordering::Release);
    PENDING_TRANSITION_HASH.store(first, Ordering::Release);
}

fn clear_deferred_transitions() {
    PENDING_TRANSITION_HASH.store(0, Ordering::Release);
    PENDING_TRANSITION2_HASH.store(0, Ordering::Release);
    PENDING_TRANSITION_RETRIES.store(0, Ordering::Release);
}

fn is_suppressed_during_pending_transition(event_hash: u32, hash_param: u32) -> bool {
    matches!(
        event_hash,
        EV_LAUNCH_FOCUSED_CI | EV_LAUNCH_FOCUSED_CS | EV_ACCEPT_CI | EV_ACCEPT_CS
    ) || matches!(
        hash_param,
        EV_LAUNCH_FOCUSED_CI | EV_LAUNCH_FOCUSED_CS | EV_ACCEPT_CI | EV_ACCEPT_CS
    )
}

/// Opens a live native WhatUp! chatroom for a Fappages stripper (`ad_idx`) so Jason can book her
/// via classic Backpage "Text to Book" flow (reusing VISF's live-verified WhatUp! chatroom engine).
pub fn open_escort_booking_chat(ad_idx: usize) {
    let idx = ad_idx.min(crate::ui::phone::fappages::AD_COUNT - 1);
    let ad = &crate::ui::phone::fappages::active_ads()[idx];
    let name_hash = ad.name_label_hash(idx);
    let near_crib = local_player_ped()
        .and_then(crate::runtime::rva::entity_world_pos)
        .is_some_and(|p| {
            crate::interaction::companion::select_spawn_mode_live(p)
                == crate::interaction::companion::SpawnMode::WalkUpAtJasonsCrib
        });
    let reply_cstr = if near_crib {
        ad.chat_reply_crib_cstr
    } else {
        ad.chat_reply_club_cstr
    };

    let client_mode = crate::ui::phone::fappages::is_lucia_client_mode_active();
    let (detail, response) = fappages_chat_texts(idx);
    let sent_msg = if client_mode {
        if near_crib {
            RAW_LUCIA_CLIENT_MSG_CRIB
        } else {
            RAW_LUCIA_CLIENT_MSG_SPOT
        }
    } else {
        RAW_ESCORT_JASON_MSG
    };
    let resp_again = if client_mode {
        RAW_LUCIA_CLIENT_RESP_AGAIN
    } else {
        RAW_ESCORT_RESP_AGAIN
    };

    crate::vise::pause_entries::set_label(TXT_ESCORT_OPENING, Some(detail));
    crate::vise::pause_entries::set_label(TXT_ESCORT_RESP, Some(response));
    crate::vise::pause_entries::set_label(TXT_ESCORT_JASON_MSG, Some(sent_msg));
    crate::vise::pause_entries::set_label(TXT_ESCORT_REPLY, Some(reply_cstr));
    crate::vise::pause_entries::set_label(TXT_ESCORT_RESP_AGAIN, Some(resp_again));

    ACTIVE_ESCORT_IDX.store(idx as i32, Ordering::Release);
    APP_CHAT_INVITE_SENT.store(false, Ordering::Release);
    CHAT_STATE.store(ChatState::ReadyToInvite as u8, Ordering::Release);
    TYPING_DONE_AT_MS.store(0, Ordering::Release);
    ENTERED_CHAT_FROM_CONTACTS.store(false, Ordering::Release);
    MANDY_CHAT_OPEN.store(true, Ordering::Release);
    LAST_FOCUSED_OBJ_ID.store(MANDY_RESP_INVITE_UID, Ordering::Release);
    PENDING_CHAT_REFRESH.store(true, Ordering::Release);

    unsafe {
        let root = &mut *ROOT_DATA.get();
        root.chat.header_label = name_hash;
        root.chat.icon_tex_id = ad.portrait_tex_id;
        root.chat.group_member_count = 0;
        root.chat.conversation_view_is_typing = 0;
        root.chat.accept_prompt_label = TXT_PROMPT_SEND;
        root.chat.accept_prompt_visibility = 1;
        root.chat.back_prompt_label = TXT_PROMPT_BACK;
        root.chat.enable_inputs = 1;
        for m in root.msgs.iter_mut() {
            m.sender_name = name_hash;
            m.sender_tex_id = ad.portrait_tex_id;
        }
    }

    // Verified in `phone_launcher` (`9645f8a2a96c09f2.zmt`): `app_news` only links `exit_app` back
    // to `app_homescreen_view`, so hop cleanly: `exit_app` -> `to_app_text_messenger` -> `to_text_messenger_chatroom`!
    let ok = request_cellphone_transition(TRANS_EXIT_APP);
    queue_deferred_transition(
        TRANS_TO_APP_TEXT_MESSENGER,
        TRANS_TO_TEXT_MESSENGER_CHATROOM,
        DEFERRED_TRANSITION_STEP_MS,
    );
    tracing::info!(
        "intimacy/phone: opened Fappages WhatUp! booking chat for '{}' (idx={idx}, near_crib={near_crib}, exit_news_ok={ok})",
        ad.display_name
    );
}

/// Opens a live native WhatUp! chatroom for a matched Pester date (`profile_idx`, free meetup!).
pub fn open_pester_match_chat(
    idx: usize,
    profile: crate::ui::phone::pester::PesterProfile,
    portrait_tex_id: u64,
) {
    let p = &profile;
    if p.model_key == 0 {
        return;
    }
    let slot = crate::people::strangers::slot_of_tex(p.portrait_tex_id);
    let name_hash = p.name_label_hash(idx);
    let near_crib = local_player_ped()
        .and_then(crate::runtime::rva::entity_world_pos)
        .is_some_and(|pos| {
            crate::interaction::companion::select_spawn_mode_live(pos)
                == crate::interaction::companion::SpawnMode::WalkUpAtJasonsCrib
        });
    let reply_cstr = if near_crib {
        p.chat_reply_crib_cstr
    } else {
        p.chat_reply_spot_cstr
    };

    crate::vise::pause_entries::set_label(TXT_ESCORT_OPENING, Some(p.bio_cstr));
    crate::vise::pause_entries::set_label(TXT_ESCORT_RESP, Some(p.chat_resp_cstr));
    crate::vise::pause_entries::set_label(
        TXT_ESCORT_JASON_MSG,
        Some(if slot.is_some() {
            RAW_STRANGERS_JASON_MSG
        } else {
            RAW_PESTER_JASON_MSG
        }),
    );
    crate::vise::pause_entries::set_label(TXT_ESCORT_REPLY, Some(reply_cstr));
    crate::vise::pause_entries::set_label(TXT_ESCORT_RESP_AGAIN, Some(RAW_PESTER_RESP_AGAIN));

    let chat = slot.map_or(PESTER_CHAT_OFFSET + idx as i32, |s| {
        STRANGERS_CHAT_OFFSET + s as i32
    });
    ACTIVE_ESCORT_IDX.store(chat, Ordering::Release);
    APP_CHAT_INVITE_SENT.store(false, Ordering::Release);
    CHAT_STATE.store(ChatState::ReadyToInvite as u8, Ordering::Release);
    TYPING_DONE_AT_MS.store(0, Ordering::Release);
    ENTERED_CHAT_FROM_CONTACTS.store(false, Ordering::Release);
    MANDY_CHAT_OPEN.store(true, Ordering::Release);
    LAST_FOCUSED_OBJ_ID.store(MANDY_RESP_INVITE_UID, Ordering::Release);

    unsafe {
        let root = &mut *ROOT_DATA.get();
        root.chat.header_label = name_hash;
        root.chat.icon_tex_id = portrait_tex_id;
        root.chat.group_member_count = 0;
        root.chat.conversation_view_is_typing = 0;
        root.chat.accept_prompt_label = TXT_PROMPT_SEND;
        root.chat.accept_prompt_visibility = 1;
        root.chat.back_prompt_label = TXT_PROMPT_BACK;
        root.chat.enable_inputs = 1;
        for m in root.msgs.iter_mut() {
            m.sender_name = name_hash;
            m.sender_tex_id = portrait_tex_id;
        }
    }

    // Verified in `phone_launcher` (`9645f8a2a96c09f2.zmt`): `app_dating` links `exit_app` back
    // to `app_homescreen_view`, so hop cleanly: `exit_app` -> `to_app_text_messenger` -> `to_text_messenger_chatroom`!
    let ok = request_cellphone_transition(TRANS_EXIT_APP);
    queue_deferred_transition(
        TRANS_TO_APP_TEXT_MESSENGER,
        TRANS_TO_TEXT_MESSENGER_CHATROOM,
        DEFERRED_TRANSITION_STEP_MS,
    );
    tracing::info!(
        "intimacy/phone: opened Pester WhatUp! chat for '{}' (idx={idx}, near_crib={near_crib}, exit_dating_ok={ok})",
        p.display_name
    );
}

/// Opens a live native WhatUp! chatroom for one of Lucia's 6 story male contacts.
fn open_story_male_chat(story_idx: usize, from_contacts: bool) {
    let idx = story_idx.min(STORY_MALE_COUNT - 1);
    let sm = &STORY_MALE_CONTACTS[idx];
    let name_hash = sm.name_label_hash(idx);
    let near_crib = local_player_ped()
        .and_then(crate::runtime::rva::entity_world_pos)
        .is_some_and(|pos| {
            crate::interaction::companion::select_spawn_mode_live(pos)
                == crate::interaction::companion::SpawnMode::WalkUpAtJasonsCrib
        });
    let reply_cstr = if near_crib {
        sm.chat_reply_crib_cstr
    } else {
        sm.chat_reply_spot_cstr
    };

    crate::vise::pause_entries::set_label(TXT_ESCORT_OPENING, Some(sm.chat_opening_cstr));
    crate::vise::pause_entries::set_label(TXT_ESCORT_RESP, Some(sm.chat_resp_cstr));
    crate::vise::pause_entries::set_label(TXT_ESCORT_JASON_MSG, Some(sm.chat_lucia_msg_cstr));
    crate::vise::pause_entries::set_label(TXT_ESCORT_REPLY, Some(reply_cstr));
    crate::vise::pause_entries::set_label(TXT_ESCORT_RESP_AGAIN, Some(RAW_RESP_INVITE_AGAIN));

    ACTIVE_ESCORT_IDX.store(STORY_MALE_CHAT_OFFSET + idx as i32, Ordering::Release);
    CHAT_STATE.store(ChatState::ReadyToInvite as u8, Ordering::Release);
    TYPING_DONE_AT_MS.store(0, Ordering::Release);
    ENTERED_CHAT_FROM_CONTACTS.store(from_contacts, Ordering::Release);
    MANDY_CHAT_OPEN.store(true, Ordering::Release);
    LAST_FOCUSED_OBJ_ID.store(MANDY_RESP_INVITE_UID, Ordering::Release);

    unsafe {
        let root = &mut *ROOT_DATA.get();
        root.story_convs[idx].has_unread = 0;
        root.chat.header_label = name_hash;
        root.chat.icon_tex_id = sm.avatar_tex_id;
        root.chat.group_member_count = 0;
        root.chat.conversation_view_is_typing = 0;
        root.chat.accept_prompt_label = TXT_PROMPT_SEND;
        root.chat.accept_prompt_visibility = 1;
        root.chat.back_prompt_label = TXT_PROMPT_BACK;
        root.chat.enable_inputs = 1;
        for m in root.msgs.iter_mut() {
            m.sender_name = name_hash;
            m.sender_tex_id = sm.avatar_tex_id;
        }
    }
    sync_chat_header_props(false, true);
    if from_contacts {
        let ok = request_cellphone_transition(TRANS_TO_APP_TEXT_MESSENGER);
        queue_deferred_transition(TRANS_TO_TEXT_MESSENGER_CHATROOM, 0, 160);
        tracing::info!(
            "intimacy/phone: Lucia selected story contact '{}' in Contacts -> transitioning to WhatUp! chatroom (step1_ok={ok})",
            sm.display_name
        );
    } else {
        let ok = request_cellphone_transition(TRANS_TO_TEXT_MESSENGER_CHATROOM);
        tracing::info!(
            "intimacy/phone: Lucia selected story contact '{}' in WhatUp! -> opening native chatroom (ok={ok})",
            sm.display_name
        );
    }
}

/// Opens a live native WhatUp! chatroom for Jason texting Lucia (free-roam, anti-clone live adoption!).
fn open_jason_lucia_chat(from_contacts: bool) {
    let near_crib = local_player_ped()
        .and_then(crate::runtime::rva::entity_world_pos)
        .is_some_and(|pos| {
            crate::interaction::companion::select_spawn_mode_live(pos)
                == crate::interaction::companion::SpawnMode::WalkUpAtJasonsCrib
        });
    let reply_cstr = if near_crib {
        RAW_LUCIA_REPLY_CRIB
    } else {
        RAW_LUCIA_REPLY_SPOT
    };

    crate::vise::pause_entries::set_label(TXT_ESCORT_OPENING, Some(RAW_LUCIA_OPENING));
    crate::vise::pause_entries::set_label(TXT_ESCORT_RESP, Some(RAW_LUCIA_RESP));
    crate::vise::pause_entries::set_label(TXT_ESCORT_JASON_MSG, Some(RAW_LUCIA_JASON_MSG));
    crate::vise::pause_entries::set_label(TXT_ESCORT_REPLY, Some(reply_cstr));
    crate::vise::pause_entries::set_label(TXT_ESCORT_RESP_AGAIN, Some(RAW_RESP_INVITE_AGAIN));

    ACTIVE_ESCORT_IDX.store(JASON_LUCIA_CHAT_IDX, Ordering::Release);
    CHAT_STATE.store(ChatState::ReadyToInvite as u8, Ordering::Release);
    TYPING_DONE_AT_MS.store(0, Ordering::Release);
    ENTERED_CHAT_FROM_CONTACTS.store(from_contacts, Ordering::Release);
    MANDY_CHAT_OPEN.store(true, Ordering::Release);
    LAST_FOCUSED_OBJ_ID.store(MANDY_RESP_INVITE_UID, Ordering::Release);

    unsafe {
        let root = &mut *ROOT_DATA.get();
        root.jason_lucia_contact.new_contact_visible = 0;
        root.jason_lucia_conv.has_unread = 0;
        root.chat.header_label = TXT_JASON_LUCIA_NAME;
        root.chat.icon_tex_id = TEX_CONTACT_LUCIA_AVATAR;
        root.chat.group_member_count = 0;
        root.chat.conversation_view_is_typing = 0;
        root.chat.accept_prompt_label = TXT_PROMPT_SEND;
        root.chat.accept_prompt_visibility = 1;
        root.chat.back_prompt_label = TXT_PROMPT_BACK;
        root.chat.enable_inputs = 1;
        for m in root.msgs.iter_mut() {
            m.sender_name = TXT_JASON_LUCIA_NAME;
            m.sender_tex_id = TEX_CONTACT_LUCIA_AVATAR;
        }
    }
    sync_chat_header_props(false, true);
    if from_contacts {
        let ok = request_cellphone_transition(TRANS_TO_APP_TEXT_MESSENGER);
        queue_deferred_transition(TRANS_TO_TEXT_MESSENGER_CHATROOM, 0, 160);
        tracing::info!(
            "intimacy/phone: Jason selected Lucia in Contacts -> transitioning to WhatUp! chatroom (step1_ok={ok})"
        );
    } else {
        let ok = request_cellphone_transition(TRANS_TO_TEXT_MESSENGER_CHATROOM);
        tracing::info!(
            "intimacy/phone: Jason selected Lucia in WhatUp! -> opening native chatroom (ok={ok})"
        );
    }
}

/// Called after a safehouse hangout scene with a Fappages escort finishes cleanly.
pub fn on_escort_hangout_completed() {
    play_text_alert_sound();
    tracing::info!("intimacy/phone: Fappages escort hangout completed cleanly");
}

/// Called after a safehouse hangout scene with Mandy finishes cleanly: drops a follow-up WhatUp!
/// text with the game's native `Text_Alert` chime and resets the chat so Jason can text her again anytime.
pub fn on_hangout_completed() {
    if !enabled() || !crate::is_enabled() {
        return;
    }
    CHAT_STATE.store(ChatState::ReadyToInvite as u8, Ordering::Release);
    TYPING_DONE_AT_MS.store(0, Ordering::Release);
    unsafe {
        let root = &mut *ROOT_DATA.get();
        root.conv.body_label = TXT_PREVIEW_FOLLOWUP;
        root.conv.body_raw_text = localized_raw(RAW_PREVIEW_FOLLOWUP);
        root.conv.has_unread = 1;
        root.bodies[0].primary_text = TXT_MSG_FOLLOWUP;
        root.bodies[0].primary_raw_text = localized_raw(RAW_MSG_FOLLOWUP);
        root.bodies[2].primary_text = TXT_MSG_TYPING_STATUS;
        root.bodies[2].primary_raw_text = localized_raw(RAW_MSG_TYPING);
        root.resp0.response_text = TXT_RESP_INVITE;
        root.resp0.response_raw_text = localized_raw(RAW_RESP_INVITE);
    }
    play_text_alert_sound();
    notify_datamodel_property(&[HASH_ROOT_MANDY, HASH_FIELD_CONV, HASH_BODY_LABEL]);
    notify_datamodel_property(&[HASH_ROOT_MANDY, HASH_FIELD_CONV, HASH_BODY_RAW_TEXT]);
    notify_datamodel_property(&[HASH_ROOT_MANDY, HASH_FIELD_BODIES[0], HASH_PRIMARY_TEXT]);
    notify_datamodel_property(&[HASH_ROOT_MANDY, HASH_FIELD_BODIES[0], HASH_PRIMARY_RAW_TEXT]);
    tracing::info!(
        "intimacy/phone: posted Mandy post-hangout WhatUp! follow-up text & reset chat state"
    );
}

/// Resets Mandy's WhatUp! chat state back to fresh post-Pipework defaults when loading a
/// pre-Pipework save so messages/timers from another save never bleed across save loads.
fn reset_chat_for_save_switch() {
    clear_accepted_invites();
    reset_escort_chat_transients();
    mark_chat_closed();
    MEDIA_MODAL_OPEN.store(false, Ordering::Release);
    ENTERED_CHAT_FROM_CONTACTS.store(false, Ordering::Release);
    LAST_FOCUSED_OBJ_ID.store(0, Ordering::Release);
    clear_deferred_transitions();
    PENDING_CHAT_REFRESH.store(false, Ordering::Release);
    unsafe {
        let root = &mut *ROOT_DATA.get();
        root.conv.body_label = TXT_PREVIEW_IDLE;
        root.conv.body_raw_text = localized_raw(RAW_PREVIEW_IDLE);
        root.conv.has_unread = 0;
        root.bodies[0].primary_text = TXT_MSG_OPENING;
        root.bodies[0].primary_raw_text = localized_raw(RAW_MSG_OPENING);
        root.bodies[2].primary_text = TXT_MSG_TYPING_STATUS;
        root.bodies[2].primary_raw_text = localized_raw(RAW_MSG_TYPING);
        root.resp0.response_text = TXT_RESP_INVITE;
        root.resp0.response_raw_text = localized_raw(RAW_RESP_INVITE);
    }
}

#[inline]
fn should_expose_mandy() -> bool {
    enabled() && crate::is_enabled() && UNLOCKED_CACHED.load(Ordering::Acquire)
}

#[inline]
fn should_expose_jason_lucia() -> bool {
    enabled() && crate::is_enabled() && JASON_FREEROAM_UNLOCKED.load(Ordering::Acquire)
}

#[inline]
fn should_expose_lucia_contacts() -> bool {
    enabled() && crate::is_enabled() && LUCIA_UNLOCKED_CACHED.load(Ordering::Acquire)
}

/// Refreshes the phone gate synchronously for the current player.
///
/// The regular 500 ms poll is too slow for the first WhatUp! refresh after opening the phone:
/// that refresh can run while the cached Jason/Lucia/Mandy gates still reflect the previous frame.
fn refresh_unlock_cache(player_ped: usize) -> bool {
    if !is_ped_live(player_ped) {
        return false;
    }
    let pipework_done = is_pipework_completed();
    let jason_active = is_jason_ped(player_ped);
    let lucia_active = is_lucia_ped(player_ped);
    let on_mission = is_on_mission();
    UNLOCKED_CACHED.store(
        pipework_done && jason_active && !on_mission,
        Ordering::Release,
    );
    JASON_FREEROAM_UNLOCKED.store(jason_active && !on_mission, Ordering::Release);
    LUCIA_UNLOCKED_CACHED.store(lucia_active && !on_mission, Ordering::Release);
    true
}

fn jason_date_conversation_fields(
    expose_lucia: bool,
    expose_mandy: bool,
) -> impl Iterator<Item = u32> {
    [
        expose_lucia.then_some(HASH_FIELD_JASON_LUCIA_CONV),
        expose_mandy.then_some(HASH_FIELD_CONV),
    ]
    .into_iter()
    .flatten()
}

/// Registers all native WhatUp! / Contacts text labels via `crate::vise::pause_entries::set_label`.
pub fn register_labels() {
    crate::vise::pause_entries::set_label(TXT_MANDY_NAME, Some(RAW_NAME_MANDY));
    crate::vise::pause_entries::set_label(TXT_MANDY_DATE_NAME, Some(RAW_MANDY_DATE_NAME));
    crate::vise::pause_entries::set_label(
        TXT_PREVIEW_IDLE,
        Some(c"Text me anytime you want some company ;)"),
    );
    crate::vise::pause_entries::set_label(
        TXT_PREVIEW_INVITED,
        Some(c"Hell yes. Come pick me up ;)"),
    );
    crate::vise::pause_entries::set_label(TXT_MSG_OPENING, Some(RAW_MSG_OPENING));
    crate::vise::pause_entries::set_label(TXT_RESP_INVITE, Some(RAW_RESP_INVITE));
    crate::vise::pause_entries::set_label(TXT_MSG_JASON_INVITE, Some(RAW_MSG_JASON_INVITE));
    crate::vise::pause_entries::set_label(TXT_MSG_MANDY_REPLY, Some(RAW_MSG_MANDY_REPLY));
    crate::vise::pause_entries::set_label(TXT_MSG_TYPING_STATUS, Some(RAW_MSG_TYPING));
    crate::vise::pause_entries::set_label(TXT_RESP_INVITE_AGAIN, Some(RAW_RESP_INVITE_AGAIN));
    crate::vise::pause_entries::set_label(TXT_PREVIEW_FOLLOWUP, Some(RAW_PREVIEW_FOLLOWUP));
    crate::vise::pause_entries::set_label(TXT_MSG_FOLLOWUP, Some(RAW_MSG_FOLLOWUP));
    crate::vise::pause_entries::set_label(TXT_PROMPT_SEND, Some(c"Send"));
    crate::vise::pause_entries::set_label(TXT_PROMPT_BACK, Some(c"Back"));
    crate::vise::pause_entries::set_label(TXT_RESP_PHOTO, Some(RAW_RESP_PHOTO));
    crate::vise::pause_entries::set_label(TXT_MSG_REQUEST_PHOTO, Some(RAW_MSG_REQUEST_PHOTO));
    for (i, sm) in STORY_MALE_CONTACTS.iter().enumerate() {
        crate::vise::pause_entries::set_label(
            TXT_STORY_MALE_NAME_BASE + i as u32,
            Some(sm.display_name_cstr),
        );
        crate::vise::pause_entries::set_label(
            TXT_STORY_MALE_PREVIEW_BASE + i as u32,
            Some(sm.preview_cstr),
        );
    }
    crate::vise::pause_entries::set_label(TXT_JASON_LUCIA_NAME, Some(RAW_LUCIA_NAME));
    crate::vise::pause_entries::set_label(TXT_JASON_LUCIA_DATE_NAME, Some(RAW_LUCIA_DATE_NAME));
    crate::vise::pause_entries::set_label(TXT_JASON_LUCIA_PREVIEW, Some(RAW_LUCIA_PREVIEW));
}

// =================================================================================================
// Native `rage::parStructure` + `CParDataModelNode` ABI definitions (100% byte-verified against 1.0.2.1)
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

/// `rage::parMemberStruct::Data` (`par_type = 0x0C`, 64 bytes), byte-verified against `0x14685F607`,
/// `0x145055C80`, and `0x144E699B0` (`mov rax, [rcx + 0x24]` -> `structure_ptr`).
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

/// `atFixedArray<u32, 48>` DataModel path buffer (`IUIDataModelNode::GetPath` & `fwuiPathDataContext`).
#[repr(C, align(8))]
struct UiDataModelPathBuf {
    span_ptr: usize,
    span_len: usize,
    hashes: [u32; 48],
    count: i32,
    _pad: i32,
}

impl UiDataModelPathBuf {
    fn empty() -> Self {
        Self {
            span_ptr: 0,
            span_len: 0,
            hashes: [0u32; 48],
            count: 0,
            _pad: 0,
        }
    }

    fn pair(root_hash: u32, field_hash: u32) -> Self {
        let mut s = Self::empty();
        s.hashes[0] = root_hash;
        s.hashes[1] = field_hash;
        s.count = 2;
        s.span_len = 2;
        s
    }

    #[inline]
    fn fix_span_ptr(&mut self) {
        self.span_ptr = self.hashes.as_ptr() as usize;
        self.span_len = (self.count.max(0) as usize).min(48);
    }
}

/// Stack-constructible `fwuiPathDataContext` (`0xE8` bytes, vtable `0x146318D70`), cloned synchronously
/// by `widget::SetDataContext` (`0x14105B8C0 -> 0x14105BBE0`) inside `CreateAndInsertUIItem` (`0x141998390`).
#[repr(C, align(8))]
struct PathDataContext {
    vtable: usize,
    refcount: i32,
    _pad: i32,
    path: UiDataModelPathBuf,
}

/// Minimal item descriptor expected by `CreateAndInsertUIItem` (`0x141998390 -> 0x1419983F0 -> 0x141998470`):
/// reads ONLY `[+0x18]` (`data_context`), `[+0x20]` (`template_hash`), and `[+0x28]` (`is_selected`).
#[repr(C, align(8))]
struct UiItemDesc {
    _unused: [usize; 3],
    data_context: usize,
    template_hash: u32,
    _pad: u32,
    is_selected: u8,
    _pad2: [u8; 7],
}

/// Exact 24-byte `UIScriptEvent` passed to `UIScriptEventMgr::PushEvent` (`0x141B96760`), verified via
/// `0x141B96570`, `0x144035020`, `0x1411CF120`, and `0x144035030`.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
struct UiScriptEvent {
    event_hash: u32,
    int_param: i32,
    hash_param: u32,
    _pad0: u32,
    data_context_handle: u32,
    _pad1: u32,
}

// --- 1. `list_item_contact` (`phone/app_contacts/controls/list_item_contact`) ---
#[repr(C, align(8))]
#[derive(Copy, Clone)]
struct MandyContactData {
    object_id: u32,
    contact_name_label: u32,
    contact_icon_tex_id: u64,
    new_contact_visible: u8,
    _pad: [u8; 7],
}

#[repr(C, packed)]
struct MandyContactBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 4],
    m_object_id: ParMemberStringData,
    m_name_label: ParMemberStringData,
    m_icon_tex: ParMemberStringData,
    m_new_visible: ParMemberSimpleData,
}

impl MandyContactBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 4,
            rel_offsets: [
                core::mem::offset_of!(Self, m_object_id) as u16,
                core::mem::offset_of!(Self, m_name_label) as u16,
                core::mem::offset_of!(Self, m_icon_tex) as u16,
                core::mem::offset_of!(Self, m_new_visible) as u16,
            ],
            m_object_id: ParMemberStringData::new(HASH_OBJECT_ID, PAR_STR_SUBTYPE_HASH32, 0),
            m_name_label: ParMemberStringData::new(
                HASH_CONTACT_NAME_LABEL,
                PAR_STR_SUBTYPE_HASH32,
                0,
            ),
            m_icon_tex: ParMemberStringData::new(
                HASH_CONTACT_ICON_TEX_ID,
                PAR_STR_SUBTYPE_HASH64,
                0x0002,
            ),
            m_new_visible: ParMemberSimpleData::new(HASH_NEW_CONTACT_VISIBLE, PAR_TYPE_BOOL, 1.0),
        }
    }
}

// --- 2. `list_item_conversation` (`phone/app_text_messenger/controls/list_item_conversation`) ---
#[repr(C, align(8))]
#[derive(Copy, Clone)]
struct MandyConvData {
    object_id: u32,
    header_label: u32,
    body_label: u32,
    _pad0: u32,
    icon_tex_id: u64,
    header_raw_text: *const i8,
    body_raw_text: *const i8,
    has_unread: u8,
    show_app_icon: u8,
    _pad1: [u8; 6],
}

#[repr(C, packed)]
struct MandyConvBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 8],
    m_object_id: ParMemberStringData,
    m_has_unread: ParMemberSimpleData,
    m_icon_tex: ParMemberStringData,
    m_header_label: ParMemberStringData,
    m_header_raw: ParMemberStringData,
    m_body_label: ParMemberStringData,
    m_body_raw: ParMemberStringData,
    m_show_app_icon: ParMemberSimpleData,
}

impl MandyConvBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 8,
            rel_offsets: [
                core::mem::offset_of!(Self, m_object_id) as u16,
                core::mem::offset_of!(Self, m_has_unread) as u16,
                core::mem::offset_of!(Self, m_icon_tex) as u16,
                core::mem::offset_of!(Self, m_header_label) as u16,
                core::mem::offset_of!(Self, m_header_raw) as u16,
                core::mem::offset_of!(Self, m_body_label) as u16,
                core::mem::offset_of!(Self, m_body_raw) as u16,
                core::mem::offset_of!(Self, m_show_app_icon) as u16,
            ],
            m_object_id: ParMemberStringData::new(HASH_OBJECT_ID, PAR_STR_SUBTYPE_HASH32, 0),
            m_has_unread: ParMemberSimpleData::new(HASH_HAS_UNREAD_MESSAGES, PAR_TYPE_BOOL, 1.0),
            m_icon_tex: ParMemberStringData::new(
                HASH_ICON_TILED_TEX_ID,
                PAR_STR_SUBTYPE_HASH64,
                0x0002,
            ),
            m_header_label: ParMemberStringData::new(HASH_HEADER_LABEL, PAR_STR_SUBTYPE_HASH32, 0),
            m_header_raw: ParMemberStringData::new(
                HASH_HEADER_RAW_TEXT,
                PAR_STR_SUBTYPE_POINTER,
                0,
            ),
            m_body_label: ParMemberStringData::new(HASH_BODY_LABEL, PAR_STR_SUBTYPE_HASH32, 0),
            m_body_raw: ParMemberStringData::new(HASH_BODY_RAW_TEXT, PAR_STR_SUBTYPE_POINTER, 0),
            m_show_app_icon: ParMemberSimpleData::new(HASH_SHOW_APP_ICON, PAR_TYPE_BOOL, 0.0),
        }
    }
}

// --- 3. `list_item_message_incoming` / `list_item_message_outgoing` ---
#[repr(C, align(8))]
#[derive(Copy, Clone)]
struct MandyMsgData {
    uid: u32,
    sender_name: u32,
    sender_color_index: i32,
    dynamic_content_list_stub: i32,
    sender_tex_id: u64,
    show_sender: u8,
    is_end_of_block: u8,
    _pad: [u8; 6],
}

impl MandyMsgData {
    const fn new(uid: u32, show_sender: u8) -> Self {
        Self {
            uid,
            sender_name: HASH_LABEL_MANDY,
            sender_color_index: 0,
            dynamic_content_list_stub: 1,
            sender_tex_id: 0,
            show_sender,
            is_end_of_block: 1,
            _pad: [0; 6],
        }
    }
}

#[repr(C, packed)]
struct MandyMsgBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 7],
    m_uid: ParMemberStringData,
    m_show_sender: ParMemberSimpleData,
    m_sender_name: ParMemberStringData,
    m_sender_color: ParMemberSimpleData,
    m_sender_tex: ParMemberStringData,
    m_end_block: ParMemberSimpleData,
    m_dyn_list: ParMemberSimpleData,
}

impl MandyMsgBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 7,
            rel_offsets: [
                core::mem::offset_of!(Self, m_uid) as u16,
                core::mem::offset_of!(Self, m_show_sender) as u16,
                core::mem::offset_of!(Self, m_sender_name) as u16,
                core::mem::offset_of!(Self, m_sender_color) as u16,
                core::mem::offset_of!(Self, m_sender_tex) as u16,
                core::mem::offset_of!(Self, m_end_block) as u16,
                core::mem::offset_of!(Self, m_dyn_list) as u16,
            ],
            m_uid: ParMemberStringData::new(HASH_UID, PAR_STR_SUBTYPE_HASH32, 0),
            m_show_sender: ParMemberSimpleData::new(HASH_SHOW_SENDER, PAR_TYPE_BOOL, 0.0),
            m_sender_name: ParMemberStringData::new(HASH_SENDER_NAME, PAR_STR_SUBTYPE_HASH32, 0),
            m_sender_color: ParMemberSimpleData::new(HASH_SENDER_COLOR_INDEX, PAR_TYPE_INT32, 0.0),
            m_sender_tex: ParMemberStringData::new(
                HASH_SENDER_TILED_TEX_ID,
                PAR_STR_SUBTYPE_HASH64,
                0x0002,
            ),
            m_end_block: ParMemberSimpleData::new(HASH_IS_END_OF_BLOCK, PAR_TYPE_BOOL, 1.0),
            m_dyn_list: ParMemberSimpleData::new(HASH_DYNAMIC_CONTENT_LIST, PAR_TYPE_INT32, 1.0),
        }
    }
}

// --- 4. `list_item_message_content_bodytext` ---
#[repr(C, align(8))]
#[derive(Copy, Clone)]
struct MandyBodyData {
    primary_text: u32,
    _pad: u32,
    primary_raw_text: *const i8,
}

#[repr(C, packed)]
struct MandyBodyBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 2],
    m_primary_text: ParMemberStringData,
    m_primary_raw: ParMemberStringData,
}

impl MandyBodyBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 2,
            rel_offsets: [
                core::mem::offset_of!(Self, m_primary_text) as u16,
                core::mem::offset_of!(Self, m_primary_raw) as u16,
            ],
            m_primary_text: ParMemberStringData::new(HASH_PRIMARY_TEXT, PAR_STR_SUBTYPE_HASH32, 0),
            m_primary_raw: ParMemberStringData::new(
                HASH_PRIMARY_RAW_TEXT,
                PAR_STR_SUBTYPE_POINTER,
                0,
            ),
        }
    }
}

// --- 4b. `list_item_message_content_card_image_large` ---
#[repr(C, align(8))]
#[derive(Copy, Clone)]
struct MandyImageData {
    primary_tiled_texture_id: u64,
    primary_txd: u64,
    primary_txn: u32,
    _pad: u32,
}

#[repr(C, packed)]
struct MandyImageBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 3],
    m_primary_tiled_texture_id: ParMemberStringData,
    m_primary_txd: ParMemberStringData,
    m_primary_txn: ParMemberStringData,
}

impl MandyImageBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 3,
            rel_offsets: [
                core::mem::offset_of!(Self, m_primary_tiled_texture_id) as u16,
                core::mem::offset_of!(Self, m_primary_txd) as u16,
                core::mem::offset_of!(Self, m_primary_txn) as u16,
            ],
            m_primary_tiled_texture_id: ParMemberStringData::new(
                HASH_PRIMARY_TILED_TEXTURE_ID,
                PAR_STR_SUBTYPE_HASH64,
                0x0002,
            ),
            m_primary_txd: ParMemberStringData::new(
                HASH_PRIMARY_TXD,
                PAR_STR_SUBTYPE_HASH64,
                0x0002,
            ),
            m_primary_txn: ParMemberStringData::new(HASH_PRIMARY_TXN, PAR_STR_SUBTYPE_HASH32, 0),
        }
    }
}

#[repr(C, align(8))]
struct MandyMediaData {
    tiled_texture_id: u64,
    portrait_tiled_texture_id: u64,
    landscape_tiled_texture_id: u64,
    texture_dictionary: u64,
    texture: u32,
    is_video: u8,
    next_image_prompt_visible: u8,
    back_button_visible: u8,
    _pad: u8,
}

#[repr(C, packed)]
struct MandyMediaBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 8],
    m_tiled_texture_id: ParMemberStringData,
    m_portrait_tiled_texture_id: ParMemberStringData,
    m_landscape_tiled_texture_id: ParMemberStringData,
    m_texture_dictionary: ParMemberStringData,
    m_texture: ParMemberStringData,
    m_is_video: ParMemberSimpleData,
    m_next_image_prompt_visible: ParMemberSimpleData,
    m_back_button_visible: ParMemberSimpleData,
}

impl MandyMediaBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 8,
            rel_offsets: [
                core::mem::offset_of!(Self, m_tiled_texture_id) as u16,
                core::mem::offset_of!(Self, m_portrait_tiled_texture_id) as u16,
                core::mem::offset_of!(Self, m_landscape_tiled_texture_id) as u16,
                core::mem::offset_of!(Self, m_texture_dictionary) as u16,
                core::mem::offset_of!(Self, m_texture) as u16,
                core::mem::offset_of!(Self, m_is_video) as u16,
                core::mem::offset_of!(Self, m_next_image_prompt_visible) as u16,
                core::mem::offset_of!(Self, m_back_button_visible) as u16,
            ],
            m_tiled_texture_id: ParMemberStringData::new(
                HASH_MEDIA_MODAL_TILED_TEXTURE_ID,
                PAR_STR_SUBTYPE_HASH64,
                0x0002,
            ),
            m_portrait_tiled_texture_id: ParMemberStringData::new(
                HASH_MEDIA_MODAL_PORTRAIT_TILED_TEXTURE_ID,
                PAR_STR_SUBTYPE_HASH64,
                0x0002,
            ),
            m_landscape_tiled_texture_id: ParMemberStringData::new(
                HASH_MEDIA_MODAL_LANDSCAPE_TILED_TEXTURE_ID,
                PAR_STR_SUBTYPE_HASH64,
                0x0002,
            ),
            m_texture_dictionary: ParMemberStringData::new(
                HASH_MEDIA_MODAL_TEXTURE_DICTIONARY,
                PAR_STR_SUBTYPE_HASH64,
                0x0002,
            ),
            m_texture: ParMemberStringData::new(
                HASH_MEDIA_MODAL_TEXTURE,
                PAR_STR_SUBTYPE_HASH32,
                0,
            ),
            m_is_video: ParMemberSimpleData::new(HASH_IS_MEDIA_VIDEO, PAR_TYPE_BOOL, 0.0),
            m_next_image_prompt_visible: ParMemberSimpleData::new(
                HASH_NEXT_IMAGE_PROMPT_VISIBLE,
                PAR_TYPE_BOOL,
                0.0,
            ),
            m_back_button_visible: ParMemberSimpleData::new(
                HASH_MEDIA_MODAL_BACK_BUTTON_VISIBLE,
                PAR_TYPE_BOOL,
                1.0,
            ),
        }
    }
}

// --- 5. `list_item_message_content_response` (native selectable KB+M & Controller reply bubble!) ---
#[repr(C, align(8))]
struct MandyRespData {
    uid: u32,
    response_text: u32,
    response_raw_text: *const i8,
}

#[repr(C, packed)]
struct MandyRespBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 3],
    m_uid: ParMemberStringData,
    m_resp_text: ParMemberStringData,
    m_resp_raw: ParMemberStringData,
}

impl MandyRespBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 3,
            rel_offsets: [
                core::mem::offset_of!(Self, m_uid) as u16,
                core::mem::offset_of!(Self, m_resp_text) as u16,
                core::mem::offset_of!(Self, m_resp_raw) as u16,
            ],
            m_uid: ParMemberStringData::new(HASH_UID, PAR_STR_SUBTYPE_HASH32, 0),
            m_resp_text: ParMemberStringData::new(HASH_RESPONSE_TEXT, PAR_STR_SUBTYPE_HASH32, 0),
            m_resp_raw: ParMemberStringData::new(
                HASH_RESPONSE_RAW_TEXT,
                PAR_STR_SUBTYPE_POINTER,
                0,
            ),
        }
    }
}

// --- 5b. `text_messenger_chatroom` header, avatar, typing indicator, prompt & message list proxy ---
#[repr(C, align(8))]
struct MandyChatData {
    header_label: u32,
    accept_prompt_label: u32,
    back_prompt_label: u32,
    group_member_count: i32,
    conversation_view_data_list: i32,
    _pad0: u32,
    icon_tex_id: u64,
    conversation_view_is_typing: u8,
    accept_prompt_visibility: u8,
    enable_inputs: u8,
    _pad1: [u8; 5],
}

#[repr(C, packed)]
struct MandyChatBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 9],
    m_header_label: ParMemberStringData,
    m_icon_tex: ParMemberStringData,
    m_is_typing: ParMemberSimpleData,
    m_group_count: ParMemberSimpleData,
    m_accept_label: ParMemberStringData,
    m_accept_vis: ParMemberSimpleData,
    m_back_label: ParMemberStringData,
    m_enable_inputs: ParMemberSimpleData,
    m_conv_view_list: ParMemberSimpleData,
}

impl MandyChatBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 9,
            rel_offsets: [
                core::mem::offset_of!(Self, m_header_label) as u16,
                core::mem::offset_of!(Self, m_icon_tex) as u16,
                core::mem::offset_of!(Self, m_is_typing) as u16,
                core::mem::offset_of!(Self, m_group_count) as u16,
                core::mem::offset_of!(Self, m_accept_label) as u16,
                core::mem::offset_of!(Self, m_accept_vis) as u16,
                core::mem::offset_of!(Self, m_back_label) as u16,
                core::mem::offset_of!(Self, m_enable_inputs) as u16,
                core::mem::offset_of!(Self, m_conv_view_list) as u16,
            ],
            m_header_label: ParMemberStringData::new(HASH_HEADER_LABEL, PAR_STR_SUBTYPE_HASH32, 0),
            m_icon_tex: ParMemberStringData::new(
                HASH_ICON_TILED_TEX_ID,
                PAR_STR_SUBTYPE_HASH64,
                0x0002,
            ),
            m_is_typing: ParMemberSimpleData::new(
                HASH_CONVERSATION_VIEW_IS_TYPING,
                PAR_TYPE_BOOL,
                0.0,
            ),
            m_group_count: ParMemberSimpleData::new(HASH_GROUP_MEMBER_COUNT, PAR_TYPE_INT32, 0.0),
            m_accept_label: ParMemberStringData::new(
                HASH_ACCEPT_PROMPT_LABEL,
                PAR_STR_SUBTYPE_HASH32,
                0,
            ),
            m_accept_vis: ParMemberSimpleData::new(
                HASH_ACCEPT_PROMPT_VISIBILITY,
                PAR_TYPE_BOOL,
                1.0,
            ),
            m_back_label: ParMemberStringData::new(
                HASH_BACK_PROMPT_LABEL,
                PAR_STR_SUBTYPE_HASH32,
                0,
            ),
            m_enable_inputs: ParMemberSimpleData::new(HASH_ENABLE_INPUTS, PAR_TYPE_BOOL, 1.0),
            m_conv_view_list: ParMemberSimpleData::new(
                HASH_CONVERSATION_VIEW_DATA_LIST,
                PAR_TYPE_INT32,
                1.0,
            ),
        }
    }
}

// --- 6. Parent root container (`IntimacyMandyRoot`) embedding all item structs as `PAR_TYPE_STRUCT` fields ---
#[repr(C, align(8))]
struct MandyRootData {
    contact: MandyContactData,
    conv: MandyConvData,
    chat: MandyChatData,
    msgs: [MandyMsgData; 4],
    bodies: [MandyBodyData; 4],
    resp0: MandyRespData,
    resp1: MandyRespData,
    image0: MandyImageData,
    media: MandyMediaData,
    story_convs: [MandyConvData; STORY_MALE_COUNT],
    jason_lucia_contact: MandyContactData,
    jason_lucia_conv: MandyConvData,
}

#[repr(C, packed)]
struct MandyRootBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 23],
    m_contact: ParMemberStructData,
    m_conv: ParMemberStructData,
    m_chat: ParMemberStructData,
    m_msg0: ParMemberStructData,
    m_msg1: ParMemberStructData,
    m_msg2: ParMemberStructData,
    m_msg3: ParMemberStructData,
    m_body0: ParMemberStructData,
    m_body1: ParMemberStructData,
    m_body2: ParMemberStructData,
    m_body3: ParMemberStructData,
    m_resp0: ParMemberStructData,
    m_resp1: ParMemberStructData,
    m_image0: ParMemberStructData,
    m_media: ParMemberStructData,
    m_story_convs: [ParMemberStructData; STORY_MALE_COUNT],
    m_jason_lucia_contact: ParMemberStructData,
    m_jason_lucia_conv: ParMemberStructData,
}

impl MandyRootBlob {
    const fn new() -> Self {
        let sv_base = core::mem::offset_of!(Self, m_story_convs);
        let ps_sz = core::mem::size_of::<ParMemberStructData>();
        Self {
            blob_flags: 0,
            member_count: 23,
            rel_offsets: [
                core::mem::offset_of!(Self, m_contact) as u16,
                core::mem::offset_of!(Self, m_conv) as u16,
                core::mem::offset_of!(Self, m_chat) as u16,
                core::mem::offset_of!(Self, m_msg0) as u16,
                core::mem::offset_of!(Self, m_msg1) as u16,
                core::mem::offset_of!(Self, m_msg2) as u16,
                core::mem::offset_of!(Self, m_msg3) as u16,
                core::mem::offset_of!(Self, m_body0) as u16,
                core::mem::offset_of!(Self, m_body1) as u16,
                core::mem::offset_of!(Self, m_body2) as u16,
                core::mem::offset_of!(Self, m_body3) as u16,
                core::mem::offset_of!(Self, m_resp0) as u16,
                core::mem::offset_of!(Self, m_resp1) as u16,
                core::mem::offset_of!(Self, m_image0) as u16,
                core::mem::offset_of!(Self, m_media) as u16,
                (sv_base + 0 * ps_sz) as u16,
                (sv_base + 1 * ps_sz) as u16,
                (sv_base + 2 * ps_sz) as u16,
                (sv_base + 3 * ps_sz) as u16,
                (sv_base + 4 * ps_sz) as u16,
                (sv_base + 5 * ps_sz) as u16,
                core::mem::offset_of!(Self, m_jason_lucia_contact) as u16,
                core::mem::offset_of!(Self, m_jason_lucia_conv) as u16,
            ],
            m_contact: ParMemberStructData::new_embedded(HASH_FIELD_CONTACT),
            m_conv: ParMemberStructData::new_embedded(HASH_FIELD_CONV),
            m_chat: ParMemberStructData::new_embedded(HASH_FIELD_CHAT),
            m_msg0: ParMemberStructData::new_embedded(HASH_FIELD_MSGS[0]),
            m_msg1: ParMemberStructData::new_embedded(HASH_FIELD_MSGS[1]),
            m_msg2: ParMemberStructData::new_embedded(HASH_FIELD_MSGS[2]),
            m_msg3: ParMemberStructData::new_embedded(HASH_FIELD_MSGS[3]),
            m_body0: ParMemberStructData::new_embedded(HASH_FIELD_BODIES[0]),
            m_body1: ParMemberStructData::new_embedded(HASH_FIELD_BODIES[1]),
            m_body2: ParMemberStructData::new_embedded(HASH_FIELD_BODIES[2]),
            m_body3: ParMemberStructData::new_embedded(HASH_FIELD_BODIES[3]),
            m_resp0: ParMemberStructData::new_embedded(HASH_FIELD_RESP0),
            m_resp1: ParMemberStructData::new_embedded(HASH_FIELD_RESP1),
            m_image0: ParMemberStructData::new_embedded(HASH_FIELD_IMAGE0),
            m_media: ParMemberStructData::new_embedded(HASH_FIELD_MEDIA),
            m_story_convs: [
                ParMemberStructData::new_embedded(HASH_FIELD_STORY_CONVS[0]),
                ParMemberStructData::new_embedded(HASH_FIELD_STORY_CONVS[1]),
                ParMemberStructData::new_embedded(HASH_FIELD_STORY_CONVS[2]),
                ParMemberStructData::new_embedded(HASH_FIELD_STORY_CONVS[3]),
                ParMemberStructData::new_embedded(HASH_FIELD_STORY_CONVS[4]),
                ParMemberStructData::new_embedded(HASH_FIELD_STORY_CONVS[5]),
            ],
            m_jason_lucia_contact: ParMemberStructData::new_embedded(
                HASH_FIELD_JASON_LUCIA_CONTACT,
            ),
            m_jason_lucia_conv: ParMemberStructData::new_embedded(HASH_FIELD_JASON_LUCIA_CONV),
        }
    }
}

const fn init_story_convs() -> [MandyConvData; STORY_MALE_COUNT] {
    let mut out = [MandyConvData {
        object_id: 0,
        header_label: 0,
        body_label: 0,
        _pad0: 0,
        icon_tex_id: 0,
        header_raw_text: core::ptr::null(),
        body_raw_text: core::ptr::null(),
        has_unread: 0,
        show_app_icon: 0,
        _pad1: [0; 6],
    }; STORY_MALE_COUNT];
    let mut i = 0;
    while i < STORY_MALE_COUNT {
        out[i] = MandyConvData {
            object_id: STORY_MALE_OBJ_ID_BASE + i as u32,
            header_label: TXT_STORY_MALE_NAME_BASE + i as u32,
            body_label: TXT_STORY_MALE_PREVIEW_BASE + i as u32,
            _pad0: 0,
            icon_tex_id: STORY_MALE_CONTACTS[i].avatar_tex_id,
            header_raw_text: STORY_MALE_CONTACTS[i].display_name_cstr.as_ptr(),
            body_raw_text: STORY_MALE_CONTACTS[i].preview_cstr.as_ptr(),
            has_unread: 1,
            show_app_icon: 0,
            _pad1: [0; 6],
        };
        i += 1;
    }
    out
}

// Compile-time ABI assertions against `game_scarlett_master.exe` 1.0.2.1
const _: () = {
    assert!(core::mem::size_of::<ParMemberSimpleData>() == 44);
    assert!(core::mem::offset_of!(ParMemberSimpleData, name_hash) == 0x18);
    assert!(core::mem::offset_of!(ParMemberSimpleData, par_type) == 0x1C);
    assert!(core::mem::size_of::<ParMemberStringData>() == 40);
    assert!(core::mem::offset_of!(ParMemberStringData, name_hash) == 0x18);
    assert!(core::mem::offset_of!(ParMemberStringData, par_subtype) == 0x1D);
    assert!(core::mem::size_of::<ParMemberStructData>() == 64);
    assert!(core::mem::offset_of!(ParMemberStructData, name_hash) == 0x18);
    assert!(core::mem::offset_of!(ParMemberStructData, par_type) == 0x1C);
    assert!(core::mem::offset_of!(ParMemberStructData, structure_ptr) == 0x24);
    assert!(core::mem::offset_of!(ParStructureStaticData<1>, blob_ptr) == 0x08);
    assert!(core::mem::offset_of!(ParStructureStaticData<1>, member_offsets) == 0x1A);
    assert!(core::mem::size_of::<PathDataContext>() == 0xE8);
    assert!(core::mem::offset_of!(PathDataContext, path) == 0x10);
    assert!(core::mem::offset_of!(UiDataModelPathBuf, hashes) == 0x10);
    assert!(core::mem::offset_of!(UiDataModelPathBuf, count) == 0xD0);
    assert!(core::mem::offset_of!(UiItemDesc, data_context) == 0x18);
    assert!(core::mem::offset_of!(UiItemDesc, template_hash) == 0x20);
    assert!(core::mem::offset_of!(UiItemDesc, is_selected) == 0x28);
    assert!(core::mem::size_of::<UiScriptEvent>() == 24);
    assert!(core::mem::size_of::<MandyImageData>() == 24);
    assert!(core::mem::offset_of!(MandyImageData, primary_txd) == 8);
    assert!(core::mem::offset_of!(MandyImageData, primary_txn) == 16);
    assert!(core::mem::size_of::<MandyMediaData>() == 40);
    assert!(core::mem::offset_of!(MandyMediaData, texture) == 32);
    assert!(core::mem::offset_of!(MandyMediaData, is_video) == 36);
};

// --- Static DataModel root instance & owning `SharedPtr16` handle ---
static ROOT_DATA: SyncCell<MandyRootData> = SyncCell::new(MandyRootData {
    contact: MandyContactData {
        object_id: MANDY_OBJ_ID,
        contact_name_label: HASH_LABEL_MANDY,
        contact_icon_tex_id: 0,
        new_contact_visible: 1,
        _pad: [0; 7],
    },
    conv: MandyConvData {
        object_id: MANDY_OBJ_ID,
        header_label: TXT_MANDY_DATE_NAME,
        body_label: TXT_PREVIEW_IDLE,
        _pad0: 0,
        icon_tex_id: 0,
        header_raw_text: RAW_MANDY_DATE_NAME.as_ptr(),
        body_raw_text: RAW_PREVIEW_IDLE.as_ptr(),
        has_unread: 1,
        show_app_icon: 0,
        _pad1: [0; 6],
    },
    chat: MandyChatData {
        header_label: HASH_LABEL_MANDY,
        accept_prompt_label: TXT_PROMPT_SEND,
        back_prompt_label: TXT_PROMPT_BACK,
        group_member_count: 0,
        conversation_view_data_list: 1,
        _pad0: 0,
        icon_tex_id: 0,
        conversation_view_is_typing: 0,
        accept_prompt_visibility: 1,
        enable_inputs: 1,
        _pad1: [0; 5],
    },
    msgs: [
        MandyMsgData::new(MANDY_MSG_UID_BASE, 1), // [0] Mandy opening text
        MandyMsgData::new(MANDY_MSG_UID_BASE + 1, 0), // [1] Jason outgoing invite
        MandyMsgData::new(MANDY_MSG_UID_BASE + 2, 1), // [2] Mandy typing / reply
        MandyMsgData::new(MANDY_MSG_UID_BASE + 3, 1), // [3] Reserved
    ],
    bodies: [
        MandyBodyData {
            primary_text: TXT_MSG_OPENING,
            _pad: 0,
            primary_raw_text: RAW_MSG_OPENING.as_ptr(),
        },
        MandyBodyData {
            primary_text: TXT_MSG_JASON_INVITE,
            _pad: 0,
            primary_raw_text: RAW_MSG_JASON_INVITE.as_ptr(),
        },
        MandyBodyData {
            primary_text: TXT_MSG_TYPING_STATUS,
            _pad: 0,
            primary_raw_text: RAW_MSG_TYPING.as_ptr(),
        },
        MandyBodyData {
            primary_text: TXT_MSG_MANDY_REPLY,
            _pad: 0,
            primary_raw_text: RAW_MSG_MANDY_REPLY.as_ptr(),
        },
    ],
    resp0: MandyRespData {
        uid: MANDY_RESP_INVITE_UID,
        response_text: TXT_RESP_INVITE,
        response_raw_text: RAW_RESP_INVITE.as_ptr(),
    },
    resp1: MandyRespData {
        uid: MANDY_RESP_PHOTO_UID,
        response_text: TXT_RESP_PHOTO,
        response_raw_text: RAW_RESP_PHOTO.as_ptr(),
    },
    image0: MandyImageData {
        primary_tiled_texture_id: 0,
        primary_txd: 0,
        primary_txn: 0,
        _pad: 0,
    },
    media: MandyMediaData {
        tiled_texture_id: 0,
        portrait_tiled_texture_id: 0,
        landscape_tiled_texture_id: 0,
        texture_dictionary: 0,
        texture: 0,
        is_video: 0,
        next_image_prompt_visible: 0,
        back_button_visible: 1,
        _pad: 0,
    },
    story_convs: init_story_convs(),
    jason_lucia_contact: MandyContactData {
        object_id: JASON_LUCIA_OBJ_ID,
        contact_name_label: TXT_JASON_LUCIA_NAME,
        contact_icon_tex_id: TEX_CONTACT_LUCIA_AVATAR,
        new_contact_visible: 1,
        _pad: [0; 7],
    },
    jason_lucia_conv: MandyConvData {
        object_id: JASON_LUCIA_OBJ_ID,
        header_label: TXT_JASON_LUCIA_DATE_NAME,
        body_label: TXT_JASON_LUCIA_PREVIEW,
        _pad0: 0,
        icon_tex_id: TEX_CONTACT_LUCIA_AVATAR,
        header_raw_text: RAW_LUCIA_DATE_NAME.as_ptr(),
        body_raw_text: RAW_LUCIA_PREVIEW.as_ptr(),
        has_unread: 1,
        show_app_icon: 0,
        _pad1: [0; 6],
    },
});

static CONTACT_BLOB: SyncCell<MandyContactBlob> = SyncCell::new(MandyContactBlob::new());
static CONV_BLOB: SyncCell<MandyConvBlob> = SyncCell::new(MandyConvBlob::new());
static CHAT_BLOB: SyncCell<MandyChatBlob> = SyncCell::new(MandyChatBlob::new());
static MSG_BLOB: SyncCell<MandyMsgBlob> = SyncCell::new(MandyMsgBlob::new());
static BODY_BLOB: SyncCell<MandyBodyBlob> = SyncCell::new(MandyBodyBlob::new());
static IMAGE_BLOB: SyncCell<MandyImageBlob> = SyncCell::new(MandyImageBlob::new());
static MEDIA_BLOB: SyncCell<MandyMediaBlob> = SyncCell::new(MandyMediaBlob::new());
static RESP_BLOB: SyncCell<MandyRespBlob> = SyncCell::new(MandyRespBlob::new());
static ROOT_BLOB: SyncCell<MandyRootBlob> = SyncCell::new(MandyRootBlob::new());

static CONTACT_STATIC: SyncCell<ParStructureStaticData<4>> =
    SyncCell::new(ParStructureStaticData {
        par_struct: 0,
        blob_ptr: 0,
        struct_name_hash: HASH_STRUCT_MANDY_CONTACT,
        struct_size: core::mem::size_of::<MandyContactData>() as u32,
        flags: 0x0180,
        member_offsets: [
            core::mem::offset_of!(MandyContactData, object_id) as u32,
            core::mem::offset_of!(MandyContactData, contact_name_label) as u32,
            core::mem::offset_of!(MandyContactData, contact_icon_tex_id) as u32,
            core::mem::offset_of!(MandyContactData, new_contact_visible) as u32,
        ],
    });

static CONV_STATIC: SyncCell<ParStructureStaticData<8>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: HASH_STRUCT_MANDY_CONV,
    struct_size: core::mem::size_of::<MandyConvData>() as u32,
    flags: 0x0180,
    member_offsets: [
        core::mem::offset_of!(MandyConvData, object_id) as u32,
        core::mem::offset_of!(MandyConvData, has_unread) as u32,
        core::mem::offset_of!(MandyConvData, icon_tex_id) as u32,
        core::mem::offset_of!(MandyConvData, header_label) as u32,
        core::mem::offset_of!(MandyConvData, header_raw_text) as u32,
        core::mem::offset_of!(MandyConvData, body_label) as u32,
        core::mem::offset_of!(MandyConvData, body_raw_text) as u32,
        core::mem::offset_of!(MandyConvData, show_app_icon) as u32,
    ],
});

static MSG_STATIC: SyncCell<ParStructureStaticData<7>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: 0x5B4A_91C2, // unique parStructure hash for MandyMsgData
    struct_size: core::mem::size_of::<MandyMsgData>() as u32,
    flags: 0x0180,
    member_offsets: [
        core::mem::offset_of!(MandyMsgData, uid) as u32,
        core::mem::offset_of!(MandyMsgData, show_sender) as u32,
        core::mem::offset_of!(MandyMsgData, sender_name) as u32,
        core::mem::offset_of!(MandyMsgData, sender_color_index) as u32,
        core::mem::offset_of!(MandyMsgData, sender_tex_id) as u32,
        core::mem::offset_of!(MandyMsgData, is_end_of_block) as u32,
        core::mem::offset_of!(MandyMsgData, dynamic_content_list_stub) as u32,
    ],
});

static BODY_STATIC: SyncCell<ParStructureStaticData<2>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: 0x5B4A_91C3, // unique parStructure hash for MandyBodyData
    struct_size: core::mem::size_of::<MandyBodyData>() as u32,
    flags: 0x0180,
    member_offsets: [
        core::mem::offset_of!(MandyBodyData, primary_text) as u32,
        core::mem::offset_of!(MandyBodyData, primary_raw_text) as u32,
    ],
});

static IMAGE_STATIC: SyncCell<ParStructureStaticData<3>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: HASH_STRUCT_MANDY_IMAGE,
    struct_size: core::mem::size_of::<MandyImageData>() as u32,
    flags: 0x0180,
    member_offsets: [
        core::mem::offset_of!(MandyImageData, primary_tiled_texture_id) as u32,
        core::mem::offset_of!(MandyImageData, primary_txd) as u32,
        core::mem::offset_of!(MandyImageData, primary_txn) as u32,
    ],
});

static MEDIA_STATIC: SyncCell<ParStructureStaticData<8>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: HASH_STRUCT_MANDY_MEDIA,
    struct_size: core::mem::size_of::<MandyMediaData>() as u32,
    flags: 0x0180,
    member_offsets: [
        core::mem::offset_of!(MandyMediaData, tiled_texture_id) as u32,
        core::mem::offset_of!(MandyMediaData, portrait_tiled_texture_id) as u32,
        core::mem::offset_of!(MandyMediaData, landscape_tiled_texture_id) as u32,
        core::mem::offset_of!(MandyMediaData, texture_dictionary) as u32,
        core::mem::offset_of!(MandyMediaData, texture) as u32,
        core::mem::offset_of!(MandyMediaData, is_video) as u32,
        core::mem::offset_of!(MandyMediaData, next_image_prompt_visible) as u32,
        core::mem::offset_of!(MandyMediaData, back_button_visible) as u32,
    ],
});

static RESP_STATIC: SyncCell<ParStructureStaticData<3>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: HASH_STRUCT_MANDY_RESP,
    struct_size: core::mem::size_of::<MandyRespData>() as u32,
    flags: 0x0180,
    member_offsets: [
        core::mem::offset_of!(MandyRespData, uid) as u32,
        core::mem::offset_of!(MandyRespData, response_text) as u32,
        core::mem::offset_of!(MandyRespData, response_raw_text) as u32,
    ],
});

static CHAT_STATIC: SyncCell<ParStructureStaticData<9>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: HASH_STRUCT_MANDY_CHAT,
    struct_size: core::mem::size_of::<MandyChatData>() as u32,
    flags: 0x0180,
    member_offsets: [
        core::mem::offset_of!(MandyChatData, header_label) as u32,
        core::mem::offset_of!(MandyChatData, icon_tex_id) as u32,
        core::mem::offset_of!(MandyChatData, conversation_view_is_typing) as u32,
        core::mem::offset_of!(MandyChatData, group_member_count) as u32,
        core::mem::offset_of!(MandyChatData, accept_prompt_label) as u32,
        core::mem::offset_of!(MandyChatData, accept_prompt_visibility) as u32,
        core::mem::offset_of!(MandyChatData, back_prompt_label) as u32,
        core::mem::offset_of!(MandyChatData, enable_inputs) as u32,
        core::mem::offset_of!(MandyChatData, conversation_view_data_list) as u32,
    ],
});

static ROOT_STATIC: SyncCell<ParStructureStaticData<23>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: HASH_ROOT_MANDY,
    struct_size: core::mem::size_of::<MandyRootData>() as u32,
    flags: 0x0180,
    member_offsets: [
        core::mem::offset_of!(MandyRootData, contact) as u32,
        core::mem::offset_of!(MandyRootData, conv) as u32,
        core::mem::offset_of!(MandyRootData, chat) as u32,
        (core::mem::offset_of!(MandyRootData, msgs) + 0 * core::mem::size_of::<MandyMsgData>())
            as u32,
        (core::mem::offset_of!(MandyRootData, msgs) + 1 * core::mem::size_of::<MandyMsgData>())
            as u32,
        (core::mem::offset_of!(MandyRootData, msgs) + 2 * core::mem::size_of::<MandyMsgData>())
            as u32,
        (core::mem::offset_of!(MandyRootData, msgs) + 3 * core::mem::size_of::<MandyMsgData>())
            as u32,
        (core::mem::offset_of!(MandyRootData, bodies) + 0 * core::mem::size_of::<MandyBodyData>())
            as u32,
        (core::mem::offset_of!(MandyRootData, bodies) + 1 * core::mem::size_of::<MandyBodyData>())
            as u32,
        (core::mem::offset_of!(MandyRootData, bodies) + 2 * core::mem::size_of::<MandyBodyData>())
            as u32,
        (core::mem::offset_of!(MandyRootData, bodies) + 3 * core::mem::size_of::<MandyBodyData>())
            as u32,
        core::mem::offset_of!(MandyRootData, resp0) as u32,
        core::mem::offset_of!(MandyRootData, resp1) as u32,
        core::mem::offset_of!(MandyRootData, image0) as u32,
        core::mem::offset_of!(MandyRootData, media) as u32,
        (core::mem::offset_of!(MandyRootData, story_convs)
            + 0 * core::mem::size_of::<MandyConvData>()) as u32,
        (core::mem::offset_of!(MandyRootData, story_convs)
            + 1 * core::mem::size_of::<MandyConvData>()) as u32,
        (core::mem::offset_of!(MandyRootData, story_convs)
            + 2 * core::mem::size_of::<MandyConvData>()) as u32,
        (core::mem::offset_of!(MandyRootData, story_convs)
            + 3 * core::mem::size_of::<MandyConvData>()) as u32,
        (core::mem::offset_of!(MandyRootData, story_convs)
            + 4 * core::mem::size_of::<MandyConvData>()) as u32,
        (core::mem::offset_of!(MandyRootData, story_convs)
            + 5 * core::mem::size_of::<MandyConvData>()) as u32,
        core::mem::offset_of!(MandyRootData, jason_lucia_contact) as u32,
        core::mem::offset_of!(MandyRootData, jason_lucia_conv) as u32,
    ],
});

static OWN_ROOT_SP: SyncCell<SharedPtr16> = SyncCell::new(SharedPtr16 { ptr: 0, ctrl: 0 });

// =================================================================================================
// DataModel registration & notification helpers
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

/// Read-only probe of `g_UIDataModelMgr`'s SwissTable (`+0x18` group_count, `+0x20` groups ptr,
/// `0x190`-byte groups: 16 ctrl bytes + 16x24B entries `{ u32 hash, u32 pad, usize iface_ptr, usize ctrl_ptr }`).
fn find_root_in_swisstable_readonly(ui_mgr: usize, root_hash: u32) -> Option<(usize, i32)> {
    let group_count = unsafe { rd::<u32>(ui_mgr + 0x18)? };
    let groups_ptr = unsafe { rd::<usize>(ui_mgr + 0x20)? };
    if group_count == 0 || !is_valid_ptr(groups_ptr) {
        return None;
    }
    let mask = group_count.wrapping_sub(1);
    let tag = (root_hash & 0x7F) as u8;
    let mut g = (root_hash >> 7) & mask;
    for _ in 0..group_count.min(4096) {
        let g_addr = groups_ptr + (g as usize) * 0x190;
        let ctrl = unsafe { rd::<[u8; 16]>(g_addr)? };
        for slot in 0..16usize {
            if ctrl[slot] == tag {
                let entry_addr = g_addr + 0x10 + slot * 0x18;
                if unsafe { rd::<u32>(entry_addr) } == Some(root_hash) {
                    let iface = unsafe { rd::<usize>(entry_addr + 0x08).unwrap_or(0) };
                    let cb = unsafe { rd::<usize>(entry_addr + 0x10).unwrap_or(0) };
                    let strong = if is_valid_ptr(cb) {
                        unsafe { rd::<i32>(cb + 0x08).unwrap_or(-1) }
                    } else {
                        -1
                    };
                    return Some((iface, strong));
                }
            }
        }
        if ctrl.contains(&0x80) {
            return None;
        }
        g = g.wrapping_add(1) & mask;
    }
    None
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

    // Increment strong refcount (`ctrl + 8`) before passing to `RegisterRoot`, which decrements it.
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

/// Registers our native Mandy DataModel roots once on the game's UI thread.
fn ensure_registered_ui_thread() -> bool {
    if REGISTERED.load(Ordering::Acquire) {
        return true;
    }
    let b = base();
    if b == 0 {
        return false;
    }
    let Some(ui_mgr) = get_ui_datamodel_mgr(b) else {
        if !LOGGED_REG_FAIL.swap(true, Ordering::Relaxed) {
            tracing::warn!(
                "intimacy/phone: ensure_registered_ui_thread deferred (g_UIDataModelMgr not ready)"
            );
        }
        return false;
    };
    let Some(par_mgr) = (unsafe { rd::<usize>(b + RVA_PAR_MANAGER_PTR) }) else {
        return false;
    };
    if !is_valid_ptr(par_mgr) {
        if !LOGGED_REG_FAIL.swap(true, Ordering::Relaxed) {
            tracing::warn!(
                "intimacy/phone: ensure_registered_ui_thread deferred (parManager null)"
            );
        }
        return false;
    }
    let rw_attr_ptr = b + RVA_PAR_ATTR_BINDING_RW;
    if unsafe { rd::<usize>(rw_attr_ptr) } != Some(b + RVA_PAR_ATTR_BINDING_RW_VTABLE) {
        if !LOGGED_REG_FAIL.swap(true, Ordering::Relaxed) {
            tracing::warn!(
                "intimacy/phone: ensure_registered_ui_thread failed (rw_attr vtable mismatch)"
            );
        }
        return false;
    }
    if REGISTERING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return REGISTERED.load(Ordering::Acquire);
    }

    unsafe {
        let hash64: unsafe extern "win64" fn(u32, *const i8) -> u64 =
            core::mem::transmute(b + RVA_HASH64_NS);
        let mandy_avatar = {
            let h = hash64(2, c"CONTACT_MANDY".as_ptr());
            if h != 0 {
                h
            } else {
                hash64(2, c"CONTACT_DEFAULT".as_ptr())
            }
        };
        MANDY_AVATAR_TEX_ID.store(mandy_avatar, Ordering::Release);

        let root = &mut *ROOT_DATA.get();
        let mandy_name = active_mandy_name_label();
        root.contact.contact_name_label = mandy_name;
        if root.chat.header_label == HASH_LABEL_MANDY {
            root.chat.header_label = mandy_name;
        }
        for message in &mut root.msgs {
            if message.sender_name == HASH_LABEL_MANDY {
                message.sender_name = mandy_name;
            }
        }
        localize_default_raw(&mut root.conv.header_raw_text, RAW_MANDY_DATE_NAME);
        localize_default_raw(&mut root.conv.body_raw_text, RAW_PREVIEW_IDLE);
        localize_default_raw(&mut root.bodies[0].primary_raw_text, RAW_MSG_OPENING);
        localize_default_raw(&mut root.bodies[1].primary_raw_text, RAW_MSG_JASON_INVITE);
        localize_default_raw(&mut root.bodies[2].primary_raw_text, RAW_MSG_TYPING);
        localize_default_raw(&mut root.bodies[3].primary_raw_text, RAW_MSG_MANDY_REPLY);
        localize_default_raw(&mut root.resp0.response_raw_text, RAW_RESP_INVITE);
        localize_default_raw(&mut root.resp1.response_raw_text, RAW_RESP_PHOTO);
        for (conversation, contact) in root.story_convs.iter_mut().zip(STORY_MALE_CONTACTS.iter()) {
            localize_default_raw(&mut conversation.header_raw_text, contact.display_name_cstr);
            localize_default_raw(&mut conversation.body_raw_text, contact.preview_cstr);
        }
        localize_default_raw(
            &mut root.jason_lucia_conv.header_raw_text,
            RAW_LUCIA_DATE_NAME,
        );
        localize_default_raw(&mut root.jason_lucia_conv.body_raw_text, RAW_LUCIA_PREVIEW);
        root.contact.contact_icon_tex_id = mandy_avatar;
        root.conv.icon_tex_id = mandy_avatar;
        if ACTIVE_ESCORT_IDX.load(Ordering::Acquire) < 0 {
            root.chat.icon_tex_id = mandy_avatar;
            for m in root.msgs.iter_mut() {
                m.sender_tex_id = mandy_avatar;
            }
        }

        let Some(contact_ps) = register_par_structure(
            b,
            CONTACT_STATIC.get(),
            CONTACT_BLOB.get() as *mut u8,
            rw_attr_ptr,
        ) else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };
        let Some(conv_ps) = register_par_structure(
            b,
            CONV_STATIC.get(),
            CONV_BLOB.get() as *mut u8,
            rw_attr_ptr,
        ) else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };
        let Some(chat_ps) = register_par_structure(
            b,
            CHAT_STATIC.get(),
            CHAT_BLOB.get() as *mut u8,
            rw_attr_ptr,
        ) else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };
        let Some(msg_ps) =
            register_par_structure(b, MSG_STATIC.get(), MSG_BLOB.get() as *mut u8, rw_attr_ptr)
        else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };
        let Some(body_ps) = register_par_structure(
            b,
            BODY_STATIC.get(),
            BODY_BLOB.get() as *mut u8,
            rw_attr_ptr,
        ) else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };
        let Some(image_ps) = register_par_structure(
            b,
            IMAGE_STATIC.get(),
            IMAGE_BLOB.get() as *mut u8,
            rw_attr_ptr,
        ) else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };
        let Some(media_ps) = register_par_structure(
            b,
            MEDIA_STATIC.get(),
            MEDIA_BLOB.get() as *mut u8,
            rw_attr_ptr,
        ) else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };
        let Some(resp_ps) = register_par_structure(
            b,
            RESP_STATIC.get(),
            RESP_BLOB.get() as *mut u8,
            rw_attr_ptr,
        ) else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };

        // Patch embedded `structure_ptr` (+0x24) on each `ParMemberStructData` in `ROOT_BLOB` before registration.
        let rb = ROOT_BLOB.get();
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_contact.structure_ptr),
            contact_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_conv.structure_ptr),
            conv_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_chat.structure_ptr),
            chat_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_msg0.structure_ptr),
            msg_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_msg1.structure_ptr),
            msg_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_msg2.structure_ptr),
            msg_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_msg3.structure_ptr),
            msg_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_body0.structure_ptr),
            body_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_body1.structure_ptr),
            body_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_body2.structure_ptr),
            body_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_body3.structure_ptr),
            body_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_resp0.structure_ptr),
            resp_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_resp1.structure_ptr),
            resp_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_image0.structure_ptr),
            image_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_media.structure_ptr),
            media_ps as u64,
        );
        for i in 0..STORY_MALE_COUNT {
            core::ptr::write_unaligned(
                core::ptr::addr_of_mut!((*rb).m_story_convs[i].structure_ptr),
                conv_ps as u64,
            );
        }
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_jason_lucia_contact.structure_ptr),
            contact_ps as u64,
        );
        core::ptr::write_unaligned(
            core::ptr::addr_of_mut!((*rb).m_jason_lucia_conv.structure_ptr),
            conv_ps as u64,
        );

        let Some(root_ps) =
            register_par_structure(b, ROOT_STATIC.get(), rb as *mut u8, rw_attr_ptr)
        else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };

        let ok = bind_and_register_node(
            b,
            ui_mgr,
            HASH_ROOT_MANDY,
            root_ps,
            ROOT_DATA.get() as usize,
            OWN_ROOT_SP.get(),
        );

        if ok {
            REGISTERED.store(true, Ordering::Release);
            let owner_tid = rd::<u64>(ui_mgr + 0x08).unwrap_or(0);
            let root_members = rd::<u16>(root_ps + 0x28).unwrap_or(0);
            let contact_members = rd::<u16>(contact_ps + 0x28).unwrap_or(0);
            let conv_members = rd::<u16>(conv_ps + 0x28).unwrap_or(0);
            let sw_root = find_root_in_swisstable_readonly(ui_mgr, HASH_ROOT_MANDY);
            tracing::info!(
                "intimacy/phone: registered IntimacyMandyRoot (avatar={mandy_avatar:#018x}, ui_owner_tid={owner_tid:#x}, members=root:{root_members}/contact:{contact_members}/conv:{conv_members}, swiss_root={sw_root:?})"
            );
        } else {
            tracing::warn!("intimacy/phone: partial failure registering Mandy DataModel roots");
        }
    }

    REGISTERING.store(false, Ordering::Release);
    REGISTERED.load(Ordering::Acquire)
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
// UI Item Creator helpers (`0x14100C570`, `0x14100C610`, `0x141998390`, `0x14230EAA0`)
// =================================================================================================

/// Queries `IUIDataModelNode::GetPath` (`vtable[+0x80]`, `0x14153FDA0`) on `source_node`.
unsafe fn read_node_path(node: usize) -> Option<(u32, u32, u32, i32)> {
    if !is_valid_ptr(node) {
        return None;
    }
    let vt = unsafe { rd::<usize>(node)? };
    if !is_valid_ptr(vt) {
        return None;
    }
    let get_path_fn = unsafe { rd::<usize>(vt + 0x80)? };
    if !is_valid_ptr(get_path_fn) {
        return None;
    }
    let mut buf = UiDataModelPathBuf::empty();
    let f: unsafe extern "win64" fn(usize, *mut UiDataModelPathBuf) =
        unsafe { core::mem::transmute(get_path_fn) };
    unsafe { f(node, &mut buf) };
    if buf.count >= 3 {
        Some((buf.hashes[0], buf.hashes[1], buf.hashes[2], buf.count))
    } else if buf.count == 2 {
        Some((buf.hashes[0], buf.hashes[1], 0, 2))
    } else if buf.count == 1 {
        Some((buf.hashes[0], 0, 0, 1))
    } else {
        None
    }
}

/// Resolves `target_container` from `target_ui_obj` using the exact `0x14100C58B..0x14100C599` sequence.
unsafe fn query_target_container(b: usize, target_ui_obj: usize) -> Option<usize> {
    if !is_valid_ptr(target_ui_obj) {
        return None;
    }
    let mut iface_id = 0u32;
    let get_iface: unsafe extern "win64" fn(*mut u32) =
        unsafe { core::mem::transmute(b + RVA_UI_GET_CONTAINER_IFACE_ID) };
    unsafe { get_iface(&mut iface_id) };
    let vt = unsafe { rd::<usize>(target_ui_obj)? };
    if !is_valid_ptr(vt) {
        return None;
    }
    let qi = unsafe { rd::<usize>(vt + 8)? };
    if !is_valid_ptr(qi) {
        return None;
    }
    let qi_fn: unsafe extern "win64" fn(usize, *const u32) -> usize =
        unsafe { core::mem::transmute(qi) };
    let container = unsafe { qi_fn(target_ui_obj, &iface_id) };
    is_valid_ptr(container).then_some(container)
}

/// Read-only probe of `creator`'s `DataTemplates` SwissTable (`0x14230EAA0` layout:
/// `table = [creator + 0x20]`, `groups_count = [table + 0x18]`, `groups = [table + 0x20]`,
/// 16-slot groups of stride `0x90` with 8-byte `(key: u32, prefab: u32)` entries at `+0x10`).
unsafe fn template_table_contains(creator: usize, key: u32) -> bool {
    let Some(table) = (unsafe { rd::<usize>(creator + 0x20) }).filter(|&p| is_valid_ptr(p)) else {
        return false;
    };
    let group_count = unsafe { rd::<u32>(table + 0x18).unwrap_or(0) };
    if group_count == 0 || !group_count.is_power_of_two() {
        return false;
    }
    let Some(groups) = (unsafe { rd::<usize>(table + 0x20) }).filter(|&p| is_valid_ptr(p)) else {
        return false;
    };
    let mask = group_count - 1;
    let tag = (key & 0x7F) as u8;
    let mut g = (key >> 7) & mask;
    for _ in 0..group_count.min(64) {
        let g_addr = groups + (g as usize) * 0x90;
        let Some(ctrl) = (unsafe { rd::<[u8; 16]>(g_addr) }) else {
            return false;
        };
        let mut has_empty = false;
        for slot in 0..16 {
            let b = ctrl[slot];
            if b == tag {
                if unsafe { rd::<u32>(g_addr + 0x10 + slot * 8) } == Some(key) {
                    return true;
                }
            } else if (b as i8) < 0 {
                has_empty = true;
            }
        }
        if has_empty {
            return false;
        }
        g = (g + 1) & mask;
    }
    false
}

/// Picks whichever of `(ci_hash, cs_hash)` exists in `creator`'s live `DataTemplates` SwissTable.
unsafe fn pick_template_hash(creator: usize, ci_hash: u32, cs_hash: u32) -> u32 {
    if unsafe { template_table_contains(creator, ci_hash) } {
        ci_hash
    } else if unsafe { template_table_contains(creator, cs_hash) } {
        cs_hash
    } else {
        // Default to CI_JOAAT (`atHashString` namespace 0), matching `atHashStringNamespace::Hash(0, s)`.
        ci_hash
    }
}

#[inline]
fn is_mandy_chatroom_prop(prop_hash: u32) -> bool {
    matches!(
        prop_hash,
        HASH_HEADER_LABEL
            | HASH_ICON_TILED_TEX_ID
            | HASH_CONVERSATION_VIEW_IS_TYPING
            | HASH_GROUP_MEMBER_COUNT
            | HASH_ACCEPT_PROMPT_LABEL
            | HASH_ACCEPT_PROMPT_VISIBILITY
            | HASH_BACK_PROMPT_LABEL
            | HASH_ENABLE_INPUTS
            | HASH_CONVERSATION_VIEW_DATA_LIST
    )
}

#[inline]
fn is_mandy_media_prop(prop_hash: u32) -> bool {
    matches!(
        prop_hash,
        HASH_MEDIA_MODAL_TILED_TEXTURE_ID
            | HASH_MEDIA_MODAL_PORTRAIT_TILED_TEXTURE_ID
            | HASH_MEDIA_MODAL_LANDSCAPE_TILED_TEXTURE_ID
            | HASH_MEDIA_MODAL_TEXTURE_DICTIONARY
            | HASH_MEDIA_MODAL_TEXTURE
            | HASH_IS_MEDIA_VIDEO
            | HASH_NEXT_IMAGE_PROMPT_VISIBLE
            | HASH_MEDIA_MODAL_BACK_BUTTON_VISIBLE
    )
}

fn sync_chat_header_props(is_typing: bool, accept_visible: bool) {
    let escort_idx = ACTIVE_ESCORT_IDX.load(Ordering::Acquire);
    unsafe {
        let root = &mut *ROOT_DATA.get();
        if let Some(partner) = active_partner_info(escort_idx) {
            root.chat.header_label = partner.name_label_hash;
            root.chat.icon_tex_id = partner.portrait_tex_id;
        } else {
            root.chat.header_label = active_mandy_name_label();
            let mandy_tex = MANDY_AVATAR_TEX_ID.load(Ordering::Acquire);
            if mandy_tex != 0 {
                root.chat.icon_tex_id = mandy_tex;
            }
        }
        root.chat.group_member_count = 0;
        root.chat.conversation_view_is_typing = u8::from(is_typing);
        root.chat.accept_prompt_label = TXT_PROMPT_SEND;
        root.chat.accept_prompt_visibility = u8::from(accept_visible);
        root.chat.back_prompt_label = TXT_PROMPT_BACK;
        root.chat.enable_inputs = 1;
    }
    notify_datamodel_property(&[
        HASH_ROOT_MANDY,
        HASH_FIELD_CHAT,
        HASH_CONVERSATION_VIEW_IS_TYPING,
    ]);
    notify_datamodel_property(&[
        HASH_ROOT_MANDY,
        HASH_FIELD_CHAT,
        HASH_ACCEPT_PROMPT_VISIBILITY,
    ]);
}

fn sync_media_modal_props(texture_id: u64, texture_name_hash: u32) {
    unsafe {
        let media = &mut (*ROOT_DATA.get()).media;
        media.tiled_texture_id = texture_id;
        media.portrait_tiled_texture_id = texture_id;
        media.landscape_tiled_texture_id = 0;
        media.texture_dictionary = texture_id;
        media.texture = texture_name_hash;
        media.is_video = 0;
        media.next_image_prompt_visible = 0;
        media.back_button_visible = 1;
    }
    for prop in [
        HASH_MEDIA_MODAL_TILED_TEXTURE_ID,
        HASH_MEDIA_MODAL_PORTRAIT_TILED_TEXTURE_ID,
        HASH_MEDIA_MODAL_LANDSCAPE_TILED_TEXTURE_ID,
        HASH_MEDIA_MODAL_TEXTURE_DICTIONARY,
        HASH_MEDIA_MODAL_TEXTURE,
        HASH_IS_MEDIA_VIDEO,
        HASH_NEXT_IMAGE_PROMPT_VISIBLE,
        HASH_MEDIA_MODAL_BACK_BUTTON_VISIBLE,
    ] {
        notify_datamodel_property(&[HASH_ROOT_MANDY, HASH_FIELD_MEDIA, prop]);
    }
}

/// Detour of `UIDataModelPath::Canonicalize(path_buf: *mut UiDataModelPathBuf)` (`0x141911CB0`).
pub unsafe extern "win64" fn hook_ui_datamodel_path_canonicalize(path_ptr: usize) {
    let orig = ORIG_UI_DATAMODEL_PATH_CANONICALIZE.load(Ordering::Acquire);
    if orig != 0 {
        let f: unsafe extern "win64" fn(usize) = unsafe { core::mem::transmute(orig) };
        unsafe { f(path_ptr) };
    }
    if unsafe { crate::ui::phone::fappages::maybe_redirect_news_path(path_ptr) } {
        return;
    }
    if unsafe { crate::ui::phone::pester::maybe_redirect_dating_path(path_ptr) } {
        return;
    }
    let chat_allowed = should_expose_mandy() || is_escort_chat_active();
    if !MANDY_CHAT_OPEN.load(Ordering::Acquire) || !chat_allowed || !is_valid_ptr(path_ptr) {
        return;
    }
    let Some(span_ptr) = (unsafe { rd::<usize>(path_ptr) }) else {
        return;
    };
    let Some(span_len) = (unsafe { rd::<usize>(path_ptr + 0x08) }) else {
        return;
    };
    if span_len != 2 || !is_valid_ptr(span_ptr) {
        return;
    }
    let Some(h0) = (unsafe { rd::<u32>(span_ptr) }) else {
        return;
    };
    if h0 != HASH_UI_TEXT_MESSENGER_APP {
        return;
    }
    let Some(h1) = (unsafe { rd::<u32>(span_ptr + 4) }) else {
        return;
    };
    if !(is_mandy_chatroom_prop(h1) || is_mandy_media_prop(h1)) || !ensure_registered_ui_thread() {
        return;
    }
    let (field, depth) = if is_mandy_media_prop(h1) {
        (HASH_FIELD_MEDIA, 3)
    } else {
        (HASH_FIELD_CHAT, 3)
    };

    unsafe {
        let hashes_ptr = (path_ptr + 0x10) as *mut u32;
        core::ptr::write(hashes_ptr.add(0), HASH_ROOT_MANDY);
        core::ptr::write(hashes_ptr.add(1), field);
        core::ptr::write(hashes_ptr.add(2), h1);
        core::ptr::write(path_ptr as *mut usize, hashes_ptr as usize);
        core::ptr::write((path_ptr + 0x08) as *mut usize, depth);
        core::ptr::write((path_ptr + 0xD0) as *mut i32, depth as i32);
    }

    if LOGGED_CHAT_REDIRECTS.load(Ordering::Relaxed) < 24 {
        LOGGED_CHAT_REDIRECTS.fetch_add(1, Ordering::Relaxed);
        tracing::info!(
            "intimacy/phone: routed UiTextMessengerApp.{h1:#010x} -> IntimacyMandyRoot field={field:#010x}"
        );
    }
}

/// Instantiates a native prefab item bound to `[IntimacyMandyRoot, field_hash]` and inserts it into
/// `target_container` at `index` using Rockstar's own `CreateAndInsertUIItem` (`0x141998390`).
unsafe fn insert_native_ui_item_ex(
    b: usize,
    creator: usize,
    target_container: usize,
    field_hash: u32,
    template_hash: u32,
    index: u32,
    is_selected: u8,
) {
    let mut ctx = PathDataContext {
        vtable: b + RVA_UI_PATH_DATA_CONTEXT_VTABLE,
        refcount: 1,
        _pad: 0,
        path: UiDataModelPathBuf::pair(HASH_ROOT_MANDY, field_hash),
    };
    ctx.path.fix_span_ptr();

    let desc = UiItemDesc {
        _unused: [0; 3],
        data_context: (&ctx as *const PathDataContext) as usize,
        template_hash,
        _pad: 0,
        is_selected,
        _pad2: [0; 7],
    };

    let create_item: unsafe extern "win64" fn(usize, usize, *const UiItemDesc, u32) =
        unsafe { core::mem::transmute(b + RVA_UI_ITEM_CREATOR_CREATE_ITEM) };
    unsafe { create_item(creator, target_container, &desc, index) };
}

#[inline]
unsafe fn insert_native_ui_item(
    b: usize,
    creator: usize,
    target_container: usize,
    field_hash: u32,
    template_hash: u32,
    index: u32,
) {
    unsafe {
        insert_native_ui_item_ex(
            b,
            creator,
            target_container,
            field_hash,
            template_hash,
            index,
            0,
        )
    };
}

unsafe fn clear_ui_items(b: usize, creator: usize, target_container: usize) {
    let clear: unsafe extern "win64" fn(usize, usize) =
        unsafe { core::mem::transmute(b + RVA_UI_ITEM_CREATOR_CLEAR_ITEMS) };
    unsafe { clear(creator, target_container) };
}

/// Populates Mandy's native WhatUp! chatroom (`IntimacyMandyRoot._chat._conversationViewDataList`) with
/// Rockstar's own `IncomingMessage`, `OutgoingMessage`, and selectable `Response` prefabs.
unsafe fn populate_mandy_chatroom(b: usize, creator: usize, container: usize) {
    unsafe { clear_ui_items(b, creator, container) };
    let tpl_in = unsafe { pick_template_hash(creator, HASH_TPL_INCOMING_CI, HASH_TPL_INCOMING_CS) };
    let tpl_out =
        unsafe { pick_template_hash(creator, HASH_TPL_OUTGOING_CI, HASH_TPL_OUTGOING_CS) };
    let tpl_resp =
        unsafe { pick_template_hash(creator, HASH_TPL_RESPONSE_CI, HASH_TPL_RESPONSE_CS) };

    let raw_state = ChatState::from_u8(CHAT_STATE.load(Ordering::Acquire));
    let escort_idx = ACTIVE_ESCORT_IDX.load(Ordering::Acquire);
    let partner = active_partner_info(escort_idx);
    let photo_available = active_partner_photo_count(escort_idx) != 0;
    let photo_tex_id = ACTIVE_PHOTO_TEX_ID.load(Ordering::Acquire);
    let photo_binding = active_partner_photo_binding(escort_idx, photo_tex_id);
    let state = effective_chat_state(raw_state, photo_available, photo_tex_id);
    let (
        lbl_open,
        raw_open,
        lbl_resp,
        raw_resp,
        lbl_jason,
        raw_jason,
        lbl_reply,
        raw_reply,
        lbl_again,
        raw_again,
    ) = if let Some(ref p) = partner {
        let near_crib = local_player_ped()
            .and_then(crate::runtime::rva::entity_world_pos)
            .is_some_and(|pos| {
                crate::interaction::companion::select_spawn_mode_live(pos)
                    == crate::interaction::companion::SpawnMode::WalkUpAtJasonsCrib
            });
        let reply_cstr = if near_crib {
            p.chat_reply_crib_cstr
        } else {
            p.chat_reply_spot_cstr
        };
        (
            TXT_ESCORT_OPENING,
            localized_raw(p.profile_detail_cstr.unwrap_or(p.chat_opening_cstr)),
            TXT_ESCORT_RESP,
            localized_raw(p.chat_resp_cstr),
            TXT_ESCORT_JASON_MSG,
            localized_raw(p.chat_jason_cstr),
            TXT_ESCORT_REPLY,
            localized_raw(reply_cstr),
            TXT_ESCORT_RESP_AGAIN,
            localized_raw(p.chat_resp_again_cstr),
        )
    } else {
        (
            TXT_MSG_OPENING,
            localized_raw(RAW_MSG_OPENING),
            TXT_RESP_INVITE,
            localized_raw(RAW_RESP_INVITE),
            TXT_MSG_JASON_INVITE,
            localized_raw(RAW_MSG_JASON_INVITE),
            TXT_MSG_MANDY_REPLY,
            localized_raw(RAW_MSG_MANDY_REPLY),
            TXT_RESP_INVITE_AGAIN,
            localized_raw(RAW_RESP_INVITE_AGAIN),
        )
    };
    // The title renders this list in reverse vertical order, so insert newest-first.
    let mut idx = 0u32;
    match state {
        ChatState::ReadyToInvite => unsafe {
            let root = &mut *ROOT_DATA.get();
            if photo_available {
                root.resp1.response_text = TXT_RESP_PHOTO;
                root.resp1.response_raw_text = localized_raw(RAW_RESP_PHOTO);
                insert_native_ui_item_ex(b, creator, container, HASH_FIELD_RESP1, tpl_resp, idx, 0);
                idx += 1;
            }
            root.resp0.response_text = lbl_resp;
            root.resp0.response_raw_text = raw_resp;
            insert_native_ui_item_ex(b, creator, container, HASH_FIELD_RESP0, tpl_resp, idx, 1);
            idx += 1;
            root.bodies[0].primary_text = lbl_open;
            root.bodies[0].primary_raw_text = raw_open;
            insert_native_ui_item(b, creator, container, HASH_FIELD_MSGS[0], tpl_in, idx);
            if let Some(partner) = partner
                .as_ref()
                .filter(|p| p.profile_detail_cstr.is_some() && p.portrait_tex_id != 0)
            {
                idx += 1;
                let (texture, name) =
                    active_partner_photo_binding(escort_idx, partner.portrait_tex_id)
                        .unwrap_or((partner.portrait_tex_id, 0));
                set_chat_photo_binding(&mut root.image0, texture, name);
                insert_native_ui_item(b, creator, container, HASH_FIELD_MSGS[3], tpl_in, idx);
            }
        },
        ChatState::MandyTyping => unsafe {
            let root = &mut *ROOT_DATA.get();
            root.bodies[1].primary_text = lbl_jason;
            root.bodies[1].primary_raw_text = raw_jason;
            insert_native_ui_item(b, creator, container, HASH_FIELD_MSGS[1], tpl_out, idx);
            idx += 1;
            root.bodies[0].primary_text = lbl_open;
            root.bodies[0].primary_raw_text = raw_open;
            insert_native_ui_item(b, creator, container, HASH_FIELD_MSGS[0], tpl_in, idx);
        },
        ChatState::PhotoTyping => unsafe {
            let root = &mut *ROOT_DATA.get();
            root.bodies[1].primary_text = TXT_MSG_REQUEST_PHOTO;
            root.bodies[1].primary_raw_text = localized_raw(RAW_MSG_REQUEST_PHOTO);
            insert_native_ui_item(b, creator, container, HASH_FIELD_MSGS[1], tpl_out, idx);
            idx += 1;
            root.bodies[0].primary_text = lbl_open;
            root.bodies[0].primary_raw_text = raw_open;
            insert_native_ui_item(b, creator, container, HASH_FIELD_MSGS[0], tpl_in, idx);
        },
        ChatState::InviteAccepted => unsafe {
            let root = &mut *ROOT_DATA.get();
            if photo_available {
                root.resp1.response_text = TXT_RESP_PHOTO;
                root.resp1.response_raw_text = localized_raw(RAW_RESP_PHOTO);
                insert_native_ui_item_ex(b, creator, container, HASH_FIELD_RESP1, tpl_resp, idx, 0);
                idx += 1;
            }
            root.resp0.response_text = lbl_again;
            root.resp0.response_raw_text = raw_again;
            insert_native_ui_item_ex(b, creator, container, HASH_FIELD_RESP0, tpl_resp, idx, 1);
            idx += 1;
            root.bodies[2].primary_text = lbl_reply;
            root.bodies[2].primary_raw_text = raw_reply;
            insert_native_ui_item(b, creator, container, HASH_FIELD_MSGS[2], tpl_in, idx);
            idx += 1;
            root.bodies[1].primary_text = lbl_jason;
            root.bodies[1].primary_raw_text = raw_jason;
            insert_native_ui_item(b, creator, container, HASH_FIELD_MSGS[1], tpl_out, idx);
            idx += 1;
            root.bodies[0].primary_text = lbl_open;
            root.bodies[0].primary_raw_text = raw_open;
            insert_native_ui_item(b, creator, container, HASH_FIELD_MSGS[0], tpl_in, idx);
        },
        ChatState::PhotoReceived => unsafe {
            let root = &mut *ROOT_DATA.get();
            if photo_available {
                root.resp1.response_text = TXT_RESP_PHOTO;
                root.resp1.response_raw_text = localized_raw(RAW_RESP_PHOTO);
                insert_native_ui_item_ex(b, creator, container, HASH_FIELD_RESP1, tpl_resp, idx, 0);
                idx += 1;
            }
            root.resp0.response_text = lbl_again;
            root.resp0.response_raw_text = raw_again;
            insert_native_ui_item_ex(b, creator, container, HASH_FIELD_RESP0, tpl_resp, idx, 1);
            idx += 1;
            if let Some((txd, txn)) = photo_binding {
                set_chat_photo_binding(&mut root.image0, txd, txn);
            }
            insert_native_ui_item(b, creator, container, HASH_FIELD_MSGS[3], tpl_in, idx);
            idx += 1;
            root.bodies[1].primary_text = TXT_MSG_REQUEST_PHOTO;
            root.bodies[1].primary_raw_text = localized_raw(RAW_MSG_REQUEST_PHOTO);
            insert_native_ui_item(b, creator, container, HASH_FIELD_MSGS[1], tpl_out, idx);
            idx += 1;
            root.bodies[0].primary_text = lbl_open;
            root.bodies[0].primary_raw_text = raw_open;
            insert_native_ui_item(b, creator, container, HASH_FIELD_MSGS[0], tpl_in, idx);
        },
    }

    if !state.is_typing() {
        LAST_FOCUSED_OBJ_ID.store(MANDY_RESP_INVITE_UID, Ordering::Release);
    }

    tracing::info!(
        "intimacy/phone: populated Mandy WhatUp! chatroom (state={state:?}, tpl_in={tpl_in:#010x}, tpl_out={tpl_out:#010x}, tpl_resp={tpl_resp:#010x})"
    );
}

// =================================================================================================
// Detours (`OnFullRefresh`, `OnCollectionChanged`, `UIScriptEventMgr::PushEvent`)
// =================================================================================================

/// Detour of `rage::fwuiUIItemCreatorConversion::OnFullRefresh(creator, source_node, target_ui_obj) -> u32`
/// (`0x14100C570`). Injects VISF WhatUp! conversations and renders the active custom chatroom.
/// Contacts are registered and polled through VISE.
pub unsafe extern "win64" fn hook_ui_item_creator_full_refresh(
    creator: usize,
    source_node: usize,
    target_ui_obj: usize,
) -> u32 {
    let orig = ORIG_UI_ITEM_CREATOR_FULL_REFRESH.load(Ordering::Acquire);
    let call_orig = || -> u32 {
        if orig == 0 {
            return 1;
        }
        let f: unsafe extern "win64" fn(usize, usize, usize) -> u32 =
            unsafe { core::mem::transmute(orig) };
        unsafe { f(creator, source_node, target_ui_obj) }
    };

    let Some((root_hash, prop_hash, prop2_hash, path_len)) =
        (unsafe { read_node_path(source_node) })
    else {
        if is_cellphone_active() && LOGGED_PHONE_REFRESHES.load(Ordering::Relaxed) < 60 {
            LOGGED_PHONE_REFRESHES.fetch_add(1, Ordering::Relaxed);
            tracing::info!(
                "intimacy/phone: OnFullRefresh (no node path) creator={creator:#x} source={source_node:#x} target={target_ui_obj:#x}"
            );
        }
        return call_orig();
    };
    let b = base();
    if b == 0 {
        return call_orig();
    }

    if root_hash == HASH_UI_TEXT_MESSENGER_APP && prop_hash == HASH_CONVERSATIONS_DATA_LIST {
        if let Some(player) = local_player_ped() {
            refresh_unlock_cache(player);
        }
    }

    // Nested `_dynamicContentList` inside `[IntimacyMandyRoot, _msg0..3, _dynamicContentList]` -> insert `BodyText`!
    // MUST run BEFORE `IN_REFRESH_HOOK` check because `CreateAndInsertUIItem` on `_msg{i}`
    // synchronously binds its child `_dynamicContentList` while `IN_REFRESH_HOOK` is true!
    if path_len >= 3
        && root_hash == HASH_ROOT_MANDY
        && prop2_hash == HASH_DYNAMIC_CONTENT_LIST
        && !IN_BODY_HOOK.with(|c| c.get())
    {
        if let Some(msg_idx) = HASH_FIELD_MSGS.iter().position(|&h| h == prop_hash) {
            if let Some(container) = unsafe { query_target_container(b, target_ui_obj) } {
                IN_BODY_HOOK.with(|c| c.set(true));
                unsafe {
                    clear_ui_items(b, creator, container);
                    let show_photo = msg_idx == 3
                        && (ChatState::from_u8(CHAT_STATE.load(Ordering::Acquire))
                            == ChatState::PhotoReceived
                            || (ChatState::from_u8(CHAT_STATE.load(Ordering::Acquire))
                                == ChatState::ReadyToInvite
                                && active_partner_info(ACTIVE_ESCORT_IDX.load(Ordering::Acquire))
                                    .is_some_and(|p| {
                                        p.profile_detail_cstr.is_some() && p.portrait_tex_id != 0
                                    })));
                    if show_photo {
                        let tpl_image = pick_template_hash(
                            creator,
                            HASH_TPL_CARD_IMAGE_LARGE_CI,
                            HASH_TPL_CARD_IMAGE_LARGE_CS,
                        );
                        insert_native_ui_item(
                            b,
                            creator,
                            container,
                            HASH_FIELD_IMAGE0,
                            tpl_image,
                            0,
                        );
                    } else {
                        let tpl_body =
                            pick_template_hash(creator, HASH_TPL_BODYTEXT_CI, HASH_TPL_BODYTEXT_CS);
                        insert_native_ui_item(
                            b,
                            creator,
                            container,
                            HASH_FIELD_BODIES[msg_idx],
                            tpl_body,
                            0,
                        );
                    }
                }
                IN_BODY_HOOK.with(|c| c.set(false));
                return 2;
            }
        }
    }

    if IN_REFRESH_HOOK.with(|c| c.get()) {
        return call_orig();
    }

    let exposed =
        should_expose_mandy() || should_expose_jason_lucia() || should_expose_lucia_contacts();
    let is_target_phone_root =
        root_hash == HASH_UI_CONTACTS_APP || root_hash == HASH_UI_TEXT_MESSENGER_APP;
    if (is_target_phone_root || is_cellphone_active())
        && LOGGED_PHONE_REFRESHES.load(Ordering::Relaxed) < 60
    {
        LOGGED_PHONE_REFRESHES.fetch_add(1, Ordering::Relaxed);
        tracing::info!(
            "intimacy/phone: OnFullRefresh -> root={root_hash:#010x} prop={prop_hash:#010x} len={path_len} exposed={exposed} chat_open={} pending_trans={:#010x}",
            MANDY_CHAT_OPEN.load(Ordering::Acquire),
            PENDING_TRANSITION_HASH.load(Ordering::Acquire),
        );
    }

    // Track whether the Contacts screen is active (preserve MANDY_CHAT_OPEN while jumping Contacts -> WhatUp! -> Chatroom)
    if root_hash == HASH_UI_CONTACTS_APP && prop_hash == HASH_CONTACTS_DATA_LIST {
        IN_CONTACTS_SCREEN.store(true, Ordering::Release);
        if PENDING_TRANSITION_HASH.load(Ordering::Acquire) == 0 {
            mark_chat_closed();
        }
    } else if root_hash == HASH_UI_TEXT_MESSENGER_APP && prop_hash == HASH_CONVERSATIONS_DATA_LIST {
        IN_CONTACTS_SCREEN.store(false, Ordering::Release);
        if PENDING_TRANSITION_HASH.load(Ordering::Acquire) != TRANS_TO_TEXT_MESSENGER_CHATROOM
            && PENDING_TRANSITION2_HASH.load(Ordering::Acquire) != TRANS_TO_TEXT_MESSENGER_CHATROOM
        {
            mark_chat_closed();
        }
    }

    // If Mandy's WhatUp! chatroom is open and `_conversationViewDataList` refreshes (either via our
    // redirected `[IntimacyMandyRoot, _chat, _conversationViewDataList]` or vanilla `UiTextMessengerApp`),
    // render Mandy's thread!
    let is_mandy_chat_list = (path_len >= 3
        && root_hash == HASH_ROOT_MANDY
        && prop_hash == HASH_FIELD_CHAT
        && prop2_hash == HASH_CONVERSATION_VIEW_DATA_LIST)
        || (root_hash == HASH_UI_TEXT_MESSENGER_APP
            && prop_hash == HASH_CONVERSATION_VIEW_DATA_LIST);
    if is_mandy_chat_list
        && MANDY_CHAT_OPEN.load(Ordering::Acquire)
        && (should_expose_mandy() || is_escort_chat_active())
        && ensure_registered_ui_thread()
    {
        if let Some(container) = unsafe { query_target_container(b, target_ui_obj) } {
            IN_REFRESH_HOOK.with(|c| c.set(true));
            unsafe { populate_mandy_chatroom(b, creator, container) };
            IN_REFRESH_HOOK.with(|c| c.set(false));
            PENDING_CHAT_REFRESH.store(false, Ordering::Release);
            return 2;
        }
    }

    // Populate vanilla rows first, then insert custom rows at their requested positions.
    let ret = call_orig();

    // VISE owns Home Grid tiles, but the stock News/Dating screen DataModels still have to be
    // registered on the UI thread before a launch can transition into them.
    if root_hash == HASH_UI_HOMESCREEN_APP && prop_hash == HASH_HOMESCREEN_DYNAMIC_APP_LIST {
        let _ = crate::ui::phone::fappages::ensure_registered_ui_thread();
        let _ = crate::ui::phone::pester::ensure_registered_ui_thread();
    }

    let expose_mandy = should_expose_mandy();
    let expose_jason_lucia = should_expose_jason_lucia();
    let expose_lucia = should_expose_lucia_contacts();
    if (!expose_mandy && !expose_jason_lucia && !expose_lucia) || !ensure_registered_ui_thread() {
        return ret;
    }

    // Put Lucia + Mandy's date conversations first for Jason; append story males for Lucia.
    if root_hash == HASH_UI_TEXT_MESSENGER_APP && prop_hash == HASH_CONVERSATIONS_DATA_LIST {
        if let Some(container) = unsafe { query_target_container(b, target_ui_obj) } {
            let count_before = unsafe { rd::<u32>(container + 0x16C).unwrap_or(0) };
            IN_REFRESH_HOOK.with(|c| c.set(true));
            unsafe {
                if expose_lucia {
                    for i in 0..STORY_MALE_COUNT {
                        insert_native_ui_item(
                            b,
                            creator,
                            container,
                            HASH_FIELD_STORY_CONVS[i],
                            0,
                            i as u32,
                        );
                    }
                } else {
                    for (i, field) in
                        jason_date_conversation_fields(expose_jason_lucia, expose_mandy).enumerate()
                    {
                        insert_native_ui_item(b, creator, container, field, 0, i as u32);
                    }
                }
            }
            IN_REFRESH_HOOK.with(|c| c.set(false));
            let count_after = unsafe { rd::<u32>(container + 0x16C).unwrap_or(0) };
            tracing::info!(
                "intimacy/phone: injected {} into native WhatUp! conversation list (count {count_before} -> {count_after})",
                if expose_lucia {
                    "6 Lucia story males"
                } else if expose_mandy {
                    "Lucia + Mandy"
                } else {
                    "Lucia"
                }
            );
        } else {
            tracing::warn!(
                "intimacy/phone: WhatUp! OnFullRefresh matched, but query_target_container returned None"
            );
        }
    }

    ret
}

/// Read-only diagnostic probe detour of `rage::fwuiObjectDataTemplateConversion::OnFullRefresh` (`0x14100CF90`).
/// Logs vanilla vs Mandy item template bindings when the phone is active so we see exact vtables, paths, and return codes.
pub unsafe extern "win64" fn hook_ui_obj_template_full_refresh(
    conv: usize,
    source_node: usize,
    target_ui_obj: usize,
) -> u32 {
    let orig = ORIG_UI_OBJ_TEMPLATE_FULL_REFRESH.load(Ordering::Acquire);
    if orig == 0 {
        return 1;
    }
    let f: unsafe extern "win64" fn(usize, usize, usize) -> u32 =
        unsafe { core::mem::transmute(orig) };
    let ret = unsafe { f(conv, source_node, target_ui_obj) };

    if should_expose_mandy()
        && is_cellphone_active()
        && LOGGED_OBJ_TEMPLATE_REFRESHES.load(Ordering::Relaxed) < 40
    {
        let b = base();
        if b != 0 && is_valid_ptr(source_node) {
            let vt = unsafe { rd::<usize>(source_node).unwrap_or(0) };
            let vt_rva = vt.saturating_sub(b);
            let tpl_count = unsafe { rd::<u32>(conv + 0x14).unwrap_or(0) };
            let path = unsafe { read_node_path(source_node) };
            if let Some((h0, h1, _, len)) = path {
                let is_phone = h0 == HASH_UI_CONTACTS_APP
                    || h0 == HASH_UI_TEXT_MESSENGER_APP
                    || h0 == HASH_ROOT_MANDY
                    || vt_rva == 0x061A_B1B0
                    || vt_rva == 0x061A_B3E0;
                if is_phone {
                    LOGGED_OBJ_TEMPLATE_REFRESHES.fetch_add(1, Ordering::Relaxed);
                    tracing::info!(
                        "intimacy/phone: ObjTemplate::OnFullRefresh -> vt_rva={vt_rva:#010x} path=({h0:#010x}, {h1:#010x}, len={len}) tpl_cnt={tpl_count} ret={ret}"
                    );
                }
            } else if vt_rva == 0x061A_B3E0 || vt_rva == 0x061A_B1B0 {
                LOGGED_OBJ_TEMPLATE_REFRESHES.fetch_add(1, Ordering::Relaxed);
                let root_h = unsafe { rd::<u32>(source_node + 0x490).unwrap_or(0) };
                tracing::info!(
                    "intimacy/phone: ObjTemplate::OnFullRefresh (ParNode no path) -> vt_rva={vt_rva:#010x} root={root_h:#010x} tpl_cnt={tpl_count} ret={ret}"
                );
            }
        }
    }
    ret
}

/// Detour of `rage::fwuiUIItemCreatorConversion::OnCollectionChanged` (`0x141B0F490`).
/// Prevents vanilla WhatUp! script updates from clobbering Mandy's open chatroom.
pub unsafe extern "win64" fn hook_ui_item_creator_coll_changed(
    creator: usize,
    source_node: usize,
    target_ui_obj: usize,
    change_event: usize,
) -> u32 {
    if MANDY_CHAT_OPEN.load(Ordering::Acquire) {
        if let Some((root_hash, prop_hash, prop2_hash, path_len)) =
            unsafe { read_node_path(source_node) }
        {
            if (root_hash == HASH_UI_TEXT_MESSENGER_APP
                && prop_hash == HASH_CONVERSATION_VIEW_DATA_LIST)
                || (path_len >= 3
                    && root_hash == HASH_ROOT_MANDY
                    && prop_hash == HASH_FIELD_CHAT
                    && prop2_hash == HASH_CONVERSATION_VIEW_DATA_LIST)
            {
                return 2;
            }
        }
    }
    let orig = ORIG_UI_ITEM_CREATOR_COLL_CHANGED.load(Ordering::Acquire);
    if orig == 0 {
        return 1;
    }
    let f: unsafe extern "win64" fn(usize, usize, usize, usize) -> u32 =
        unsafe { core::mem::transmute(orig) };
    unsafe { f(creator, source_node, target_ui_obj, change_event) }
}

#[inline]
fn is_cellphone_channel(channel_hash: u32) -> bool {
    channel_hash == CHANNEL_CELLPHONE_CI || channel_hash == CHANNEL_CELLPHONE_CS
}

#[inline]
fn is_accept_or_open_event(event_hash: u32) -> bool {
    matches!(
        event_hash,
        EV_ACCEPT_CI
            | EV_ACCEPT_CS
            | EV_OPEN_WHATUP_CI
            | EV_OPEN_WHATUP_CS
            | EV_CALL_CI
            | EV_CALL_CS
    )
}

#[inline]
fn is_exit_event(event_hash: u32) -> bool {
    matches!(
        event_hash,
        EV_EXIT_CI | EV_EXIT_CS | EV_TEMP_EXIT_CI | EV_TEMP_EXIT_CS
    )
}

/// Pure decision helper (unit-tested offline) for `CELLPHONE` `UIScriptEvent` routing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PhoneEventAction {
    PassThrough,
    OpenMandyChat,
    OpenJasonLuciaChat,
    OpenStoryMaleChat(usize),
    SendMandyInvite,
    RequestPhoto,
    OpenPhotoModal,
    ExitMandyChatPassThrough,
}

#[inline]
fn is_custom_contact_obj_id(obj_id: u32) -> bool {
    obj_id == MANDY_OBJ_ID
        || obj_id == JASON_LUCIA_OBJ_ID
        || story_male_index_from_obj_id(obj_id).is_some()
}

fn classify_cellphone_event(
    event_hash: u32,
    hash_param: u32,
    last_focused: u32,
    mandy_chat_open: bool,
    exposed: bool,
) -> (PhoneEventAction, Option<u32>) {
    if !exposed {
        return (PhoneEventAction::PassThrough, None);
    }

    // 1. Focus tracking (`uiFocusedScriptEventBehavior` -> `ev[0] == 0x9847_50E7`, `ev[2] == HashParameter`).
    //    Never clear `last_focused` on `ITEM_UNFOCUSED` or screen hotkey events (`ACCEPT`/`EXIT`).
    if event_hash == EV_TYPE_ITEM_FOCUSED {
        if is_custom_contact_obj_id(hash_param)
            || matches!(
                hash_param,
                MANDY_RESP_INVITE_UID | MANDY_RESP_PHOTO_UID | MANDY_PHOTO_MSG_UID
            )
        {
            return (PhoneEventAction::PassThrough, Some(hash_param));
        }
        if hash_param != 0 && !is_accept_or_open_event(hash_param) && !is_exit_event(hash_param) {
            return (PhoneEventAction::PassThrough, Some(0));
        }
        return (PhoneEventAction::PassThrough, None);
    }
    if event_hash == EV_TYPE_ITEM_UNFOCUSED {
        return (PhoneEventAction::PassThrough, None);
    }

    // 2. Back / Exit from Mandy's / companion chatroom (`ev[2]` or `ev[0]` matches `EXIT` / `TEMP_EXIT_SCREEN`).
    if mandy_chat_open && (is_exit_event(hash_param) || is_exit_event(event_hash)) {
        return (PhoneEventAction::ExitMandyChatPassThrough, Some(0));
    }

    // 3. Direct item select (`list_item_contact` -> `ev[0] == ITEM_SELECTED 0xB841_988C`, `ev[2] == _objectId`).
    if event_hash == EV_TYPE_ITEM_SELECTED {
        let target = if hash_param != 0 && !is_accept_or_open_event(hash_param) {
            hash_param
        } else {
            last_focused
        };
        if mandy_chat_open && target == MANDY_RESP_INVITE_UID {
            return (PhoneEventAction::SendMandyInvite, None);
        }
        if mandy_chat_open && target == MANDY_RESP_PHOTO_UID {
            return (PhoneEventAction::RequestPhoto, None);
        }
        if mandy_chat_open && target == MANDY_PHOTO_MSG_UID {
            return (PhoneEventAction::OpenPhotoModal, None);
        }
        if !mandy_chat_open {
            if target == MANDY_OBJ_ID {
                return (PhoneEventAction::OpenMandyChat, None);
            }
            if target == JASON_LUCIA_OBJ_ID {
                return (PhoneEventAction::OpenJasonLuciaChat, None);
            }
            if let Some(idx) = story_male_index_from_obj_id(target) {
                return (PhoneEventAction::OpenStoryMaleChat(idx), None);
            }
        }
        return (PhoneEventAction::PassThrough, None);
    }

    // 4. Screen-level Accept / Open WhatUp / Call hotkey (`text_messenger_main`, `text_messenger_chatroom`,
    //    Contacts action sheet -> `ev[0] == HOTKEY 0x4A86_5EDE`, `ev[2] == ACCEPT / OPEN_WHATUP / CALL`).
    if is_accept_or_open_event(hash_param) || is_accept_or_open_event(event_hash) {
        let target = if is_custom_contact_obj_id(hash_param)
            || matches!(
                hash_param,
                MANDY_RESP_INVITE_UID | MANDY_RESP_PHOTO_UID | MANDY_PHOTO_MSG_UID
            ) {
            hash_param
        } else {
            last_focused
        };
        if mandy_chat_open && target == MANDY_RESP_INVITE_UID {
            return (PhoneEventAction::SendMandyInvite, None);
        }
        if mandy_chat_open && target == MANDY_RESP_PHOTO_UID {
            return (PhoneEventAction::RequestPhoto, None);
        }
        if mandy_chat_open && target == MANDY_PHOTO_MSG_UID {
            return (PhoneEventAction::OpenPhotoModal, None);
        }
        if !mandy_chat_open {
            if target == MANDY_OBJ_ID {
                return (PhoneEventAction::OpenMandyChat, None);
            }
            if target == JASON_LUCIA_OBJ_ID {
                return (PhoneEventAction::OpenJasonLuciaChat, None);
            }
            if let Some(idx) = story_male_index_from_obj_id(target) {
                return (PhoneEventAction::OpenStoryMaleChat(idx), None);
            }
        }
    }

    (PhoneEventAction::PassThrough, None)
}

/// Detour of `UIScriptEventMgr::PushEvent(mgr, channel_hash, event_ptr)` (`0x141B96760`).
/// Chains cleanly with `wardrobe.rs` (`FF 25` detour chaining) and handles native KB+M / Controller
/// selection of Mandy in Contacts & WhatUp! without touching any vanilla or wardrobe events.
pub unsafe extern "win64" fn hook_ui_script_event_push(
    mgr: usize,
    channel_hash: u32,
    event_ptr: usize,
) {
    let orig = ORIG_UI_SCRIPT_EVENT_PUSH.load(Ordering::Acquire);
    let call_orig = || {
        if orig != 0 {
            let f: unsafe extern "win64" fn(usize, u32, usize) =
                unsafe { core::mem::transmute(orig) };
            unsafe { f(mgr, channel_hash, event_ptr) };
        }
    };

    if IN_EVENT_HOOK.with(|c| c.get())
        || !is_cellphone_channel(channel_hash)
        || !is_valid_ptr(event_ptr)
    {
        call_orig();
        return;
    }

    let Some(ev) = (unsafe { rd::<UiScriptEvent>(event_ptr) }) else {
        call_orig();
        return;
    };

    if MEDIA_MODAL_OPEN.load(Ordering::Acquire)
        && (is_exit_event(ev.hash_param) || is_exit_event(ev.event_hash))
    {
        MEDIA_MODAL_OPEN.store(false, Ordering::Release);
        let ok = request_cellphone_transition(TRANS_TO_TEXT_MESSENGER_CHATROOM);
        tracing::info!("intimacy/phone: closed photo modal -> chatroom (ok={ok})");
        return;
    }

    if PENDING_TRANSITION_HASH.load(Ordering::Acquire) != 0
        && is_suppressed_during_pending_transition(ev.event_hash, ev.hash_param)
    {
        return;
    }

    // Route home screen Fappages & Pester tile + app events cleanly before Mandy's classifier.
    let chat_open = MANDY_CHAT_OPEN.load(Ordering::Acquire);
    if !chat_open || crate::ui::phone::fappages::is_open() || crate::ui::phone::pester::is_open() {
        IN_EVENT_HOOK.with(|c| c.set(true));
        let handled =
            crate::ui::phone::fappages::handle_cellphone_event(ev.event_hash, ev.hash_param)
                || crate::ui::phone::pester::handle_cellphone_event(ev.event_hash, ev.hash_param);
        IN_EVENT_HOOK.with(|c| c.set(false));
        if handled {
            return;
        }
    }

    let last_focused = LAST_FOCUSED_OBJ_ID.load(Ordering::Acquire);
    let exposed_for_chat = should_expose_mandy()
        || should_expose_jason_lucia()
        || should_expose_lucia_contacts()
        || (chat_open && is_escort_chat_active());
    let (action, new_focus) = classify_cellphone_event(
        ev.event_hash,
        ev.hash_param,
        last_focused,
        chat_open,
        exposed_for_chat,
    );
    if let Some(f) = new_focus {
        LAST_FOCUSED_OBJ_ID.store(f, Ordering::Release);
    }

    let logged = LOGGED_PHONE_EVENTS.load(Ordering::Relaxed);
    if logged < 60
        && (should_expose_mandy() || should_expose_jason_lucia() || should_expose_lucia_contacts())
    {
        LOGGED_PHONE_EVENTS.fetch_add(1, Ordering::Relaxed);
        tracing::info!(
            "intimacy/phone: CELLPHONE event ch={channel_hash:#010x} ev={:#010x} int={} hash={:#010x} ctx={:#010x} focus={last_focused:#010x} chat_open={chat_open} -> {action:?}",
            ev.event_hash,
            ev.int_param,
            ev.hash_param,
            ev.data_context_handle,
        );
    }

    match action {
        PhoneEventAction::PassThrough => call_orig(),
        PhoneEventAction::ExitMandyChatPassThrough => {
            if !exit_custom_chatroom("native exit event") {
                call_orig();
            }
        }
        PhoneEventAction::OpenMandyChat => {
            IN_EVENT_HOOK.with(|c| c.set(true));
            if ACTIVE_ESCORT_IDX.swap(-1, Ordering::AcqRel) >= 0 {
                reset_escort_chat_transients();
            }
            restore_mandy_chat_identity();
            let state = ChatState::from_u8(CHAT_STATE.load(Ordering::Acquire));
            let from_contacts = IN_CONTACTS_SCREEN.load(Ordering::Acquire);
            ENTERED_CHAT_FROM_CONTACTS.store(from_contacts, Ordering::Release);
            MANDY_CHAT_OPEN.store(true, Ordering::Release);
            if !state.is_typing() {
                LAST_FOCUSED_OBJ_ID.store(MANDY_RESP_INVITE_UID, Ordering::Release);
            }
            unsafe {
                let root = &mut *ROOT_DATA.get();
                root.contact.new_contact_visible = 0;
                root.conv.has_unread = 0;
            }
            sync_chat_header_props(state.is_typing(), !state.is_typing());
            if from_contacts {
                let ok = request_cellphone_transition(TRANS_TO_APP_TEXT_MESSENGER);
                queue_deferred_transition(TRANS_TO_TEXT_MESSENGER_CHATROOM, 0, 160);
                tracing::info!(
                    "intimacy/phone: Mandy selected in Contacts -> transitioning to WhatUp! chatroom (step1_ok={ok})"
                );
            } else {
                let ok = request_cellphone_transition(TRANS_TO_TEXT_MESSENGER_CHATROOM);
                tracing::info!(
                    "intimacy/phone: Mandy selected in WhatUp! -> opening native chatroom (ok={ok})"
                );
            }
            IN_EVENT_HOOK.with(|c| c.set(false));
        }
        PhoneEventAction::OpenJasonLuciaChat => {
            IN_EVENT_HOOK.with(|c| c.set(true));
            let from_contacts = IN_CONTACTS_SCREEN.load(Ordering::Acquire);
            open_jason_lucia_chat(from_contacts);
            IN_EVENT_HOOK.with(|c| c.set(false));
        }
        PhoneEventAction::OpenStoryMaleChat(idx) => {
            IN_EVENT_HOOK.with(|c| c.set(true));
            let from_contacts = IN_CONTACTS_SCREEN.load(Ordering::Acquire);
            open_story_male_chat(idx, from_contacts);
            IN_EVENT_HOOK.with(|c| c.set(false));
        }
        PhoneEventAction::SendMandyInvite => {
            if ChatState::from_u8(CHAT_STATE.load(Ordering::Acquire)).is_typing() {
                return;
            }
            let now = crate::now_ms();
            // Keep the accepted contact independent of the single on-screen typing
            // indicator. Changing apps before the reply must not replace its owner.
            let slot = ACTIVE_ESCORT_IDX.load(Ordering::Acquire);
            let spec = if slot < 0 {
                crate::interaction::companion::CompanionSpec::mandy()
            } else if let Some(info) = active_partner_info(slot) {
                info.companion_spec
            } else {
                return;
            };
            let Some(player) = local_player_ped().filter(|&p| is_ped_live(p)) else {
                return;
            };
            if is_on_mission() {
                return;
            }
            if let Ok(mut queue) = INVITES.lock() {
                queue.push(now, is_lucia_ped(player), spec);
            } else {
                return;
            }
            APP_CHAT_INVITE_SENT.store(true, Ordering::Release);
            TYPING_ESCORT_IDX.store(slot, Ordering::Release);
            TYPING_DONE_AT_MS.store(now.saturating_add(1500), Ordering::Release);
            CHAT_STATE.store(ChatState::MandyTyping as u8, Ordering::Release);
            // Defer DataModel notifications to main-thread `tick()` so `NotifyPropertyChanged` takes
            // `ui_mgr`'s thread-safe deferred queue (`0x140787ABD`) instead of synchronously calling
            // `ClearUIItems` while the input handler is still on the UI thread stack!
            PENDING_CHAT_REFRESH.store(true, Ordering::Release);
            tracing::info!("intimacy/phone: queued invitation to {}", spec.display_name);
        }
        PhoneEventAction::RequestPhoto => {
            let escort_idx = ACTIVE_ESCORT_IDX.load(Ordering::Acquire);
            let available = active_partner_photo_count(escort_idx);
            if available == 0 {
                tracing::warn!(
                    "intimacy/phone: requested photo from contact without a photo resource"
                );
                return;
            }
            if ChatState::from_u8(CHAT_STATE.load(Ordering::Acquire)).is_typing() {
                return;
            }
            let now = crate::now_ms();
            TYPING_ESCORT_IDX.store(-1, Ordering::Release);
            PHOTO_ESCORT_IDX.store(escort_idx, Ordering::Release);
            TYPING_DONE_AT_MS.store(now.saturating_add(1200), Ordering::Release);
            CHAT_STATE.store(ChatState::PhotoTyping as u8, Ordering::Release);
            PENDING_CHAT_REFRESH.store(true, Ordering::Release);
            tracing::info!(
                "intimacy[photo-diag]: requested photo slot={escort_idx} name={:?} available_resources={available}",
                active_partner_info(escort_idx).map(|p| p.display_name),
            );
        }
        PhoneEventAction::OpenPhotoModal => {
            if ChatState::from_u8(CHAT_STATE.load(Ordering::Acquire)) != ChatState::PhotoReceived {
                call_orig();
                return;
            }
            let texture_id = ACTIVE_PHOTO_TEX_ID.load(Ordering::Acquire);
            if texture_id == 0 {
                tracing::warn!("intimacy/phone: cannot open photo modal without a texture");
                return;
            }
            let Some((_, texture_name_hash)) =
                active_partner_photo_binding(ACTIVE_ESCORT_IDX.load(Ordering::Acquire), texture_id)
            else {
                tracing::warn!(
                    "intimacy/phone: cannot open photo modal without a TXD texture binding"
                );
                return;
            };
            sync_media_modal_props(texture_id, texture_name_hash);
            MEDIA_MODAL_OPEN.store(true, Ordering::Release);
            let ok = request_cellphone_transition(TRANS_TO_TEXT_MESSENGER_MEDIA_MODAL);
            tracing::info!(
                "intimacy[photo-diag]: opened modal slot={} txd={texture_id:#018x} txn={texture_name_hash:#010x} transition_ok={ok}",
                ACTIVE_ESCORT_IDX.load(Ordering::Acquire),
            );
        }
    }
}

// =================================================================================================
// Per-frame main-thread tick (unlock polling, deferred transitions, 1.5s typing -> Text_Alert reply)
// =================================================================================================

/// Called once per frame from `lib.rs` on the main/camera thread.
pub fn tick() {
    if !enabled() || !crate::is_enabled() {
        return;
    }
    let now = crate::now_ms();

    // 1. Refresh native unlock & mission guards every 500 ms
    let last_poll = LAST_UNLOCK_POLL_MS.load(Ordering::Relaxed);
    if now.saturating_sub(last_poll) >= 500 {
        LAST_UNLOCK_POLL_MS.store(now, Ordering::Relaxed);
        let player_ped = local_player_ped().filter(|&p| is_ped_live(p));
        if let Some(ped) = player_ped {
            let pipework_done = is_pipework_completed();
            let prev_pipework = LAST_PIPEWORK_DONE.swap(pipework_done, Ordering::AcqRel);
            if !pipework_done && prev_pipework {
                reset_chat_for_save_switch();
                tracing::info!(
                    "intimacy/phone: pre-Pipework save detected -> reset Mandy chat state"
                );
            }
            let jason_active = is_jason_ped(ped);
            let lucia_active = is_lucia_ped(ped);
            let on_mission = is_on_mission();
            let unlocked = pipework_done && jason_active && !on_mission;
            let jason_freeroam = jason_active && !on_mission;
            let lucia_unlocked = lucia_active && !on_mission;
            let prev = UNLOCKED_CACHED.swap(unlocked, Ordering::AcqRel);
            let prev_jf = JASON_FREEROAM_UNLOCKED.swap(jason_freeroam, Ordering::AcqRel);
            let prev_lucia = LUCIA_UNLOCKED_CACHED.swap(lucia_unlocked, Ordering::AcqRel);
            let gate_sig = ((pipework_done as u64) << 6)
                | ((jason_active as u64) << 5)
                | ((lucia_active as u64) << 4)
                | ((on_mission as u64) << 3)
                | ((unlocked as u64) << 2)
                | ((jason_freeroam as u64) << 1)
                | (lucia_unlocked as u64);
            if LAST_GATE_SIG.swap(gate_sig, Ordering::AcqRel) != gate_sig {
                tracing::info!(
                    "intimacy/phone: gate state -> jason_mandy={unlocked} jason_lucia={jason_freeroam} lucia_contacts={lucia_unlocked} (pipework_done={pipework_done}, jason={jason_active}, lucia={lucia_active}, on_mission={on_mission})"
                );
            }
            if prev != unlocked || prev_jf != jason_freeroam || prev_lucia != lucia_unlocked {
                if (!unlocked && prev && !jason_freeroam)
                    || (!jason_freeroam && prev_jf)
                    || (!lucia_unlocked && prev_lucia)
                {
                    mark_chat_closed();
                    MEDIA_MODAL_OPEN.store(false, Ordering::Release);
                    if ACTIVE_ESCORT_IDX.swap(-1, Ordering::AcqRel) >= 0 {
                        reset_escort_chat_transients();
                        restore_mandy_chat_identity();
                    }
                    reset_escort_chat_transients();
                    LAST_FOCUSED_OBJ_ID.store(0, Ordering::Release);
                }
            }
            if !unlocked && prev && !is_escort_chat_active() {
                mark_chat_closed();
                MEDIA_MODAL_OPEN.store(false, Ordering::Release);
            }
        } else {
            // World teardown / save load: immediately gate contacts off and drop pending UI actions.
            let was_j = UNLOCKED_CACHED.swap(false, Ordering::AcqRel);
            let was_jf = JASON_FREEROAM_UNLOCKED.swap(false, Ordering::AcqRel);
            let was_l = LUCIA_UNLOCKED_CACHED.swap(false, Ordering::AcqRel);
            if was_j || was_jf || was_l {
                tracing::info!(
                    "intimacy/phone: player ped absent -> gated contacts off during world load"
                );
            }
            mark_chat_closed();
            MEDIA_MODAL_OPEN.store(false, Ordering::Release);
            if ACTIVE_ESCORT_IDX.swap(-1, Ordering::AcqRel) >= 0 {
                reset_escort_chat_transients();
                restore_mandy_chat_identity();
            }
            ENTERED_CHAT_FROM_CONTACTS.store(false, Ordering::Release);
            LAST_FOCUSED_OBJ_ID.store(0, Ordering::Release);
            clear_deferred_transitions();
            PENDING_CHAT_REFRESH.store(false, Ordering::Release);
            TYPING_ESCORT_IDX.store(-1, Ordering::Release);
            TYPING_DONE_AT_MS.store(0, Ordering::Release);
            clear_accepted_invites();
            reset_escort_chat_transients();
        }
    }

    // 2. Track cellphone active state and reset chatroom cleanly if phone is pocketed
    let phone_active = is_cellphone_active();
    if LAST_CELLPHONE_ACTIVE.swap(phone_active, Ordering::AcqRel) != phone_active {
        tracing::info!("intimacy/phone: is_cellphone_active -> {phone_active}");
    }
    if MANDY_CHAT_OPEN.load(Ordering::Acquire) && !phone_active {
        mark_chat_closed();
        MEDIA_MODAL_OPEN.store(false, Ordering::Release);
        if ACTIVE_ESCORT_IDX.swap(-1, Ordering::AcqRel) >= 0 {
            reset_escort_chat_transients();
            restore_mandy_chat_identity();
        }
        ENTERED_CHAT_FROM_CONTACTS.store(false, Ordering::Release);
        LAST_FOCUSED_OBJ_ID.store(0, Ordering::Release);
        clear_deferred_transitions();
        PENDING_CHAT_REFRESH.store(false, Ordering::Release);
    }

    // 3. Fire any queued multi-step cellphone transitions (Contacts -> WhatUp! -> Chatroom, or Fappages -> Home -> WhatUp! -> Chatroom)
    let pending_trans = PENDING_TRANSITION_HASH.load(Ordering::Acquire);
    if pending_trans != 0 && now >= PENDING_TRANSITION_AT_MS.load(Ordering::Acquire) {
        if pending_trans == TRANS_TO_TEXT_MESSENGER_CHATROOM {
            LAST_FOCUSED_OBJ_ID.store(MANDY_RESP_INVITE_UID, Ordering::Release);
        }
        let retries_left = PENDING_TRANSITION_RETRIES.load(Ordering::Acquire);
        let ok = request_cellphone_transition(pending_trans);
        // Only advance/retry if nothing cancelled or replaced `pending_trans` concurrently.
        if PENDING_TRANSITION_HASH.load(Ordering::Acquire) == pending_trans {
            let next_step = PENDING_TRANSITION2_HASH.load(Ordering::Acquire);
            match resolve_deferred_transition_step(ok, now, retries_left, next_step) {
                DeferredStepOutcome::Advanced {
                    next_hash,
                    next_at_ms,
                    next_retries,
                } => {
                    if next_hash != 0 {
                        // Store `next_hash` into `PENDING_TRANSITION_HASH` BEFORE clearing
                        // `PENDING_TRANSITION2_HASH` so `OnFullRefresh` never sees a zero window.
                        PENDING_TRANSITION_AT_MS.store(next_at_ms, Ordering::Release);
                        PENDING_TRANSITION_RETRIES.store(next_retries, Ordering::Release);
                        PENDING_TRANSITION_HASH.store(next_hash, Ordering::Release);
                        PENDING_TRANSITION2_HASH.store(0, Ordering::Release);
                    } else {
                        if let Some(at) = return_attempt_after_transition(
                            pending_trans,
                            pending_return_app(PENDING_RETURN_APP.load(Ordering::Acquire)),
                            now,
                        ) {
                            RETURN_APP_NEXT_ATTEMPT_MS.store(at, Ordering::Release);
                        }
                        clear_deferred_transitions();
                        if should_refresh_after_transition(
                            pending_trans,
                            next_hash,
                            MANDY_CHAT_OPEN.load(Ordering::Acquire),
                        ) {
                            PENDING_CHAT_REFRESH.store(true, Ordering::Release);
                        }
                    }
                    let retries_used = MAX_DEFERRED_TRANSITION_RETRIES.saturating_sub(retries_left);
                    tracing::info!(
                        "intimacy/phone: fired deferred cellphone transition {pending_trans:#010x} (ok=true, next={next_hash:#010x}, retries_used={retries_used})"
                    );
                }
                DeferredStepOutcome::Retry {
                    retry_at_ms,
                    retries_left: next_retries,
                } => {
                    PENDING_TRANSITION_RETRIES.store(next_retries, Ordering::Release);
                    PENDING_TRANSITION_AT_MS.store(retry_at_ms, Ordering::Release);
                    if retries_left == MAX_DEFERRED_TRANSITION_RETRIES {
                        tracing::info!(
                            "intimacy/phone: deferred cellphone transition {pending_trans:#010x} not ready yet (ok=false), retrying every {DEFERRED_TRANSITION_RETRY_MS}ms (max {MAX_DEFERRED_TRANSITION_RETRIES})"
                        );
                    }
                }
                DeferredStepOutcome::TimedOut => {
                    clear_deferred_transitions();
                    if pending_trans == TRANS_EXIT_APP {
                        PENDING_RETURN_APP.store(0, Ordering::Release);
                        tracing::warn!("intimacy/phone: could not return to phone home");
                        crate::people::undress::request_toast(
                            "WhatUp!",
                            "Unable to return to phone home. Please try again.",
                            4.0,
                        );
                    }
                    if pending_trans == TRANS_TO_TEXT_MESSENGER_CHATROOM
                        || pending_trans == TRANS_TO_APP_TEXT_MESSENGER
                    {
                        mark_chat_closed();
                        if ACTIVE_ESCORT_IDX.swap(-1, Ordering::AcqRel) >= 0 {
                            restore_mandy_chat_identity();
                        }
                        crate::people::undress::request_toast(
                            "WhatUp!",
                            "Unable to open the chat. Please try again.",
                            4.0,
                        );
                    }
                    tracing::warn!(
                        "intimacy/phone: deferred cellphone transition {pending_trans:#010x} timed out after {MAX_DEFERRED_TRANSITION_RETRIES} retries"
                    );
                }
            }
        }
    }

    // 4. Advance 1.5s "Typing..." delay -> post reply + native `Text_Alert` chime & queue companion!
    if ChatState::from_u8(CHAT_STATE.load(Ordering::Acquire)) == ChatState::MandyTyping {
        let done_at = TYPING_DONE_AT_MS.load(Ordering::Acquire);
        if done_at != 0 && now >= done_at {
            CHAT_STATE.store(ChatState::InviteAccepted as u8, Ordering::Release);
            TYPING_DONE_AT_MS.store(0, Ordering::Release);
            let snapped_idx = TYPING_ESCORT_IDX.swap(-1, Ordering::AcqRel);
            let escort_idx = if snapped_idx >= 0 {
                snapped_idx
            } else {
                ACTIVE_ESCORT_IDX.load(Ordering::Acquire)
            };
            // Resolve once. A disappearing card must never fall through to Mandy's invite.
            let partner = active_partner_info(escort_idx);
            if (STRANGERS_CHAT_OFFSET..STORY_MALE_CHAT_OFFSET).contains(&escort_idx)
                && (!crate::people::strangers::enabled()
                    || crate::ui::phone::pester::is_lucia_mode()
                    || partner.is_none())
            {
                CHAT_STATE.store(ChatState::ReadyToInvite as u8, Ordering::Release);
                return;
            }
            if let Some(partner) = partner {
                let near_crib = local_player_ped()
                    .and_then(crate::runtime::rva::entity_world_pos)
                    .is_some_and(|p| {
                        crate::interaction::companion::select_spawn_mode_live(p)
                            == crate::interaction::companion::SpawnMode::WalkUpAtJasonsCrib
                    });
                let reply_cstr = if near_crib {
                    partner.chat_reply_crib_cstr
                } else {
                    partner.chat_reply_spot_cstr
                };
                crate::vise::pause_entries::set_label(TXT_ESCORT_REPLY, Some(reply_cstr));
                unsafe {
                    let root = &mut *ROOT_DATA.get();
                    root.bodies[2].primary_text = TXT_ESCORT_REPLY;
                    root.bodies[2].primary_raw_text = localized_raw(reply_cstr);
                }
                play_text_alert_sound();
                sync_chat_header_props(false, true);
                notify_datamodel_property(&[
                    HASH_ROOT_MANDY,
                    HASH_FIELD_BODIES[2],
                    HASH_PRIMARY_TEXT,
                ]);
                notify_datamodel_property(&[
                    HASH_ROOT_MANDY,
                    HASH_FIELD_BODIES[2],
                    HASH_PRIMARY_RAW_TEXT,
                ]);
                if MANDY_CHAT_OPEN.load(Ordering::Acquire) {
                    LAST_FOCUSED_OBJ_ID.store(MANDY_RESP_INVITE_UID, Ordering::Release);
                    PENDING_CHAT_REFRESH.store(true, Ordering::Release);
                    notify_datamodel_property(&[
                        HASH_ROOT_MANDY,
                        HASH_FIELD_CHAT,
                        HASH_CONVERSATION_VIEW_DATA_LIST,
                    ]);
                }
                tracing::info!(
                    "intimacy/phone: partner '{}' replied (Text_Alert played, companion queued, rate=${})!",
                    partner.display_name,
                    partner.companion_spec.rate_usd
                );
            } else {
                unsafe {
                    let root = &mut *ROOT_DATA.get();
                    root.conv.body_label = TXT_PREVIEW_INVITED;
                    root.conv.body_raw_text = localized_raw(RAW_PREVIEW_INVITED);
                    root.conv.has_unread = u8::from(!MANDY_CHAT_OPEN.load(Ordering::Acquire));
                    root.bodies[2].primary_text = TXT_MSG_MANDY_REPLY;
                    root.bodies[2].primary_raw_text = localized_raw(RAW_MSG_MANDY_REPLY);
                }
                play_text_alert_sound();
                sync_chat_header_props(false, true);
                notify_datamodel_property(&[
                    HASH_ROOT_MANDY,
                    HASH_FIELD_BODIES[2],
                    HASH_PRIMARY_TEXT,
                ]);
                notify_datamodel_property(&[
                    HASH_ROOT_MANDY,
                    HASH_FIELD_BODIES[2],
                    HASH_PRIMARY_RAW_TEXT,
                ]);
                notify_datamodel_property(&[HASH_ROOT_MANDY, HASH_FIELD_CONV, HASH_BODY_LABEL]);
                notify_datamodel_property(&[HASH_ROOT_MANDY, HASH_FIELD_CONV, HASH_BODY_RAW_TEXT]);
                if MANDY_CHAT_OPEN.load(Ordering::Acquire) {
                    LAST_FOCUSED_OBJ_ID.store(MANDY_RESP_INVITE_UID, Ordering::Release);
                    PENDING_CHAT_REFRESH.store(true, Ordering::Release);
                    notify_datamodel_property(&[
                        HASH_ROOT_MANDY,
                        HASH_FIELD_CHAT,
                        HASH_CONVERSATION_VIEW_DATA_LIST,
                    ]);
                }
                tracing::info!("intimacy/phone: Mandy replied (Text_Alert played, invite queued)!");
            }
        }
    }

    if ChatState::from_u8(CHAT_STATE.load(Ordering::Acquire)) == ChatState::PhotoTyping {
        let done_at = TYPING_DONE_AT_MS.load(Ordering::Acquire);
        if done_at != 0 && now >= done_at {
            CHAT_STATE.store(ChatState::PhotoReceived as u8, Ordering::Release);
            TYPING_DONE_AT_MS.store(0, Ordering::Release);
            let request_idx = PHOTO_ESCORT_IDX.swap(-2, Ordering::AcqRel);
            let escort_idx = ACTIVE_ESCORT_IDX.load(Ordering::Acquire);
            if !photo_request_matches_active(request_idx, escort_idx) {
                CHAT_STATE.store(ChatState::ReadyToInvite as u8, Ordering::Release);
                TYPING_DONE_AT_MS.store(0, Ordering::Release);
                ACTIVE_PHOTO_TEX_ID.store(0, Ordering::Release);
                tracing::warn!(
                    "intimacy/phone: discarded photo response from stale chat (requested={request_idx}, active={escort_idx})"
                );
                return;
            }
            let photo_tex_id = choose_active_partner_photo(escort_idx);
            ACTIVE_PHOTO_TEX_ID.store(photo_tex_id, Ordering::Release);
            unsafe {
                let root = &mut *ROOT_DATA.get();
                if let Some((txd, txn)) = active_partner_photo_binding(escort_idx, photo_tex_id) {
                    set_chat_photo_binding(&mut root.image0, txd, txn);
                    tracing::info!(
                        "intimacy[photo-diag]: bound image slot={escort_idx} name={:?} tiled={photo_tex_id:#018x} txd={txd:#018x} txn={txn:#010x}",
                        active_partner_info(escort_idx).map(|p| p.display_name),
                    );
                } else {
                    tracing::warn!(
                        "intimacy/phone: photo texture has no card binding (tex={photo_tex_id:#018x})"
                    );
                }
                root.msgs[3].uid = MANDY_MSG_UID_BASE + 3;
            }
            play_text_alert_sound();
            sync_chat_header_props(false, true);
            if MANDY_CHAT_OPEN.load(Ordering::Acquire) {
                LAST_FOCUSED_OBJ_ID.store(MANDY_RESP_INVITE_UID, Ordering::Release);
                PENDING_CHAT_REFRESH.store(true, Ordering::Release);
                notify_datamodel_property(&[
                    HASH_ROOT_MANDY,
                    HASH_FIELD_CHAT,
                    HASH_CONVERSATION_VIEW_DATA_LIST,
                ]);
            }
            tracing::info!(
                "intimacy/phone: photo received (tex={photo_tex_id:#018x}); invite remains untouched"
            );
        }
    }

    // 5. Flush any deferred chatroom refresh from main thread (`tid != ui_owner_tid`), so
    //    `NotifyPropertyChanged` safely enqueues onto the UI thread's next pump without re-entrancy.
    if PENDING_CHAT_REFRESH.swap(false, Ordering::AcqRel) && MANDY_CHAT_OPEN.load(Ordering::Acquire)
    {
        let state = ChatState::from_u8(CHAT_STATE.load(Ordering::Acquire));
        sync_chat_header_props(state.is_typing(), !state.is_typing());
        notify_datamodel_property(&[
            HASH_ROOT_MANDY,
            HASH_FIELD_CHAT,
            HASH_CONVERSATION_VIEW_DATA_LIST,
        ]);
    }
}

/// Synchronizes Lucia's six story contacts and consumes VISE Select/Call events.
/// Runs only from the VISE script-thread pump; chat DataModel behavior remains unchanged.
pub(crate) fn pump_vise_contacts() {
    let desired = should_expose_lucia_contacts();
    for (slot, contact) in STORY_MALE_CONTACTS.iter().enumerate() {
        let name = contact
            .display_name_cstr
            .to_str()
            .expect("static story contact name is UTF-8");
        let subtitle = contact
            .preview_cstr
            .to_str()
            .expect("static story contact preview is UTF-8");
        let event = crate::ui::vise_bridge::pump_phone_contact(
            slot,
            desired,
            name,
            subtitle,
            contact.avatar_tex_id,
        );
        if matches!(
            event,
            crate::ui::vise_bridge::PhoneContactEventKind::Select
                | crate::ui::vise_bridge::PhoneContactEventKind::Call
        ) {
            open_story_male_chat(slot, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_chat_return_routes_only_to_its_source_app() {
        use crate::ui::vise_bridge::PhoneApp;
        assert_eq!(source_app_for_chat(0), Some(PhoneApp::Fappages));
        assert_eq!(
            source_app_for_chat(crate::ui::phone::fappages::AD_COUNT as i32 - 1),
            Some(PhoneApp::Fappages)
        );
        assert_eq!(
            source_app_for_chat(PESTER_CHAT_OFFSET),
            Some(PhoneApp::Pester)
        );
        assert_eq!(
            source_app_for_chat(STRANGERS_CHAT_OFFSET),
            Some(PhoneApp::Strangers)
        );
        assert_eq!(source_app_for_chat(-1), None);
        assert_eq!(source_app_for_chat(STORY_MALE_CHAT_OFFSET), None);
        assert_eq!(source_app_for_chat(JASON_LUCIA_CHAT_IDX), None);
        assert_eq!(pending_return_app(1), Some(PhoneApp::Fappages));
        assert_eq!(pending_return_app(2), Some(PhoneApp::Pester));
        assert_eq!(pending_return_app(3), Some(PhoneApp::Strangers));
        assert_eq!(pending_return_app(4), Some(PhoneApp::Rates));
        assert_eq!(pending_return_app(0), None);
    }

    #[test]
    fn app_returns_use_native_launch_after_exit_without_changing_strangers() {
        use crate::ui::vise_bridge::PhoneApp;
        assert_eq!(
            return_launch(PhoneApp::Fappages),
            ReturnLaunch::NativeFappages
        );
        assert_eq!(return_launch(PhoneApp::Pester), ReturnLaunch::NativePester);
        assert_eq!(return_launch(PhoneApp::Rates), ReturnLaunch::NativeRates);
        assert_eq!(
            return_launch(PhoneApp::Strangers),
            ReturnLaunch::Vise(PhoneApp::Strangers)
        );
        assert_eq!(
            return_attempt_after_transition(TRANS_EXIT_APP, Some(PhoneApp::Fappages), 1_000),
            Some(1_000 + DEFERRED_TRANSITION_RETRY_MS)
        );
        assert_eq!(
            return_attempt_after_transition(TRANS_EXIT_APP, Some(PhoneApp::Pester), 1_000),
            Some(1_000 + DEFERRED_TRANSITION_RETRY_MS)
        );
        assert_eq!(
            return_attempt_after_transition(TRANS_EXIT_APP, Some(PhoneApp::Rates), 1_000),
            Some(1_000 + DEFERRED_TRANSITION_RETRY_MS)
        );
        assert_eq!(
            return_attempt_after_transition(TRANS_EXIT_APP, Some(PhoneApp::Strangers), 1_000),
            None
        );
        assert_eq!(
            return_attempt_after_transition(
                TRANS_TO_TEXT_MESSENGER_MAIN,
                Some(PhoneApp::Fappages),
                1_000
            ),
            None
        );
        assert_eq!(
            return_attempt_after_transition(TRANS_EXIT_APP, None, 1_000),
            None
        );
    }

    #[test]
    fn app_chat_return_depends_on_invitation_sent() {
        use crate::ui::vise_bridge::PhoneApp;
        for (idx, app) in [
            (0, PhoneApp::Fappages),
            (
                crate::ui::phone::fappages::AD_COUNT as i32 - 1,
                PhoneApp::Fappages,
            ),
            (PESTER_CHAT_OFFSET, PhoneApp::Pester),
            (STRANGERS_CHAT_OFFSET - 1, PhoneApp::Pester),
        ] {
            assert_eq!(
                chat_return_destination(idx, false),
                ChatReturnDestination::App(app)
            );
            assert_eq!(
                chat_return_destination(idx, true),
                ChatReturnDestination::Home
            );
        }
        for sent in [false, true] {
            assert_eq!(
                chat_return_destination(STRANGERS_CHAT_OFFSET, sent),
                ChatReturnDestination::App(PhoneApp::Strangers)
            );
            assert_eq!(
                chat_return_destination(-1, sent),
                ChatReturnDestination::Original
            );
            assert_eq!(
                chat_return_destination(STORY_MALE_CHAT_OFFSET, sent),
                ChatReturnDestination::Original
            );
        }
    }

    #[test]
    fn fappages_whatup_detail_replaces_obsolete_prompt_and_marks_vip_price() {
        let body = "Old booking prompt~n~~n~Description with standard $250.";
        let standard = fappages_chat_detail("Headline", "Subtitle", body, None);
        assert_eq!(
            standard,
            "Headline~n~Subtitle~n~~n~Description with standard $250."
        );
        let vip = fappages_chat_detail(
            "Headline",
            "Subtitle",
            body,
            Some("Current VIP payment: $400."),
        );
        assert_eq!(
            vip,
            "Current VIP payment: $400.~n~~n~Headline~n~Subtitle~n~~n~Description with standard $250."
        );
        assert!(fappages_chat_detail("H", "S", "No prompt", None).ends_with("No prompt"));
        assert_eq!(
            crate::vise::i18n::translate_owned_for(
                "zh-CN",
                "Current VIP payment: $400. The listing below shows standard rates."
            ),
            "当前 VIP 收入：$400。以下广告显示的是标准费率。"
        );
    }

    #[test]
    fn photo_response_stays_bound_to_its_requesting_contact() {
        assert!(photo_request_matches_active(1_004, 1_004));
        assert!(!photo_request_matches_active(1_004, 2_003));
        assert!(!photo_request_matches_active(-1, -1));
    }

    #[test]
    fn photo_cards_use_native_texture_dictionary_binding() {
        let pester_slot = PESTER_CHAT_OFFSET;
        let pester_tex = crate::ui::phone::pester::active_profiles()[0].portrait_tex_id;
        assert_eq!(active_partner_photo_binding(pester_slot, pester_tex), None);
        let fappages_tex = crate::ui::phone::fappages::active_ads()[9].portrait_tex_id;
        assert_eq!(
            active_partner_photo_binding(9, fappages_tex),
            Some((fappages_tex, 0xE28D_877E))
        );
        assert_eq!(active_partner_photo_binding(-1, pester_tex), None);
        assert_eq!(active_partner_photo_binding(pester_slot, 0), None);
        let mut image = MandyImageData {
            primary_tiled_texture_id: 0,
            primary_txd: 0,
            primary_txn: 0,
            _pad: 0,
        };
        set_chat_photo_binding(&mut image, 42, 0);
        assert_eq!(
            (
                image.primary_tiled_texture_id,
                image.primary_txd,
                image.primary_txn
            ),
            (42, 0, 0)
        );
        set_chat_photo_binding(&mut image, fappages_tex, 0xE28D_877E);
        assert_eq!(
            (
                image.primary_tiled_texture_id,
                image.primary_txd,
                image.primary_txn
            ),
            (0, fappages_tex, 0xE28D_877E)
        );
    }

    #[test]
    fn photo_received_without_matching_resource_falls_back_to_ready() {
        assert_eq!(
            effective_chat_state(ChatState::PhotoReceived, false, 0x1234),
            ChatState::ReadyToInvite
        );
        assert_eq!(
            effective_chat_state(ChatState::PhotoReceived, true, 0),
            ChatState::ReadyToInvite
        );
        assert_eq!(
            effective_chat_state(ChatState::PhotoReceived, true, 0x1234),
            ChatState::PhotoReceived
        );
    }

    #[test]
    fn jason_date_conversations_follow_individual_unlocks() {
        assert_eq!(jason_date_conversation_fields(false, false).count(), 0);
        assert_eq!(
            jason_date_conversation_fields(true, false).collect::<Vec<_>>(),
            vec![HASH_FIELD_JASON_LUCIA_CONV]
        );
        assert_eq!(
            jason_date_conversation_fields(false, true).collect::<Vec<_>>(),
            vec![HASH_FIELD_CONV]
        );
        assert_eq!(
            jason_date_conversation_fields(true, true).collect::<Vec<_>>(),
            vec![HASH_FIELD_JASON_LUCIA_CONV, HASH_FIELD_CONV]
        );
    }

    #[test]
    fn date_conversation_names_are_distinct_and_localized() {
        let root = unsafe { &*ROOT_DATA.get() };
        assert_eq!(root.conv.header_label, TXT_MANDY_DATE_NAME);
        assert_eq!(
            root.jason_lucia_conv.header_label,
            TXT_JASON_LUCIA_DATE_NAME
        );
        for (raw, expected) in [
            (RAW_MANDY_DATE_NAME, "曼迪（约会）"),
            (RAW_LUCIA_DATE_NAME, "露西娅（约会）"),
        ] {
            assert_eq!(
                crate::vise::i18n::translate_for("zh-CN", raw.to_str().unwrap()),
                expected
            );
            assert_eq!(
                crate::vise::i18n::translate_for("en", raw.to_str().unwrap()),
                raw.to_str().unwrap()
            );
        }
    }

    #[test]
    fn mandy_phone_name_uses_mod_label_when_translation_exists() {
        assert_eq!(mandy_name_label(Some(c"曼迪")), TXT_MANDY_NAME);
        assert_eq!(
            mandy_name_label(Some(c"Another translation")),
            TXT_MANDY_NAME
        );
        assert_eq!(mandy_name_label(None), HASH_LABEL_MANDY);
        assert_eq!(
            crate::vise::i18n::translate_for("zh-CN", RAW_NAME_MANDY.to_str().unwrap()),
            "曼迪"
        );
        assert_eq!(
            crate::vise::i18n::translate_for("en", RAW_NAME_MANDY.to_str().unwrap()),
            "Mandy"
        );
    }

    #[test]
    fn lucia_incall_booking_prompts_are_translated() {
        for raw in [
            RAW_LUCIA_CLIENT_MSG_CRIB,
            RAW_LUCIA_CLIENT_MSG_SPOT,
            RAW_LUCIA_CLIENT_RESP_AGAIN,
        ] {
            let source = raw.to_str().unwrap();
            assert_ne!(
                crate::vise::i18n::translate_for("zh-CN", source),
                source,
                "untranslated incall chat text: {source}"
            );
        }

        let source = "Accept Mateo (+$400 VIP) — Come to my apartment";
        assert_ne!(
            crate::vise::i18n::translate_owned_for("zh-CN", source),
            source
        );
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
    fn quick_app_switch_does_not_replace_a_pending_invitation() {
        let mut q = PendingInvites::default();
        let first = crate::ui::phone::fappages::FAPPAGES_ADS[2].to_companion_spec(2);
        let next = crate::ui::phone::pester::PESTER_PROFILES[3].to_companion_spec(3);
        q.push(100, false, first);
        q.push(150, false, next);
        assert!(q.take_due(1599, false).is_none());
        assert_eq!(
            q.take_due(1600, false).unwrap().display_name,
            first.display_name
        );
        assert!(q.take_due(1649, false).is_none());
        assert_eq!(
            q.take_due(1650, false).unwrap().display_name,
            next.display_name
        );
        assert!(q.take_due(2000, false).is_none());
        q.push(2000, false, first);
        assert!(q.take_due(3500, true).is_none());
    }

    #[test]
    fn phone_datamodel_hashes_match_verified_names() {
        assert_eq!(HASH_UI_CONTACTS_APP, joaat_cs("UiContactsApp"));
        assert_eq!(HASH_CONTACTS_DATA_LIST, joaat_cs("_contactsDataList"));
        assert_eq!(HASH_UI_TEXT_MESSENGER_APP, joaat_cs("UiTextMessengerApp"));
        assert_eq!(
            HASH_CONVERSATIONS_DATA_LIST,
            joaat_cs("_conversationsDataList")
        );
        assert_eq!(
            HASH_CONVERSATION_VIEW_DATA_LIST,
            joaat_cs("_conversationViewDataList")
        );
        assert_eq!(
            HASH_CONVERSATION_VIEW_IS_TYPING,
            joaat_cs("_conversationViewIsTyping")
        );
        assert_eq!(HASH_GROUP_MEMBER_COUNT, joaat_cs("_groupMemberCount"));
        assert_eq!(HASH_ACCEPT_PROMPT_LABEL, joaat_cs("_acceptPromptLabel"));
        assert_eq!(
            HASH_ACCEPT_PROMPT_VISIBILITY,
            joaat_cs("_acceptPromptVisibility")
        );
        assert_eq!(HASH_BACK_PROMPT_LABEL, joaat_cs("_backPromptLabel"));
        assert_eq!(HASH_ENABLE_INPUTS, joaat_cs("_enableInputs"));
        assert_eq!(
            HASH_MEDIA_MODAL_TILED_TEXTURE_ID,
            joaat_cs("_mediaModalTiledTextureId")
        );
        assert_eq!(
            HASH_MEDIA_MODAL_PORTRAIT_TILED_TEXTURE_ID,
            joaat_cs("_mediaModalPortraitTiledTextureId")
        );
        assert_eq!(
            HASH_MEDIA_MODAL_LANDSCAPE_TILED_TEXTURE_ID,
            joaat_cs("_mediaModalLandscapeTiledTextureId")
        );
        assert_eq!(
            HASH_MEDIA_MODAL_TEXTURE_DICTIONARY,
            joaat_cs("_mediaModalTextureDictionary")
        );
        assert_eq!(HASH_MEDIA_MODAL_TEXTURE, joaat_cs("_mediaModalTexture"));
        assert_eq!(HASH_IS_MEDIA_VIDEO, joaat_cs("_isMediaVideo"));
        assert_eq!(
            HASH_NEXT_IMAGE_PROMPT_VISIBLE,
            joaat_cs("_nextImagePromptVisible")
        );
        assert_eq!(
            HASH_MEDIA_MODAL_BACK_BUTTON_VISIBLE,
            joaat_cs("_mediaModalBackButtonVisible")
        );
        assert_eq!(HASH_OBJECT_ID, joaat_cs("_objectId"));
        assert_eq!(HASH_CONTACT_NAME_LABEL, joaat_cs("_contactNameLabel"));
        assert_eq!(
            HASH_CONTACT_ICON_TEX_ID,
            joaat_cs("_contactIconTiledTextureId")
        );
        assert_eq!(HASH_NEW_CONTACT_VISIBLE, joaat_cs("_newContactVisible"));
        assert_eq!(HASH_HAS_UNREAD_MESSAGES, joaat_cs("_hasUnreadMessages"));
        assert_eq!(HASH_ICON_TILED_TEX_ID, joaat_cs("_iconTiledTextureId"));
        assert_eq!(HASH_HEADER_LABEL, joaat_cs("_headerLabel"));
        assert_eq!(HASH_BODY_LABEL, joaat_cs("_bodyLabel"));
        assert_eq!(HASH_UID, joaat_cs("_uId"));
        assert_eq!(HASH_DYNAMIC_CONTENT_LIST, joaat_cs("_dynamicContentList"));
        assert_eq!(HASH_PRIMARY_TEXT, joaat_cs("_primaryText"));
        assert_eq!(
            HASH_PRIMARY_TILED_TEXTURE_ID,
            joaat_cs("_primaryTiledTextureId")
        );
        assert_eq!(HASH_PRIMARY_TXD, joaat_cs("_primaryTxd"));
        assert_eq!(HASH_PRIMARY_TXN, joaat_cs("_primaryTxn"));
        assert_eq!(HASH_RESPONSE_TEXT, joaat_cs("_responseText"));
        assert_eq!(HASH_TPL_INCOMING_CS, joaat_cs("IncomingMessage"));
        assert_eq!(HASH_TPL_INCOMING_CI, joaat_ci("IncomingMessage"));
        assert_eq!(HASH_TPL_OUTGOING_CS, joaat_cs("OutgoingMessage"));
        assert_eq!(HASH_TPL_OUTGOING_CI, joaat_ci("OutgoingMessage"));
        assert_eq!(HASH_TPL_RESPONSE_CS, joaat_cs("Response"));
        assert_eq!(HASH_TPL_RESPONSE_CI, joaat_ci("Response"));
        assert_eq!(HASH_TPL_BODYTEXT_CS, joaat_cs("BodyText"));
        assert_eq!(HASH_TPL_BODYTEXT_CI, joaat_ci("BodyText"));
        assert_eq!(HASH_TPL_CARD_IMAGE_LARGE_CS, joaat_cs("Card_Image_Large"));
        assert_eq!(HASH_TPL_CARD_IMAGE_LARGE_CI, joaat_ci("Card_Image_Large"));
        assert_eq!(HASH_ROOT_MANDY, joaat_cs("IntimacyMandyRoot"));
        assert_eq!(HASH_STRUCT_MANDY_CONTACT, joaat_cs("IntimacyMandyContact"));
        assert_eq!(HASH_STRUCT_MANDY_CONV, joaat_cs("IntimacyMandyConv"));
        assert_eq!(HASH_STRUCT_MANDY_CHAT, joaat_cs("IntimacyMandyChat"));
        assert_eq!(HASH_STRUCT_MANDY_RESP, joaat_cs("IntimacyMandyResp0"));
        assert_eq!(HASH_STRUCT_MANDY_IMAGE, joaat_cs("IntimacyMandyImage"));
        assert_eq!(HASH_STRUCT_MANDY_MEDIA, joaat_cs("IntimacyMandyMedia"));
        assert_eq!(HASH_FIELD_CONTACT, joaat_cs("_contact"));
        assert_eq!(HASH_FIELD_CONV, joaat_cs("_conv"));
        assert_eq!(HASH_FIELD_CHAT, joaat_cs("_chat"));
        assert_eq!(HASH_FIELD_MSGS[0], joaat_cs("_msg0"));
        assert_eq!(HASH_FIELD_MSGS[1], joaat_cs("_msg1"));
        assert_eq!(HASH_FIELD_MSGS[2], joaat_cs("_msg2"));
        assert_eq!(HASH_FIELD_MSGS[3], joaat_cs("_msg3"));
        assert_eq!(HASH_FIELD_BODIES[0], joaat_cs("_body0"));
        assert_eq!(HASH_FIELD_BODIES[1], joaat_cs("_body1"));
        assert_eq!(HASH_FIELD_BODIES[2], joaat_cs("_body2"));
        assert_eq!(HASH_FIELD_BODIES[3], joaat_cs("_body3"));
        assert_eq!(HASH_FIELD_RESP0, joaat_cs("_resp0"));
        assert_eq!(HASH_FIELD_RESP1, joaat_cs("_resp1"));
        assert_eq!(HASH_FIELD_IMAGE0, joaat_cs("_image0"));
        assert_eq!(HASH_FIELD_MEDIA, joaat_cs("_media"));
        assert_eq!(TRANS_TO_APP_CONTACTS, joaat_ci("to_app_contacts"));
        assert_eq!(
            TRANS_TO_APP_TEXT_MESSENGER,
            joaat_ci("to_app_text_messenger")
        );
        assert_eq!(
            TRANS_TO_TEXT_MESSENGER_MAIN,
            joaat_ci("to_text_messenger_main")
        );
        assert_eq!(
            TRANS_TO_TEXT_MESSENGER_CHATROOM,
            joaat_ci("to_text_messenger_chatroom")
        );
        assert_eq!(
            TRANS_TO_TEXT_MESSENGER_MEDIA_MODAL,
            joaat_ci("to_text_messenger_media_modal")
        );
        assert!(is_mandy_chatroom_prop(HASH_HEADER_LABEL));
        assert!(is_mandy_chatroom_prop(HASH_CONVERSATION_VIEW_IS_TYPING));
        assert!(is_mandy_chatroom_prop(HASH_CONVERSATION_VIEW_DATA_LIST));
        assert!(!is_mandy_chatroom_prop(HASH_CONVERSATIONS_DATA_LIST));
        assert_eq!(
            crate::runtime::rva::MISSION_HASH_PIPEWORK,
            joaat_ci("com_kbos_neighb")
        );
    }

    #[test]
    fn cellphone_event_routing_is_isolated_to_mandy() {
        // 1. Focus on Mandy contact/conversation (`ITEM_FOCUSED`, `hash_param = MANDY_OBJ_ID`) -> tracks focus, passes through
        assert_eq!(
            classify_cellphone_event(EV_TYPE_ITEM_FOCUSED, MANDY_OBJ_ID, 0, false, true),
            (PhoneEventAction::PassThrough, Some(MANDY_OBJ_ID))
        );
        // 2. Direct select in Contacts (`ITEM_SELECTED`, `hash_param = MANDY_OBJ_ID`) -> opens Mandy chat
        assert_eq!(
            classify_cellphone_event(
                EV_TYPE_ITEM_SELECTED,
                MANDY_OBJ_ID,
                MANDY_OBJ_ID,
                false,
                true
            ),
            (PhoneEventAction::OpenMandyChat, None)
        );
        // 3. Screen Accept hotkey in WhatUp! (`EV_TYPE_HOTKEY`, `hash_param = ACCEPT`) while Mandy focused -> opens Mandy chat
        assert_eq!(
            classify_cellphone_event(EV_TYPE_HOTKEY, EV_ACCEPT_CI, MANDY_OBJ_ID, false, true),
            (PhoneEventAction::OpenMandyChat, None)
        );
        // 4. Unfocus event must NOT clobber focus before Accept arrives
        assert_eq!(
            classify_cellphone_event(
                EV_TYPE_ITEM_UNFOCUSED,
                MANDY_OBJ_ID,
                MANDY_OBJ_ID,
                false,
                true
            ),
            (PhoneEventAction::PassThrough, None)
        );
        // 5. Focus moves to vanilla contact (`ITEM_FOCUSED`, different hash_param) -> clears focus latch
        assert_eq!(
            classify_cellphone_event(EV_TYPE_ITEM_FOCUSED, 0xAAAA_BBBB, MANDY_OBJ_ID, false, true),
            (PhoneEventAction::PassThrough, Some(0))
        );
        // 6. Accept or ItemSelected on vanilla contact -> completely untouched
        assert_eq!(
            classify_cellphone_event(EV_TYPE_HOTKEY, EV_ACCEPT_CI, 0, false, true),
            (PhoneEventAction::PassThrough, None)
        );
        assert_eq!(
            classify_cellphone_event(EV_TYPE_ITEM_SELECTED, 0xAAAA_BBBB, 0, false, true),
            (PhoneEventAction::PassThrough, None)
        );
        // 7. Inside Mandy chatroom: focus response bubble -> tracks response focus
        assert_eq!(
            classify_cellphone_event(EV_TYPE_ITEM_FOCUSED, MANDY_RESP_INVITE_UID, 0, true, true),
            (PhoneEventAction::PassThrough, Some(MANDY_RESP_INVITE_UID))
        );
        // 8. Inside Mandy chatroom: screen Accept hotkey (`EV_TYPE_HOTKEY`, `hash_param = ACCEPT`) -> sends invite
        assert_eq!(
            classify_cellphone_event(
                EV_TYPE_HOTKEY,
                EV_ACCEPT_CI,
                MANDY_RESP_INVITE_UID,
                true,
                true
            ),
            (PhoneEventAction::SendMandyInvite, None)
        );
        assert_eq!(
            classify_cellphone_event(EV_TYPE_ITEM_FOCUSED, MANDY_RESP_PHOTO_UID, 0, true, true),
            (PhoneEventAction::PassThrough, Some(MANDY_RESP_PHOTO_UID))
        );
        assert_eq!(
            classify_cellphone_event(
                EV_TYPE_HOTKEY,
                EV_ACCEPT_CI,
                MANDY_RESP_PHOTO_UID,
                true,
                true
            ),
            (PhoneEventAction::RequestPhoto, None)
        );
        assert_eq!(
            classify_cellphone_event(
                EV_TYPE_ITEM_SELECTED,
                MANDY_RESP_PHOTO_UID,
                MANDY_RESP_PHOTO_UID,
                true,
                true
            ),
            (PhoneEventAction::RequestPhoto, None)
        );
        assert_eq!(
            classify_cellphone_event(
                EV_TYPE_ITEM_FOCUSED,
                MANDY_PHOTO_MSG_UID,
                MANDY_RESP_PHOTO_UID,
                true,
                true,
            ),
            (PhoneEventAction::PassThrough, Some(MANDY_PHOTO_MSG_UID))
        );
        assert_eq!(
            classify_cellphone_event(
                EV_TYPE_HOTKEY,
                EV_ACCEPT_CI,
                MANDY_PHOTO_MSG_UID,
                true,
                true,
            ),
            (PhoneEventAction::OpenPhotoModal, None)
        );
        // 9. Inside Mandy chatroom: Back hotkey (`EV_TYPE_HOTKEY`, `hash_param = EXIT`) -> exits Mandy chat & passes through
        assert_eq!(
            classify_cellphone_event(
                EV_TYPE_HOTKEY,
                EV_EXIT_CI,
                MANDY_RESP_INVITE_UID,
                true,
                true
            ),
            (PhoneEventAction::ExitMandyChatPassThrough, Some(0))
        );
        // 10. When not exposed (e.g. Pipework not done or on mission): always pass through
        assert_eq!(
            classify_cellphone_event(
                EV_TYPE_ITEM_SELECTED,
                MANDY_OBJ_ID,
                MANDY_OBJ_ID,
                false,
                false
            ),
            (PhoneEventAction::PassThrough, None)
        );
        // 11. Lucia story male contacts route cleanly by index (0..STORY_MALE_COUNT)
        for i in 0..STORY_MALE_COUNT {
            let oid = STORY_MALE_OBJ_ID_BASE + i as u32;
            assert_eq!(
                classify_cellphone_event(EV_TYPE_ITEM_FOCUSED, oid, 0, false, true),
                (PhoneEventAction::PassThrough, Some(oid))
            );
            assert_eq!(
                classify_cellphone_event(EV_TYPE_ITEM_SELECTED, oid, oid, false, true),
                (PhoneEventAction::OpenStoryMaleChat(i), None)
            );
            assert_eq!(
                classify_cellphone_event(EV_TYPE_HOTKEY, EV_ACCEPT_CI, oid, false, true),
                (PhoneEventAction::OpenStoryMaleChat(i), None)
            );
        }
        // 12. Jason's Lucia contact routes cleanly to OpenJasonLuciaChat
        assert_eq!(
            classify_cellphone_event(EV_TYPE_ITEM_FOCUSED, JASON_LUCIA_OBJ_ID, 0, false, true),
            (PhoneEventAction::PassThrough, Some(JASON_LUCIA_OBJ_ID))
        );
        assert_eq!(
            classify_cellphone_event(
                EV_TYPE_ITEM_SELECTED,
                JASON_LUCIA_OBJ_ID,
                JASON_LUCIA_OBJ_ID,
                false,
                true
            ),
            (PhoneEventAction::OpenJasonLuciaChat, None)
        );
        assert_eq!(
            classify_cellphone_event(
                EV_TYPE_HOTKEY,
                EV_ACCEPT_CI,
                JASON_LUCIA_OBJ_ID,
                false,
                true
            ),
            (PhoneEventAction::OpenJasonLuciaChat, None)
        );
    }

    #[test]
    fn deferred_phone_transitions_retry_and_suppress_stray_launch_events() {
        assert_eq!(
            resolve_deferred_transition_step(false, 1_000, MAX_DEFERRED_TRANSITION_RETRIES, 0),
            DeferredStepOutcome::Retry {
                retry_at_ms: 1_080,
                retries_left: MAX_DEFERRED_TRANSITION_RETRIES - 1,
            }
        );
        assert_eq!(
            resolve_deferred_transition_step(false, 3_000, 0, 0),
            DeferredStepOutcome::TimedOut
        );
        assert_eq!(
            resolve_deferred_transition_step(
                true,
                1_000,
                MAX_DEFERRED_TRANSITION_RETRIES,
                TRANS_TO_TEXT_MESSENGER_CHATROOM
            ),
            DeferredStepOutcome::Advanced {
                next_hash: TRANS_TO_TEXT_MESSENGER_CHATROOM,
                next_at_ms: 1_000 + DEFERRED_TRANSITION_STEP_MS,
                next_retries: MAX_DEFERRED_TRANSITION_RETRIES,
            }
        );
        assert_eq!(
            resolve_deferred_transition_step(true, 1_380, 23, 0),
            DeferredStepOutcome::Advanced {
                next_hash: 0,
                next_at_ms: 0,
                next_retries: 0,
            }
        );
        assert!(is_suppressed_during_pending_transition(
            EV_TYPE_ITEM_SELECTED,
            EV_LAUNCH_FOCUSED_CI
        ));
        assert!(is_suppressed_during_pending_transition(
            EV_TYPE_HOTKEY,
            EV_ACCEPT_CS
        ));
        assert!(!is_suppressed_during_pending_transition(
            EV_TYPE_HOTKEY,
            EV_EXIT_CI
        ));
        assert!(!is_suppressed_during_pending_transition(
            EV_TYPE_ITEM_FOCUSED,
            MANDY_OBJ_ID
        ));
        assert!(should_refresh_after_transition(
            TRANS_TO_TEXT_MESSENGER_CHATROOM,
            0,
            true
        ));
        assert!(!should_refresh_after_transition(
            TRANS_TO_TEXT_MESSENGER_CHATROOM,
            0,
            false
        ));
        assert!(!should_refresh_after_transition(
            TRANS_TO_APP_TEXT_MESSENGER,
            TRANS_TO_TEXT_MESSENGER_CHATROOM,
            true
        ));
    }

    #[test]
    fn photo_resources_exclude_avatar_only_contacts() {
        assert_eq!(active_partner_photo_count(JASON_LUCIA_CHAT_IDX), 0);
        for i in 0..STORY_MALE_COUNT {
            assert_eq!(
                active_partner_photo_count(STORY_MALE_CHAT_OFFSET + i as i32),
                0
            );
        }
        assert_eq!(active_partner_photo_count(-1), 0);
    }
}

pub(crate) mod fappages;
pub(crate) mod pester;
pub(crate) mod pester_assets;
