//! Mod lifecycle: VISE install/shutdown, hook placement, and public pump entry points.

use super::*;

#[must_use]
pub struct InstallReport {
    pub placed: usize,
    pub total: usize,
    /// Required hooks that failed; non-empty aborts plugin initialization.
    pub failures: Vec<String>,
    /// Coexist hooks installed in front of a foreign plugin's pure jump trampoline.
    pub chained: Vec<String>,
    /// Coexist hooks that could not be installed; only the affected feature degrades.
    pub degraded: Vec<String>,
    pub disabled: bool,
}

/// Installs the Intimacy Framework hooks before the title starts.
fn initialize_vise() -> Result<(), &'static str> {
    vise_bridge::initialize()
}

/// True while a native VISE choice dialog owns `INPUT_CONTEXT_A/X/Y/B`. The VISE plugin reads
/// this on the script tick to drive the game's `HUD_PauseMenu` background blur.
pub fn choice_blur_desired() -> bool {
    vise_bridge::choice_blur_desired()
}

/// Called from VISE's script-thread tick callback (`scrThread_interp` context) to pump the
/// queues that require a live `CGameScriptHandler*`, notably `REQUEST_ANIM_DICT` / PTFX loading
/// for all dance clips. Kept separate from the `scrThread::UpdateAll` (`tid == 0`) pump so we
/// neither hook `RVA_UNLOCK` nor break animation streaming.
pub fn pump_script_handler_locked() {
    undress::pump_script_handler_locked();
}

pub fn pump_model_outfits(invoke: impl FnMut(u64, &[u64]) -> Result<[u64; 4], i32>) {
    model_outfit::pump(invoke);
}

pub fn pump_vise_game_ui() {
    undress::pump_vise_toasts();
    vise_bridge::pump_listing_settings_diagnostics();
    fappages::pump_phone_prompt();
    pester::pump_phone_prompt();
    vise_bridge::pump_queued_phone_book_prompt();
    vise_bridge::pump_managed_prompts();
    vise_bridge::pump_scene_prompts();
    unsafe { ui::prompt::pump_native_tip_suppression(now_ms()) };
    person_capture::on_prompt_pressed(now_ms());
    phone::pump_vise_return_app();
    fappages::pump_vise_home_app();
    pester::pump_vise_home_apps();
    phone::pump_vise_contacts();
    if target::has_script_work() {
        target::pump_script_thread_locked();
    }
    if native_ui::has_page_work() {
        native_ui::pump_script_thread_locked();
    }
}

/// Ordered detour strategies for a hook, most-preferred first.
///
/// Since VISE 1.2.2 (core#637), the Host's own `register_hook` can chain onto another plugin's
/// `E9 rel32` / `FF25 abs64` trampoline: `EntryHook::install` skips the installed detour prefix
/// when comparing expected bytes, and `uninstall` refuses to unarm a stub a later hook depends on.
/// That gives us Host-managed trampoline ownership and works in both load orders, so it is always
/// tried first — even when the entry is not pristine. VISF's private front-chain remains a
/// `Coexist`-only fallback for older hosts and trampoline shapes the Host will not chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DetourStrategy {
    HostRegister,
    PrivateFrontChain,
}

fn detour_strategies(tier: hook_policy::HookTier) -> &'static [DetourStrategy] {
    match tier {
        hook_policy::HookTier::Coexist => &[
            DetourStrategy::HostRegister,
            DetourStrategy::PrivateFrontChain,
        ],
        hook_policy::HookTier::Required => &[DetourStrategy::HostRegister],
    }
}

/// Installs one detour under the coexistence policy.
///
/// `Required` hooks abort initialization on failure. Every hook first tries the Host's
/// `register_hook` (which natively chains foreign trampolines on VISE 1.2.2+); `Coexist` hooks
/// then fall back to a private front-chain on a foreign plugin's pure jump trampoline, and finally
/// degrade only the associated feature instead of taking down the whole plugin.
fn install_hook(
    base: usize,
    name: &str,
    rva: usize,
    entry: &[u8],
    rip_rel: &[usize],
    hook_fn: usize,
    orig: &AtomicUsize,
    report: &mut InstallReport,
) {
    let target = base + rva;
    let tier = hook_policy::tier_for_rva(rva);
    let pristine = rva::check_bytes(target, entry);

    let mut result = Err(format!("entry bytes changed at +{rva:#x}"));
    let mut chained_by = None;
    for strategy in detour_strategies(tier) {
        result = match strategy {
            DetourStrategy::HostRegister => {
                crate::vise::host::detour_rip(target, entry, rip_rel, hook_fn, orig)
            }
            DetourStrategy::PrivateFrontChain => {
                if !crate::vise::host::chainable_detour_available() {
                    continue;
                }
                crate::vise::host::detour_chainable(target, hook_fn, orig)
            }
        };
        if result.is_ok() {
            if !pristine {
                chained_by = Some(match strategy {
                    DetourStrategy::HostRegister => "host",
                    DetourStrategy::PrivateFrontChain => "private",
                });
            }
            break;
        }
    }

    match result {
        Ok(()) => {
            report.placed += 1;
            if !pristine {
                hook_policy::note_coexist_entry();
                report.chained.push(format!("{name} (+{rva:#x})"));
                tracing::info!(
                    "intimacy: chained {name} (+{rva:#x}) onto foreign trampoline via {} register_hook",
                    chained_by.unwrap_or("host")
                );
            }
        }
        Err(e) => {
            if tier == hook_policy::HookTier::Required {
                tracing::warn!("intimacy: failed to hook {name} (+{rva:#x}): {e}");
                report.failures.push(format!("{name} (+{rva:#x}): {e}"));
            } else {
                hook_policy::note_coexist_entry();
                hook_policy::note_hook_failed(rva);
                let feature = hook_policy::Feature::from_rva(rva);
                let hint = feature.map(hook_policy::remediation_hint).unwrap_or("");
                let label = feature.map(|f| f.label()).unwrap_or("unknown");
                tracing::warn!(
                    "intimacy: coexistence feature '{label}' degraded — {name} (+{rva:#x}): {e}; {hint}"
                );
                report
                    .degraded
                    .push(format!("{label} ({name} +{rva:#x}): {e}"));
            }
        }
    }
}

pub fn install(base: usize) -> InstallReport {
    let _ = START_INSTANT.set(Instant::now());
    if let Err(error) = initialize_vise() {
        tracing::error!("intimacy: VISE Game UI bridge is required: {error}");
        return InstallReport {
            placed: 0,
            total: 0,
            failures: vec![format!("VISE Game UI bridge unavailable: {error}")],
            chained: Vec::new(),
            degraded: Vec::new(),
            disabled: false,
        };
    }
    keybinds::init();
    // Note: 0x04DA4DB0 (crSkeleton::Update / C3) is intentionally left untouched.
    // Modmee 0.42.7's `st_hook_plan` and Kerosene's bodyshape both gate on that entry's
    // 16-byte native prologue; even a pass-through detour there makes them refuse to
    // install their sculpt/fit/bounce pose hook. Our C4 PoseAndUpdateFused hook is the
    // real scene-pose entry and needs no C3 hook.
    let hooks: &[(&str, usize, &[u8], usize, &AtomicUsize)] = &[
        (
            "crSkeleton::PoseAndUpdateFused",
            RVA_CR_SKELETON_POSE_UPDATE,
            ENTRY_CR_SKELETON_POSE_UPDATE,
            skeleton::hook_pose_update as *const () as usize,
            &skeleton::ORIG_POSE_UPDATE,
        ),
        (
            "crExpressions::ProcessAll (FaceEngine)",
            RVA_CR_EXPR_PROCESS_ALL,
            ENTRY_CR_EXPR_PROCESS_ALL,
            skeleton::hook_expr_process_all as *const () as usize,
            &skeleton::ORIG_EXPR_PROCESS_ALL,
        ),
        (
            "smhGroomInstance::UpdateBBox",
            RVA_SMH_UPDATE_BBOX,
            ENTRY_SMH_UPDATE_BBOX,
            skeleton::hook_update_groom_bbox as *const () as usize,
            &skeleton::ORIG_SMH_UPDATE_BBOX,
        ),
        (
            "smhGroomInstance::BuildSimDispatch (scene strand-hair sim suppression)",
            RVA_SMH_BUILD_SIM_DISPATCH,
            ENTRY_SMH_BUILD_SIM_DISPATCH,
            skeleton::hook_smh_build_sim_dispatch as *const () as usize,
            &skeleton::ORIG_SMH_BUILD_SIM_DISPATCH,
        ),
        (
            "CAnimDirectorComponentSecMo::SyncNodeFlags (scene cloth/secmo suppression)",
            RVA_SECMO_SYNC_NODE_FLAGS,
            ENTRY_SECMO_SYNC_NODE_FLAGS,
            skeleton::hook_secmo_sync_node_flags as *const () as usize,
            &skeleton::ORIG_SECMO_SYNC_NODE_FLAGS,
        ),
        (
            "CAnimDirectorComponentSecMo::InitNodeFlags (scene cloth/secmo init suppression)",
            RVA_SECMO_INIT_NODE_FLAGS,
            ENTRY_SECMO_INIT_NODE_FLAGS,
            skeleton::hook_secmo_init_node_flags as *const () as usize,
            &skeleton::ORIG_SECMO_INIT_NODE_FLAGS,
        ),
        (
            "camManager::PropagateFrame",
            RVA_PROPAGATE_FRAME,
            ENTRY_PROPAGATE_FRAME,
            hook_propagate_frame_with_tick as *const () as usize,
            &camera::ORIG_PROPAGATE,
        ),
        (
            "aud_speech_line_play_q",
            RVA_AUD_SPEECH_PLAY,
            ENTRY_AUD_SPEECH_PLAY,
            mandy_sink::hook_speech_line_play as *const () as usize,
            &mandy_sink::ORIG_SPEECH_PLAY,
        ),
        (
            "scrThread::UpdateAll (Pipework mission pause)",
            RVA_SCR_UPDATE_ALL,
            ENTRY_SCR_UPDATE_ALL,
            mandy_sink::hook_scr_update_all as *const () as usize,
            &mandy_sink::ORIG_SCR_UPDATE_ALL,
        ),
        (
            "CControl::Update (scene gameplay control lock)",
            rva::RVA_CONTROL_UPDATE,
            rva::ENTRY_CONTROL_UPDATE,
            mandy_sink::hook_control_update as *const () as usize,
            &mandy_sink::ORIG_CONTROL_UPDATE,
        ),
        (
            "scrFiberScheduler::DrainPending (Pipework async fibers)",
            RVA_SCR_FIBER_DRAIN,
            ENTRY_SCR_FIBER_DRAIN,
            mandy_sink::hook_scr_fiber_drain as *const () as usize,
            &mandy_sink::ORIG_SCR_FIBER_DRAIN,
        ),
        (
            "CConversationDirector::Update (Pipework dialogue pause)",
            RVA_CONV_DIR_UPDATE,
            ENTRY_CONV_DIR_UPDATE,
            mandy_sink::hook_conv_dir_update as *const () as usize,
            &mandy_sink::ORIG_CONV_DIR_UPDATE,
        ),
        (
            "audNorthAudioEngine::UnPause (Phase B speech-only audio pause)",
            RVA_AUDIO_UNPAUSE,
            ENTRY_AUDIO_UNPAUSE,
            mandy_sink::hook_audio_unpause as *const () as usize,
            &mandy_sink::ORIG_AUDIO_UNPAUSE,
        ),
        (
            "ComputeSpeechTimerId (isolate gameplay speech onto Timer[6])",
            RVA_COMPUTE_SPEECH_TIMER_ID,
            ENTRY_COMPUTE_SPEECH_TIMER_ID,
            mandy_sink::hook_compute_speech_timer_id as *const () as usize,
            &mandy_sink::ORIG_COMPUTE_SPEECH_TIMER_ID,
        ),
        (
            "StopLiveSpeech (intimacy vocalization stop-reason observer)",
            RVA_STOP_LIVE_SPEECH,
            ENTRY_STOP_LIVE_SPEECH,
            audio::hook_stop_live_speech as *const () as usize,
            &audio::ORIG_STOP_LIVE_SPEECH,
        ),
        (
            "CAnimSceneManager::Update (Pipework AnimScene pause)",
            RVA_ANIM_SCENE_MGR_UPDATE,
            ENTRY_ANIM_SCENE_MGR_UPDATE,
            mandy_sink::hook_anim_scene_mgr_update as *const () as usize,
            &mandy_sink::ORIG_ANIM_SCENE_MGR_UPDATE,
        ),
        (
            "CAnimSceneManager::UpdateStage (Pipework AnimScene transform pause)",
            RVA_ANIM_SCENE_UPDATE_STAGE,
            ENTRY_ANIM_SCENE_UPDATE_STAGE,
            mandy_sink::hook_anim_scene_update_stage as *const () as usize,
            &mandy_sink::ORIG_ANIM_SCENE_UPDATE_STAGE,
        ),
        (
            "CAnimSceneManager::UpdateEventsStage (Pipework AnimScene events 0..8)",
            RVA_ANIM_SCENE_EVENTS_STAGE,
            ENTRY_ANIM_SCENE_EVENTS_STAGE,
            mandy_sink::hook_anim_scene_events_stage as *const () as usize,
            &mandy_sink::ORIG_ANIM_SCENE_EVENTS_STAGE,
        ),
        (
            "CAnimSceneEntity::UpdateAllStages (Pipework AnimSceneEntity list)",
            RVA_ANIM_SCENE_ENTITY_STAGE,
            ENTRY_ANIM_SCENE_ENTITY_STAGE,
            mandy_sink::hook_anim_scene_entity_stage as *const () as usize,
            &mandy_sink::ORIG_ANIM_SCENE_ENTITY_STAGE,
        ),
        (
            "aiTaskTree::UpdateTask (per-actor CTask freeze)",
            RVA_AI_TASK_UPDATE,
            ENTRY_AI_TASK_UPDATE,
            mandy_sink::hook_ai_task_update as *const () as usize,
            &mandy_sink::ORIG_AI_TASK_UPDATE,
        ),
        (
            "crClipDict::FindClip (unknown clip hash observation)",
            RVA_CLIP_LOOKUP,
            ENTRY_CLIP_LOOKUP,
            mandy_sink::hook_clip_lookup as *const () as usize,
            &mandy_sink::ORIG_CLIP_LOOKUP,
        ),
        (
            "fwAnimDirector::PlayClip (per-target clip hash observation)",
            RVA_ANIM_PLAY_CLIP,
            ENTRY_ANIM_PLAY_CLIP,
            mandy_sink::hook_anim_play_clip as *const () as usize,
            &mandy_sink::ORIG_ANIM_PLAY_CLIP,
        ),
        (
            "fwAnimDirector::IsPlayingAnim (per-target director discovery)",
            RVA_IS_PLAYING_ANIM_CORE,
            ENTRY_IS_PLAYING_ANIM_CORE,
            mandy_sink::hook_is_playing_anim_core as *const () as usize,
            &mandy_sink::ORIG_IS_PLAYING_ANIM_CORE,
        ),
        (
            "fwAnimDirector::UpdateMotionTree (per-actor clip freeze)",
            RVA_ANIM_DIR_UPDATE_MOTION,
            ENTRY_ANIM_DIR_UPDATE_MOTION,
            mandy_sink::hook_anim_dir_update_motion as *const () as usize,
            &mandy_sink::ORIG_ANIM_DIR_UPDATE_MOTION,
        ),
        (
            "Native::GET_GAME_TIMER (script pause-delta compensation)",
            RVA_NATIVE_GET_GAME_TIMER,
            ENTRY_NATIVE_SIMPLE_TIMER,
            mandy_sink::hook_native_get_game_timer as *const () as usize,
            &mandy_sink::ORIG_NATIVE_GET_GAME_TIMER,
        ),
        (
            "Native::GET_UNSCALED_TIMER (script pause-delta compensation)",
            RVA_NATIVE_GET_UNSCALED_TIMER,
            ENTRY_NATIVE_SIMPLE_TIMER,
            mandy_sink::hook_native_get_unscaled_timer as *const () as usize,
            &mandy_sink::ORIG_NATIVE_GET_UNSCALED_TIMER,
        ),
        (
            "Native::GET_FRAME_COUNT (script pause-delta compensation)",
            RVA_NATIVE_GET_FRAME_COUNT,
            ENTRY_NATIVE_SIMPLE_TIMER,
            mandy_sink::hook_native_get_frame_count as *const () as usize,
            &mandy_sink::ORIG_NATIVE_GET_FRAME_COUNT,
        ),
        (
            "Native::GET_GAME_TIMER_SECS (script pause-delta compensation)",
            RVA_NATIVE_GET_GAME_TIMER_SECS,
            ENTRY_NATIVE_GET_GAME_TIMER_SECS,
            mandy_sink::hook_native_get_game_timer_secs as *const () as usize,
            &mandy_sink::ORIG_NATIVE_GET_GAME_TIMER_SECS,
        ),
        (
            "CPed::SetMatrix (locked actor snap-back guard)",
            RVA_PED_SET_MATRIX,
            ENTRY_PED_SET_MATRIX,
            undress::hook_ped_set_matrix as *const () as usize,
            &undress::ORIG_PED_SET_MATRIX,
        ),
        (
            "CEntity::SetPosition (locked actor snap-back guard)",
            RVA_ENTITY_SET_POSITION,
            ENTRY_ENTITY_SET_POSITION,
            undress::hook_entity_set_position as *const () as usize,
            &undress::ORIG_ENTITY_SET_POSITION,
        ),
        (
            "CanPedBeDeleted (active scene partner despawn guard)",
            RVA_CAN_PED_BE_DELETED,
            ENTRY_CAN_PED_BE_DELETED,
            undress::hook_can_ped_be_deleted as *const () as usize,
            &undress::ORIG_CAN_PED_BE_DELETED,
        ),
        (
            "CEntity::QueueDestroy (active scene partner destroy guard)",
            RVA_QUEUE_DESTROY_ENTITY,
            ENTRY_QUEUE_DESTROY_ENTITY,
            undress::hook_queue_destroy_entity as *const () as usize,
            &undress::ORIG_QUEUE_DESTROY_ENTITY,
        ),
        (
            "CPed::Destroy (direct ped destroy guard)",
            RVA_DESTROY_PED,
            ENTRY_DESTROY_PED,
            undress::hook_destroy_ped as *const () as usize,
            &undress::ORIG_DESTROY_PED,
        ),
        (
            "CVehicle::Destroy (direct vehicle destroy guard)",
            RVA_DESTROY_VEHICLE,
            ENTRY_DESTROY_VEHICLE,
            undress::hook_destroy_vehicle as *const () as usize,
            &undress::ORIG_DESTROY_VEHICLE,
        ),
        (
            "ReqApply (own atomic outfit allow-list)",
            rva::RVA_REQ_APPLY,
            rva::ENTRY_REQ_APPLY,
            undress::hook_req_apply as *const () as usize,
            &undress::ORIG_REQ_APPLY,
        ),
        (
            "APPLY_OUTFIT (stripped scene actor anti-redress guard)",
            rva::RVA_APPLY_OUTFIT,
            rva::ENTRY_APPLY_OUTFIT,
            undress::hook_apply_outfit as *const () as usize,
            &undress::ORIG_APPLY_OUTFIT,
        ),
        (
            "UIItemCreator::OnFullRefresh (native Contacts & WhatUp! Mandy injection)",
            RVA_UI_ITEM_CREATOR_FULL_REFRESH,
            ENTRY_UI_ITEM_CREATOR_FULL_REFRESH,
            phone::hook_ui_item_creator_full_refresh as *const () as usize,
            &phone::ORIG_UI_ITEM_CREATOR_FULL_REFRESH,
        ),
        (
            "UIItemCreator::OnCollectionChanged (Mandy chatroom protection)",
            RVA_UI_ITEM_CREATOR_COLL_CHANGED,
            ENTRY_UI_ITEM_CREATOR_COLL_CHANGED,
            phone::hook_ui_item_creator_coll_changed as *const () as usize,
            &phone::ORIG_UI_ITEM_CREATOR_COLL_CHANGED,
        ),
        (
            "UIObjTemplate::OnFullRefresh (Mandy phone binding probe)",
            RVA_UI_OBJ_TEMPLATE_FULL_REFRESH,
            ENTRY_UI_OBJ_TEMPLATE_FULL_REFRESH,
            phone::hook_ui_obj_template_full_refresh as *const () as usize,
            &phone::ORIG_UI_OBJ_TEMPLATE_FULL_REFRESH,
        ),
        (
            "UIDataModelPath::Canonicalize (Mandy chatroom native binding router)",
            RVA_UI_DATAMODEL_PATH_CANONICALIZE,
            ENTRY_UI_DATAMODEL_PATH_CANONICALIZE,
            phone::hook_ui_datamodel_path_canonicalize as *const () as usize,
            &phone::ORIG_UI_DATAMODEL_PATH_CANONICALIZE,
        ),
        (
            "IsJumpOrClimbBlocked (club shift stage climb unlock)",
            RVA_IS_JUMP_OR_CLIMB_BLOCKED,
            ENTRY_IS_JUMP_OR_CLIMB_BLOCKED,
            strip_club::hook_is_jump_or_climb_blocked as *const () as usize,
            &strip_club::ORIG_IS_JUMP_OR_CLIMB_BLOCKED,
        ),
        (
            "IsPosInRestrictedClimbZone (club shift stage ledge unlock)",
            RVA_IS_POS_IN_RESTRICTED_CLIMB_ZONE,
            ENTRY_IS_POS_IN_RESTRICTED_CLIMB_ZONE,
            strip_club::hook_is_pos_in_restricted_climb_zone as *const () as usize,
            &strip_club::ORIG_IS_POS_IN_RESTRICTED_CLIMB_ZONE,
        ),
        (
            "ProcessPedBlockingVolumePushOut (club shift stage surface unlock)",
            RVA_PROCESS_PED_BLOCKING_PUSH_OUT,
            ENTRY_PROCESS_PED_BLOCKING_PUSH_OUT,
            strip_club::hook_process_ped_blocking_push_out as *const () as usize,
            &strip_club::ORIG_PROCESS_PED_BLOCKING_PUSH_OUT,
        ),
        (
            "CUiPrompt::SetFlag (Lucia solo shift throw-cash + 919 cover prompt suppression)",
            ui::prompt::RVA_UIPROMPT_SET_FLAG,
            ui::prompt::ENTRY_UIPROMPT_SET_FLAG,
            ui::prompt::hook_ui_prompt_set_flag as *const () as usize,
            &ui::prompt::ORIG_UIPROMPT_SET_FLAG,
        ),
        (
            "CInventory::RemoveItemAutoResolve (Lucia 919 work-shift cover charge waiver)",
            crate::runtime::rva::RVA_INV_REMOVE_ITEM_AUTO,
            crate::runtime::rva::ENTRY_INV_REMOVE_ITEM_AUTO,
            ui::prompt::hook_inv_remove_item_auto as *const () as usize,
            &ui::prompt::ORIG_INV_REMOVE_ITEM_AUTO,
        ),
    ];

    let total_hooks = hooks.len() + 2;
    BASE.store(base, Ordering::Release);
    hook_policy::reset_for_install();
    // Start every boot in the flow-unentered state: no locked peds, no scope stacks, no
    // baselines. Modmee's initial dress-gate load is therefore never vetoed by stale state.
    crate::people::outfit_scope::reset_for_install();
    if let Err(e) = rva::verify_all_entries_excluding(base, hook_policy::CONFLICT_RVAS) {
        tracing::warn!(
            "intimacy: entry-byte check failed ({e}) — 0/{total_hooks} hooks placed (different game build?)"
        );
        return InstallReport {
            placed: 0,
            total: total_hooks,
            failures: vec![format!("entry-byte check failed: {e}")],
            chained: Vec::new(),
            degraded: Vec::new(),
            disabled: false,
        };
    }

    let mut report = InstallReport {
        placed: 0,
        total: total_hooks,
        failures: Vec::new(),
        chained: Vec::new(),
        degraded: Vec::new(),
        disabled: false,
    };
    for &(name, rva, entry, hook_fn, orig) in hooks {
        install_hook(base, name, rva, entry, &[], hook_fn, orig, &mut report);
    }
    install_hook(
        base,
        "UIScriptEventMgr::PushEvent",
        RVA_UI_SCRIPT_EVENT_PUSH,
        ENTRY_UI_SCRIPT_EVENT_PUSH,
        &[],
        phone::hook_ui_script_event_push as *const () as usize,
        &phone::ORIG_UI_SCRIPT_EVENT_PUSH,
        &mut report,
    );
    install_hook(
        base,
        "EveryFrameStreamTick",
        RVA_EVERY_FRAME_STREAM,
        ENTRY_EVERY_FRAME_STREAM,
        RIP_REL_EVERY_FRAME_STREAM,
        undress::hook_every_frame_stream as *const () as usize,
        &undress::ORIG_EVERY_FRAME_STREAM,
        &mut report,
    );

    phone::register_labels();
    fappages::register_labels();
    pester::register_labels();
    let pack_count = packs().lock().map(|g| g.len()).unwrap_or(0);
    mouse::start();
    // Vtable slots are a process-wide side effect: never install them when a required
    // inline hook failed and init is about to abort (abort_plugin_init -> shutdown restores
    // them anyway, but avoiding the write removes the window entirely).
    let (pad_ok, ds_trig_ok) = if report.failures.is_empty() {
        dualsense::install_pad_hooks(base)
    } else {
        tracing::warn!(
            "intimacy: skipping DualSense vtable hooks after {} required hook failure(s)",
            report.failures.len()
        );
        (false, false)
    };
    strangers::initialize();
    // Load user `[sounds]` folders (created empty on first run) for the sound/bark mixer.
    sounds::init();
    ambient::npc::witness::set_enabled(ambient::npc_tuning::witness_enabled());
    ambient::npc::cheer::set_enabled(ambient::npc_tuning::crowd_enabled());
    ambient::npc::npc_sex::set_enabled(ambient::npc_tuning::npc_sex_enabled());
    settings::register_switches();
    apply_haptics_setting();
    let _ = Duration::from_millis(0);
    let ini_display = crate::vise::switches::resolved_ini_path()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "<none>".into());
    let placed = report.placed;
    let total_hooks = report.total;
    let chained = report.chained.len();
    let degraded = report.degraded.len();
    let degraded_names: Vec<&str> = hook_policy::degraded_features()
        .into_iter()
        .map(|f| f.label())
        .collect();
    tracing::info!(
        "intimacy: {placed}/{total_hooks} hooks placed ({chained} front-chained, {degraded} coexist-degraded=[{}]) + pad={pad_ok} ds_trig={ds_trig_ok} ({pack_count} animation pack(s) ready, enabled={}, phone={}, fappages={}, pester={}, ds_haptics={}, ds_triggers={}, ini={ini_display})",
        degraded_names.join(", "),
        is_enabled(),
        phone::enabled(),
        fappages::is_enabled(),
        pester::is_enabled(),
        HAPTICS_NAMES[DS_HAPTICS_CHOICE.load(Ordering::Acquire)],
        DS_TRIGGERS_ON.load(Ordering::Acquire),
    );
    report
}

/// Stops process-owned input resources before a managed plugin module unloads.
pub fn shutdown() {
    if is_scene_active() {
        stop_scene("VISE plugin shutdown");
    }
    companion::request_abort();
    escort::request_abort("VISE plugin shutdown");
    flirt::request_abort("VISE plugin shutdown");
    strip_club::request_abort("VISE plugin shutdown");
    prompt::hide_all();
    prompt::set_phone_book_prompt(None);
    vise_bridge::set_scene_prompts_desired(false);
    target::release_entry(target::TargetedOwner::StreetFlirt);
    target::release_entry(target::TargetedOwner::ClubPrivateDance);
    vise_bridge::request_close_choice();
    vise_bridge::shutdown_listing_settings();
    undress::request_restore_all();
    mouse::shutdown();
    dualsense::restore_pad_hooks();
    crate::vise::switches::shutdown_saver();
}

#[cfg(test)]
mod detour_strategy_tests {
    use super::*;

    #[test]
    fn host_register_hook_is_always_tried_first() {
        assert_eq!(
            detour_strategies(hook_policy::HookTier::Required),
            &[DetourStrategy::HostRegister]
        );
        assert_eq!(
            detour_strategies(hook_policy::HookTier::Coexist),
            &[
                DetourStrategy::HostRegister,
                DetourStrategy::PrivateFrontChain,
            ]
        );
        // VISE 1.2.2+ chains foreign trampolines in the Host, so the private front-chain
        // is only a fallback — never the first attempt, and never used for Required hooks.
        for tier in [
            hook_policy::HookTier::Required,
            hook_policy::HookTier::Coexist,
        ] {
            assert_eq!(detour_strategies(tier)[0], DetourStrategy::HostRegister);
        }
    }
}
