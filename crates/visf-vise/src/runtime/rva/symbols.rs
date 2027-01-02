//! Verified RVAs, native prologue bytes, structure offsets and model/genital keys for
//! `game_scarlett_master.exe` (Xbox Series X 1.0.2.1).
//!
//! Every entry was confirmed against the 1.0.2.1 image; entries without a byte prologue are
//! direct call targets or data offsets rather than verified hook sites.

/// `crSkeleton::PoseAndUpdateFused(crSkeleton*, crFrameData*, u16*)` (`0x144DA5740`).
/// Main per-frame ped animation worker entry (`0x142BB4390` & `0x1448AB3F0`) that writes BOTH
/// local (`pose_buf + slot*0x30`) and object (`pose_buf + N*0x30 + 0x30 + slot*0x30`) transforms.
pub const RVA_CR_SKELETON_POSE_UPDATE: usize = 0x04DA_5740;
pub const ENTRY_CR_SKELETON_POSE_UPDATE: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53,
];

/// `crExpressions::ProcessAll(crExpressions*, crFrameProxy*, expr_ctx*, scratch*, u32, usize)` (`0x14011B580`).
/// Evaluates Rockstar's `FaceEngine` facial rig expressions & GPU `MorphShape` weights from `crFrame`
/// (`[frame_proxy + 0x08] = crSkeleton*`, `[frame_proxy + 0x20] = crFrame*`).
pub const RVA_CR_EXPR_PROCESS_ALL: usize = 0x0011_B580;
pub const ENTRY_CR_EXPR_PROCESS_ALL: &[u8] = &[
    0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x78,
];

/// `crSkeleton::ComputeUnremappedBoneObjectTransform(crSkeleton*, Transform48* out, i32 bone_idx)` (`0x144DA5AE0`).
pub const RVA_COMPUTE_BONE_OBJ: usize = 0x04DA_5AE0;
pub const ENTRY_COMPUTE_BONE_OBJ: &[u8] = &[0x56, 0x57, 0x48, 0x81, 0xEC, 0xA8, 0x00, 0x00, 0x00];

/// `smhGroomInstance::UpdateBBox(groom, out_bbox, skel, lod, expand)` (`0x144EDDD90`).
/// Sole per-frame updater of `groom[+0x60..+0x6B]` (packed FP16 quantization AABB used by
/// `smh_pose_0CS_UpdatePosePosition` and `smh_draw_64CS_VisHair`).
pub const RVA_SMH_UPDATE_BBOX: usize = 0x04ED_DD90;
pub const ENTRY_SMH_UPDATE_BBOX: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x90, 0x00, 0x00,
    0x00,
];

/// `smhGroomInstance::PackBBox(groom, min_vec4, max_vec4)` (`0x144EDE010`).
pub const RVA_SMH_PACK_BBOX: usize = 0x04ED_E010;
pub const ENTRY_SMH_PACK_BBOX: &[u8] = &[
    0xC5, 0xF8, 0x28, 0x02, 0xC5, 0xE8, 0x57, 0xD2, 0xC4, 0xC1, 0x78, 0x28, 0x08,
];

/// `smhGroom::ComputeSkinnedBBox(out_bbox, asset, skel, out_sec, out_scale, has_extra)` (`0x144EDE150`).
pub const RVA_SMH_COMPUTE_BBOX: usize = 0x04ED_E150;
pub const ENTRY_SMH_COMPUTE_BBOX: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53,
];

/// `smhGroomInstance::BuildSimDispatch(groom, out_dispatch)` (`0x1451FC540`, sole caller `0x142BD4920`).
/// Populates the per-frame GPU strand-hair simulation dispatch struct:
/// - `[out_dispatch + 0xE8] & 0x02`: enables GPU `smh_sim` compute solver (when clear, routes natively through `smh_pose`).
/// - `[out_dispatch + 0xEA] & 0x40`: continue simulation state (when clear, resets hair simulation cleanly).
/// Exact 14-byte RIP-free prologue (`push r15..rbx; sub rsp, 0x60`).
pub const RVA_SMH_BUILD_SIM_DISPATCH: usize = 0x051F_C540;
pub const ENTRY_SMH_BUILD_SIM_DISPATCH: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x60,
];

/// `CAnimDirectorComponentSecMo::SyncNodeFlags(ctx, node)` (`0x142BA5D80`, called every frame via `0x142B9A8F0`).
/// Reads `[comp + 0x184/0x188]` (cloth/secmo LOD), `[comp + 0x18C]` (weight), and `[comp + 0x1F0]` bits `2..6`
/// to synchronize `crmtNodeCloth` / `crmtNodeSecondaryMotion` into simulated vs pure skinned mode.
/// Exact 17-byte RIP-free prologue (`push rsi..rbx; sub rsp, 0x30; mov rdi, rcx; mov rsi, rdx; mov rcx, [rdx+0x40]`).
pub const RVA_SECMO_SYNC_NODE_FLAGS: usize = 0x02BA_5D80;
pub const ENTRY_SECMO_SYNC_NODE_FLAGS: &[u8] = &[
    0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x89, 0xCF, 0x48, 0x89, 0xD6, 0x48, 0x8B, 0x4A,
    0x40,
];

/// `CAnimDirectorComponentSecMo::InitNodeFlags(ctx, node)` (`0x142BA64C0`, called on cloth/outfit rebuild via `0x142B98FD0`).
/// Reads `[comp + 0x1F0]` bits `2..6` to initialize `crmtNodeCloth` / `crmtNodeSecondaryMotion` enable bits.
/// Exact 14-byte RIP-free prologue (`push rsi..rbx; sub rsp, 0x28; mov rbx, [rcx]; mov rsi, rdx`).
pub const RVA_SECMO_INIT_NODE_FLAGS: usize = 0x02BA_64C0;
pub const ENTRY_SECMO_INIT_NODE_FLAGS: &[u8] = &[
    0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x8B, 0x19, 0x48, 0x89, 0xD6,
];

/// `camManager::PropagateFrame(camFrame*)` (`0x140F51CB0`).
/// (`first-person` patches the call site at `0x00C6_CB20`, NOT this function's entry.)
pub const RVA_PROPAGATE_FRAME: usize = 0x00F5_1CB0;
pub const ENTRY_PROPAGATE_FRAME: &[u8] = &[0x56, 0x57, 0x48, 0x81, 0xEC, 0xF8, 0x00, 0x00, 0x00];

/// `TryGetViewModeController() -> ctl` (`0x145073C20`, verified in `first-person/src/lib.rs`).
/// `[ctl + 0x98]` (`u32`) = cam mode (`0` third person, `1` cinematic, `2` native first person);
/// `[ctl + 0xD9]` (`u8`) = `1` when 4th-slot `first-person` mod view is active.
pub const RVA_TRY_GET_VIEW_MODE_CTL: usize = 0x0507_3C20;
pub const ENTRY_TRY_GET_VIEW_MODE_CTL: &[u8] = &[
    0x48, 0x83, 0xEC, 0x28, 0xE8, 0xA7, 0x00, 0x00, 0x00, 0x84, 0xC0,
];

/// Native `camGameplayDirector*` global (`0x1499FECE8`, verified in `first-person/src/lib.rs` & `chainsaw/src/rva.rs`).
pub const RVA_CAM_GAMEPLAY_DIRECTOR: usize = 0x099F_ECE8;
/// Native `camScriptDirector` & `DEFAULT_SCRIPTED_CAMERA` (`0x0192_86A9`) RVAs
/// (verified against 1.0.2.1 `game_scarlett_master.exe` in `vi-body/src/wardrobe_cam.rs`).
pub const RVA_GET_SCRIPT_DIRECTOR: usize = 0x04EE_7630;
pub const RVA_CAM_CREATE: usize = 0x05A7_34C0;
pub const RVA_CAM_DEACTIVATE: usize = 0x05A7_3450;
pub const RVA_DOES_CAM_EXIST: usize = 0x03CE_3B70;
pub const RVA_SET_CAM_COORD: usize = 0x05DA_D4B0;
pub const RVA_SET_CAM_FOV: usize = 0x05DA_D420;
pub const RVA_SET_CAM_NEAR_CLIP: usize = 0x03CD_E840;
pub const RVA_POINT_CAM_AT_COORD: usize = 0x03CE_0260;
pub const RVA_SET_CAM_ACTIVE: usize = 0x03CD_EA40;
pub const RVA_RENDER_SCRIPT_CAMS: usize = 0x05B7_EB50;
pub const CAM_META_DEFAULT_SCRIPTED: u32 = 0x0192_86A9;

/// `aud_speech_line_play_q(line, params) -> u64` (`0x141AA9BB0`).
pub const RVA_AUD_SPEECH_PLAY: usize = 0x01AA_9BB0;
pub const ENTRY_AUD_SPEECH_PLAY: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55];

/// `CConversationDirector::Update(CConversationDirector*)` (`0x140AD6640`, verified against 1.0.2.1).
/// Sole caller `0x140AD64F0..0x140AD6522` acquires/releases its own lock around this call, so returning
/// early while `MISSION_PAUSED` is true is 100% self-contained and freezes scripted speech timelines
/// (`ig7_crash1..4`) cleanly. Exact 8-byte prologue stops before `call 0x140AD6890` (zero RIP-rel).
pub const RVA_CONV_DIR_UPDATE: usize = 0x00AD_6640;
pub const ENTRY_CONV_DIR_UPDATE: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCE];

/// `CAnimSceneManager::Update()` (`0x143155FF0`, verified against 1.0.2.1).
/// Sole caller `0x143155700` (`mode == 8`) already skips `0x143155FF0` when `g_AnimSceneManager == 0`.
/// Skipping `CAnimSceneManager::Update()` (instead of per-scene `CAnimScene::Update` `0x143156430`)
/// avoids `0x143156250` wiping `m_Scenes` count to 0 while paused, keeping Mandy's cigar-box `CAnimScene`
/// and Bert's crash `CAnimScene` 100% intact for a seamless Pipework resume on scene exit.
/// Exact 7-byte prologue stops before `call 0x14161C490` (zero RIP-rel).
pub const RVA_ANIM_SCENE_MGR_UPDATE: usize = 0x0315_5FF0;
pub const ENTRY_ANIM_SCENE_MGR_UPDATE: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30];

/// `CAnimSceneManager::UpdateStage(u32 stage)` (`0x143158910`, verified against 1.0.2.1).
/// Sole caller `0x14220CA64` holds no lock; `0x143158910` acquires/releases its own lock internally
/// and iterates active `CAnimScene`s pushing entity transforms onto `CPed`s and `CObject`s (`0x143149B50`).
/// Skipping while `is_engine_paused()` stops Pipework's `CAnimScene` from pulling Mandy away from the anchor.
/// Exact 11-byte prologue stops before `lea rcx, [rip + 0x4EAA6F6]` (zero RIP-rel).
pub const RVA_ANIM_SCENE_UPDATE_STAGE: usize = 0x0315_8910;
pub const ENTRY_ANIM_SCENE_UPDATE_STAGE: &[u8] = &[
    0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x89, 0xCB,
];

/// `CAnimSceneManager::UpdateEventsStage(u32 stage)` (`0x140BB47E0`, verified against 1.0.2.1).
/// Called 17 times per frame across phases 0..8 (`0x140BB47C0`, `0x14209FDB0`, `0x143F6AED0`,
/// `0x143FB50D0`, `0x1431586F0`, `0x143158700`, `0x143156280`) OUTSIDE `CAnimSceneManager::Update`.
/// First drains the global main-thread deferred callback queue (`[0x14A9ECAC8 + 0x1D8]`, inlined
/// copy of `0x140C387B0`), then executes `CAnimScenePlayAnimEvent::OnUpdate` (`0x140661330`) &
/// `CAnimScenePlayObjectAnimEvent::OnUpdate` (`0x140661620`) on `g_AnimSceneManager` (`0x148003108`),
/// and tail-calls `0x143156970(stage)`. While paused, our hook still calls `0x140C387B0()` so the
/// global deferred callback queue drains cleanly every frame, then returns early before `0x143156930`.
/// Exact 10-byte prologue stops before `mov rdi, [rip + 0x9E382D7]` (zero RIP-rel).
pub const RVA_ANIM_SCENE_EVENTS_STAGE: usize = 0x00BB_47E0;
pub const ENTRY_ANIM_SCENE_EVENTS_STAGE: &[u8] =
    &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x20];

/// `CAnimSceneEntity::UpdateAllStages(u32 stage)` (`0x14552D250`, verified against 1.0.2.1).
/// Sole caller `0x143156970(stage)` (reached directly for stages 0, 1, 8 from `0x1406D8CCA`,
/// `0x143158461`, `0x143158525`, `0x143158698`). Iterates the active `CAnimSceneEntity` linked
/// list (`0x148002EF8`) calling `entity->UpdateStage(stage)` (`vtable + 0x50`). Its own first check
/// (`cmp byte ptr [0x14AB5CDB0], 0; jne ret`) returns early when paused, so returning early here is
/// 100% lock-free and preserves `0x143156970`'s internal flag bookkeeping.
/// Exact 7-byte prologue stops before `cmp byte ptr [rip + 0x562FB53], 0` (zero RIP-rel).
pub const RVA_ANIM_SCENE_ENTITY_STAGE: usize = 0x0552_D250;
pub const ENTRY_ANIM_SCENE_ENTITY_STAGE: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20];

/// Global main-thread deferred callback queue drain (`0x140C387B0`, verified against 1.0.2.1).
/// Drains `[0x14A9ECAC8 + 0x1D8]` (enqueued by 137 engine callers via `0x140242550`, including
/// short-lived worker-thread cleanup callbacks). MUST NEVER be detoured/blocked — holding raw
/// pointers in this ring buffer across a pause causes UAF crashes (`+0x5229417`) upon resume.
/// Verified here so `hook_anim_scene_events_stage` can call it directly while paused.
pub const RVA_ANIM_SCENE_DRAIN_CMDS: usize = 0x00C3_87B0;
pub const ENTRY_ANIM_SCENE_DRAIN_CMDS: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20];

/// `aiTaskTree::UpdateTask(aiTaskTree* tree, aiTask* task, f32 dt) -> i32` (`0x14044BE70`,
/// verified against 1.0.2.1). Called for every primary, secondary, and motion `CTask` on both
/// `aiTaskTree` (`0x1452820A0`) and `CTaskTreePed` (`0x14528229C`). `[task + 0x10]` is `CEntity*`
/// (`CPed*`, verified at `0x1450B2022` & `0x140DF251B`). Returning `0` (`FSM_Continue`) ONLY for
/// our 2 locked scene/modal actors freezes Mandy's Pipework `CTask` (`CTaskAnimScene`, locomotion,
/// navmesh, scenario, ambient idle) in place without deleting or aborting any task and without
/// racing parallel worker threads.
/// Exact 12-byte prologue (8 register pushes, zero RIP-rel).
pub const RVA_AI_TASK_UPDATE: usize = 0x0044_BE70;
pub const ENTRY_AI_TASK_UPDATE: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53,
];

/// `crClipDict::FindClip(u32 dictHash, u32 clipHash, u8 loadIfMissing) -> crClip*`
/// (`0x141396220`, verified against 1.0.2.1: `ecx=dictHash`, `edx=clipHash`, `r8b=bool`).
/// This is the engine's single unified `(dictHash, clipHash) -> crClip*` lookup used by
/// `fwAnimDirector` (`0x1404AFAFF`) and `IS_ENTITY_PLAYING_ANIM` (`0x1404A50406`); observing
/// `(ecx, edx)` exposes clip hashes regardless of which task type drives the animation
/// (`CTaskScriptedAnimation 0x97`, `CTaskEnterAnimScene 0x2e`, scenario tasks, etc.).
/// Exact 16-byte RIP-free prologue.
pub const RVA_CLIP_LOOKUP: usize = 0x0139_6220;
pub const ENTRY_CLIP_LOOKUP: &[u8] = &[
    0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x40, 0x89, 0xCE, 0x89, 0x54, 0x24, 0x34,
];

/// `0x1404A4FAB0` is the engine's clip playback entry: called by `fwAnimDirector::Update`
/// (`0x140385BAB`) and `CAnimSceneManager` (`0x14139886E`) with
/// `(rcx = fwAnimDirector*, rdx = clipRequest*, r8d = dictHash, r9d = clipHash, ...)`.
/// Unlike `crClipDict::FindClip`, it is invoked when a clip is *played*, so observing its
/// `(r8d, r9d)` along with `rcx` lets us attribute hashes to the exact capture target.
/// Exact 14-byte RIP-free prologue.
pub const RVA_ANIM_PLAY_CLIP: usize = 0x04A4_FAB0;
pub const ENTRY_ANIM_PLAY_CLIP: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x70,
];

/// `0x1404A503F0` is the engine's actual `IS_ENTITY_PLAYING_ANIM` predicate:
/// `(rcx = fwAnimDirector*, edx = dictHash, r8d = clipHash) -> bool (al)`.
/// It reads `[rcx + 0x118]` as the `loadIfMissing` flag, calls `crClipDict::FindClip`
/// (`0x1396220`), and compares the returned `crClip*` against `[rcx + 0x4C0]` (the director's
/// currently active clip). Crucially `[fwAnimDirector + 0x00]` is the owning `CEntity*`/`CPed*`,
/// so observing `rcx` here gives us the exact `fwAnimDirector*` for a target ped without relying
/// on the `EntityRef16` -> `0x5C30A10` lookup path.
/// Exact 16-byte RIP-free prologue.
pub const RVA_IS_PLAYING_ANIM_CORE: usize = 0x04A5_03F0;
pub const ENTRY_IS_PLAYING_ANIM_CORE: &[u8] = &[
    0x56, 0x48, 0x83, 0xEC, 0x20, 0x44, 0x89, 0xC0, 0x44, 0x8A, 0x81, 0x18, 0x01, 0x00, 0x00, 0x48,
];

/// `fwAnimDirector::UpdateSecondaryMotion(fwAnimDirector*, f32 dt, void*)` (`0x144EECDC0`, verified
/// against 1.0.2.1). Only 2 callers (`0x142BA92C2` and `0x142BB457B` right AFTER
/// `crSkeleton::PoseAndUpdateFused` at `0x142BB4564`). `[anim_dir + 0x00]` is `CEntity*` (`CPed*`,
/// verified at `0x144FB239B`). When SecMo is active it runs Stage 4 (updating `CAnimDirectorComponentSecMo`
/// cloth/secmo & `[secmo + 0xC8]` body colliders); when SecMo is inactive it jumps to `0x14007A7D0`
/// which zeroes `[secmo + 0xC4] = 0` so stale colliders are never uploaded to `smh_pose`/`smh_sim`.
/// Exact 9-byte RIP-free prologue.
pub const RVA_ANIM_DIR_UPDATE_MOTION: usize = 0x04EE_CDC0;
pub const ENTRY_ANIM_DIR_UPDATE_MOTION: &[u8] =
    &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x78];

/// Global `u8` component-type index for `CAnimDirectorComponentSecMo` (`0x14AB83D80`, verified at
/// `0x1403B0D13`, `0x144EECDEC`, and `0x144EECFA4`). Used with `fwAnimDirector`'s 6-slot type table
/// at `[anim_dir + 0x18 + type*6]` (`0x1E` = empty) -> `[anim_dir + 0xA0 + slot*8]` (`secmo_comp`),
/// where `[secmo_comp + 0xC4]` is `u32 m_ColliderCount` zeroed by `0x14007A7D0` when SecMo is off.
pub const RVA_SECMO_COMP_TYPE: usize = 0x0AB8_3D80;

/// `CPed::SetMatrix(CPed*, const Mat34V*, u8 updPhys, u8 updBounds, u8 warp)` (`0x14506E300`,
/// `CPed` vtable `+0x170`, verified against 1.0.2.1). Exact 10-byte RIP-free prologue.
pub const RVA_PED_SET_MATRIX: usize = 0x0506_E300;
pub const ENTRY_PED_SET_MATRIX: &[u8] =
    &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x30];

/// `CEntity::SetPosition(CEntity*, const Vec3V*, u8 updPhys, u8 updBounds, u8 warp)` (`0x1452AE150`,
/// `CPed` vtable `+0x178`, verified against 1.0.2.1). Exact 16-byte RIP-free prologue.
pub const RVA_ENTITY_SET_POSITION: usize = 0x052A_E150;
pub const ENTRY_ENTITY_SET_POSITION: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x58,
];

/// Every-frame title callback (`0x140C4CE10`, verified against 1.0.2.1 &
/// `swap/wears.rs` `EVERY_FRAME_TARGET`). Called every single frame from `0x1421F1FE4` (where
/// `swap/wears.rs` redirects the call site and calls `0x140C4CE10` directly — zero conflict!).
/// Live watchdog stacks proved `RVA_LOAD_LOOK` must wait until the original callback completes;
/// `undress::hook_every_frame_stream` only submits audited pack requests after that point.
/// 11-byte entry (`sub rsp, 0x28; mov rax, [rip + 0x08D5DF15]`), RIP-relative disp32 at offset 7.
pub const RVA_EVERY_FRAME_STREAM: usize = 0x00C4_CE10;
pub const ENTRY_EVERY_FRAME_STREAM: &[u8] = &[
    0x48, 0x83, 0xEC, 0x28, 0x48, 0x8B, 0x05, 0x15, 0xDF, 0xD5, 0x08,
];
pub const RIP_REL_EVERY_FRAME_STREAM: &[usize] = &[7];

/// Pure RAGE script timer native wrappers (verified against 1.0.2.1):
/// - `GET_GAME_TIMER` (`0x143E85810`, hash `0x582C0998B0981713`) -> reads `sm_GameClock.timeMs` (`0x14ABBEF40`)
/// - `GET_UNSCALED_GAME_TIMER` (`0x143E857D0`, hash `0xDEFC528DB7C473AB`) -> reads `sm_UnscaledClock.timeMs` (`0x14A943768`)
/// - `GET_FRAME_COUNT` (`0x143E85700`, hash `0x030EFF3E882056A7`) -> reads `sm_GameClock.frameCount` (`0x14ABBEF44`)
/// - `GET_GAME_TIMER_IN_SECONDS` (`0x143E87170`, hash `0x7F4740FDD1FC90FB`) -> reads `sm_GameClock.timeMs / 1000`
/// Detouring ONLY these script native wrappers (NEVER `fwTimer::Update`!) lets us subtract the
/// cumulative intimacy pause duration strictly from RAGE script timers (`COM_KBOS_NEIGHB`) while
/// leaving all engine clocks, `scrThread::UpdateAll` scheduling, `UIEventBus`, streaming, hair,
/// and DLSS running 100% untouched.
pub const RVA_NATIVE_GET_GAME_TIMER: usize = 0x03E8_5810;
pub const RVA_NATIVE_GET_UNSCALED_TIMER: usize = 0x03E8_57D0;
pub const RVA_NATIVE_GET_FRAME_COUNT: usize = 0x03E8_5700;
pub const ENTRY_NATIVE_SIMPLE_TIMER: &[u8] = &[
    0x56, 0x48, 0x83, 0xEC, 0x20, 0x83, 0x79, 0x10, 0x00, 0x48, 0x89, 0xCE,
];
pub const RVA_NATIVE_GET_GAME_TIMER_SECS: usize = 0x03E8_7170;
pub const ENTRY_NATIVE_GET_GAME_TIMER_SECS: &[u8] = &[
    0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x83, 0x79, 0x10, 0x00, 0x48, 0x89, 0xCE,
];

/// `audNorthAudioEngine::UnPause()` (`0x140A78620`, verified against 1.0.2.1).
/// Sole caller `0x140A7830D` runs every frame whenever `fwTimer` is unpaused, clearing all gameplay
/// audio timer pause flags (`0x14AA31A80`, `0x14AA31B40`, `0x14AA31B80`, `0x149E585C8`). Detouring
/// this function lets Phase B (animated intimacy scene) keep speech/world audio cleanly paused using
/// Rockstar's exact pause flags + `AudioPauseStreams` (`0x140A78CC0`) without fighting `0x140A7830D`,
/// and automatically resumes all audio on the very first frame after `is_engine_paused()` clears!
/// Exact 16-byte RIP-free prologue (`sub rsp, 0x78; vmovdqa [rsp+0x60], xmm10; vmovdqa [rsp+0x50], xmm9`).
pub const RVA_AUDIO_UNPAUSE: usize = 0x00A7_8620;
pub const ENTRY_AUDIO_UNPAUSE: &[u8] = &[
    0x48, 0x83, 0xEC, 0x78, 0xC5, 0x79, 0x7F, 0x54, 0x24, 0x60, 0xC5, 0x79, 0x7F, 0x4C, 0x24, 0x50,
];
/// `audNorthAudioEngine::PauseStreams(g_AudioEngine)` (`0x140A78CC0`),
/// `audNorthAudioEngine::UnPauseStreams(g_AudioEngine)` (`0x140A788D0`), and `GetAudioEngine()`
/// (`0x144DA4590`), exact helpers called by `audNorthAudioEngine::Pause/UnPause`.
pub const RVA_AUDIO_PAUSE_STREAMS: usize = 0x00A7_8CC0;
pub const RVA_AUDIO_UNPAUSE_STREAMS: usize = 0x00A7_88D0;
pub const ENTRY_AUDIO_PAUSE_STREAMS: &[u8] = &[
    0x56, 0x48, 0x81, 0xEC, 0x50, 0x04, 0x00, 0x00, 0x48, 0x89, 0xCE, 0x48, 0x8D, 0x4C, 0x24, 0x20,
];
pub const RVA_GET_AUDIO_ENGINE: usize = 0x04DA_4590;
pub const ENTRY_GET_AUDIO_ENGINE: &[u8] = &[0xB8, 0x60, 0x16, 0x00, 0x00, 0x48, 0x03, 0x05];

/// `ComputeSpeechTimerId(audSpeechInitParams*) -> u32` (`0x142A9B750`, verified against 1.0.2.1).
/// Sole caller in the entire binary is `inner_sound::BaseInit` (`0x140C25811`), which writes the
/// returned timer ID into `[inner_sound + 0xA84]` -> `audSoundInitParams.TimerId` (`0x142A9BC14`,
/// `0x140F2830C`) -> DSP voice `[voice + 0x44C]`, plus all speech playback clocks/timeouts.
/// Normally returns `0` (shared with ambient world audio). Redirecting `0 -> 6` (`Timer[6]`,
/// already in Rockstar's `g_AudioPauseGroups = [0, 6]`) isolates gameplay speech from ambient
/// sounds so Phase B can pause ONLY `Timer[6]` while ambient world/house audio runs on `Timer[0]`.
/// Exact 12-byte RIP-free prologue (`push rsi; push rdi; sub rsp, 0x28; mov rsi, rcx; mov ecx, [rcx+0x60]`).
pub const RVA_COMPUTE_SPEECH_TIMER_ID: usize = 0x02A9_B750;
pub const ENTRY_COMPUTE_SPEECH_TIMER_ID: &[u8] = &[
    0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89, 0xCE, 0x8B, 0x49, 0x60,
];

/// `audNorthAudioEngine` timer group flags & clocks (`0x14AA31A68 + g*0x20`, verified in
/// `audSoundManager::UpdateTimers` `0x14043CD60` & `audNorthAudioEngine::UnPause` `0x140A78620`).
pub const RVA_AUDIO_TIMER_GRP0_SCALE: usize = 0x0AA3_1A78;
pub const RVA_AUDIO_TIMER_GRP0_MS: usize = 0x0AA3_1A7C;
pub const RVA_AUDIO_TIMER_GRP0_PAUSED: usize = 0x0AA3_1A80;
pub const RVA_AUDIO_TIMER_GRP6_SCALE: usize = 0x0AA3_1B38;
pub const RVA_AUDIO_TIMER_GRP6_MS: usize = 0x0AA3_1B3C;
pub const RVA_AUDIO_TIMER_GRP6_PAUSED: usize = 0x0AA3_1B40;
pub const RVA_AUDIO_TIMER_GRP8_PAUSED: usize = 0x0AA3_1B80;
pub const RVA_AUDIO_PAUSED_FLAG: usize = 0x09E5_85C8;

// Native 3D ped speech/VOFX playback & stop pipeline (verified offline against 1.0.2.1):
/// `audSpeechInitParams::ctor(params: *mut u8) -> *mut u8` (`0x1407D1E30`, max touched `+0x1CC`).
pub const RVA_SPEECH_INIT_PARAMS_CTOR: usize = 0x007D_1E30;
pub const ENTRY_SPEECH_INIT_PARAMS_CTOR: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x38, 0xC5, 0xF8];
/// `audSpeechInitParams::SetSpeechParams(params: *mut u8, preset_hash: u32)` (`0x142A9E610`).
pub const RVA_SPEECH_SET_PARAMS: usize = 0x02A9_E610;
pub const ENTRY_SPEECH_SET_PARAMS: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x85, 0xD2];
/// `audSpeechInitParams` sub-object dtor at `params + 0x120` (`0x1403C9020`).
pub const RVA_SPEECH_INIT_PARAMS_DTOR: usize = 0x003C_9020;
pub const ENTRY_SPEECH_INIT_PARAMS_DTOR: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x80, 0x79, 0x0F];
/// `rage::sysMemAllocator::Free(ptr: usize)` (`0x144D9C130`, frees `params + 0xD8` when `word[+0xE2] != 0`).
pub const RVA_SYS_MEM_FREE: usize = 0x04D9_C130;
pub const ENTRY_SYS_MEM_FREE: &[u8] = &[0xE9, 0x1B, 0x00, 0x00, 0x00];
/// `PlayPedSpeech(ped: usize, params: *mut u8, out_handle: *mut [u64; 2]) -> i32` (`0x141799F00`).
pub const RVA_PLAY_PED_SPEECH: usize = 0x0179_9F00;
pub const ENTRY_PLAY_PED_SPEECH: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48];
/// `SpeechHandle::ctor(handle: *mut [u64; 2])` (`0x140438820`, zeroes 16 bytes).
pub const RVA_SPEECH_HANDLE_CTOR: usize = 0x0043_8820;
pub const ENTRY_SPEECH_HANDLE_CTOR: &[u8] = &[0x48, 0x89, 0xC8, 0xC5, 0xF8, 0x57, 0xC0, 0xC5];
/// `SpeechHandle::Resolve(handle_lo: u64) -> usize` (`0x1451DC190`, returns live speech ptr or 0).
pub const RVA_SPEECH_HANDLE_RESOLVE: usize = 0x051D_C190;
pub const ENTRY_SPEECH_HANDLE_RESOLVE: &[u8] = &[0x31, 0xC0, 0x48, 0x85, 0xC9, 0x75, 0x01, 0xC3];
/// `StopSpeechHandle(live_speech: usize, delay_ms: u32)` (`0x140D87A10`).
pub const RVA_STOP_SPEECH_HANDLE: usize = 0x00D8_7A10;
pub const ENTRY_STOP_SPEECH_HANDLE: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x85, 0xD2, 0x74];
/// `StopLiveSpeech(live_speech: usize, reason: u32)` (`0x1409A11B0`, verified against 1.0.2.1).
/// Central transition to `state = 6` (`Stopped`) with `[live + 0x218] = reason`.
/// Exact 12-byte RIP-free prologue (`push r14; push rsi; push rdi; push rbx; sub rsp, 0x28; mov rsi, rcx`).
pub const RVA_STOP_LIVE_SPEECH: usize = 0x009A_11B0;
pub const ENTRY_STOP_LIVE_SPEECH: &[u8] = &[
    0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89, 0xCE,
];
/// `SpeechHandle::dtor(handle: *mut [u64; 2])` (`0x14068ADE0`).
pub const RVA_SPEECH_HANDLE_DTOR: usize = 0x0068_ADE0;
pub const ENTRY_SPEECH_HANDLE_DTOR: &[u8] = &[0xE9, 0x0B, 0x00, 0x00, 0x00];
/// `GetSpeechBankId(out_bank_id: *mut u32, voice_hash: *const u32, partial_ctx_hash: *const u32)` (`0x1425ACE60`).
pub const RVA_SPEECH_GET_BANK_ID: usize = 0x025A_CE60;
pub const ENTRY_SPEECH_GET_BANK_ID: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40, 0x48];
/// `RequestVocalizationBank(slot_ref: *mut BankSlotRef, bank_id: u32, flags_arr: *const BankFlagsArray) -> u32` (`0x14582DFC0`).
/// Reserves/allocates a wave slot handle in `SPEECH_VOCALIZATIONS_BANK_SPECIFIC` / `GENERIC` (`[slot_ref + 0x08]`).
/// MUST be followed by `RVA_SPEECH_LOAD_BANK` (`0x14585F530`) to actually stream the `.awc` bank into RAM!
pub const RVA_SPEECH_REQUEST_BANK: usize = 0x0582_DFC0;
pub const ENTRY_SPEECH_REQUEST_BANK: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54];
/// `LoadVocalizationBank(slot_ref: *mut BankSlotRef)` (`0x14585F530`).
/// Resolves `[slot_ref + 0x08]` via `0x14182A1D0`, checks `slot->GetLoadStatus()` (`vtable + 0x30`:
/// `2 = Loading`, `3 = Loaded`), and calls `slot->LoadBank([slot_ref + 0x10])` (`vtable + 0x28`).
pub const RVA_SPEECH_LOAD_BANK: usize = 0x0585_F530;
pub const ENTRY_SPEECH_LOAD_BANK: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89];
/// `GetWaveSlotByHandle(slot_handle: u32) -> usize` (`0x14182A1D0`, returns `audWaveSlot*` or 0).
pub const RVA_SPEECH_GET_WAVE_SLOT: usize = 0x0182_A1D0;
pub const ENTRY_SPEECH_GET_WAVE_SLOT: &[u8] = &[0x81, 0xF9, 0xFF, 0xFF, 0x01, 0x00, 0x74, 0x43];
/// `ReleaseVocalizationBank(slot_ref: *mut BankSlotRef)` (`0x14068AE90`).
pub const RVA_SPEECH_RELEASE_BANK: usize = 0x0068_AE90;
pub const ENTRY_SPEECH_RELEASE_BANK: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x8B, 0x41, 0x08];
/// Verified `audWaveSpeechSound` (`SoundType2`, real wave player) & `audDummySpeechSound` (`SoundType3`,
/// silent 3s placeholder) vtable RVAs (`0x140D363FD` & `0x140D3682D`) for live telemetry verification.
pub const RVA_SPEECH_SOUND_VTABLE_WAVE: usize = 0x0631_EFB0;
pub const RVA_SPEECH_SOUND_VTABLE_DUMMY: usize = 0x0631_EE50;

// --- Native Smartphone (`app_contacts` / `app_text_messenger`), UIDataModel & Mission Progression RVAs ---
// Every RVA & prologue byte below is verified directly offline against `game_scarlett_master.exe` (1.0.2.1).
/// `rage::fwuiUIItemCreatorConversion::OnFullRefresh(creator, source_node, target_ui_obj) -> u32` (`0x14100C570`).
/// Exact 15-byte RIP-free prologue (`push r14; push rsi; push rdi; push rbp; push rbx; sub rsp, 0x30; lea r14, [rsp+0x28]`).
pub const RVA_UI_ITEM_CREATOR_FULL_REFRESH: usize = 0x0100_C570;
pub const ENTRY_UI_ITEM_CREATOR_FULL_REFRESH: &[u8] = &[
    0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x4C, 0x8D, 0x74, 0x24, 0x28,
];
/// `rage::fwuiUIItemCreatorConversion::OnCollectionChanged(creator, source_node, target_ui_obj, ev) -> u32` (`0x141B0F490`).
/// Exact 14-byte RIP-free prologue (`push r15; push r14; push r12; push rsi; push rdi; push rbp; push rbx; sub rsp, 0x40`).
pub const RVA_UI_ITEM_CREATOR_COLL_CHANGED: usize = 0x01B0_F490;
pub const ENTRY_UI_ITEM_CREATOR_COLL_CHANGED: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x40,
];
/// `rage::fwuiObjectDataTemplateConversion::OnFullRefresh(conv, source_node, target_ui_obj) -> u32` (`0x14100CF90`).
/// Exact 19-byte RIP-free prologue (`push r15..rbx; sub rsp, 0x288`).
pub const RVA_UI_OBJ_TEMPLATE_FULL_REFRESH: usize = 0x0100_CF90;
pub const ENTRY_UI_OBJ_TEMPLATE_FULL_REFRESH: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x88,
    0x02, 0x00, 0x00,
];
/// `UIDataModelPath::Canonicalize(path_buf: *mut UiDataModelPathBuf)` (`0x141911CB0`).
/// Called by `fwuiDataBinding::Activate` (`0x14059B7C0`) & `fwuiPathDataContext` (`0x14530EE30`) right before
/// `BuildPropertyPathKey` (`0x1403877D0`) and `LinkProperties` (`0x1414E7580`), so rewriting `UiTextMessengerApp.<prop>`
/// to `[IntimacyMandyRoot, _chat, <prop>]` while Mandy's chatroom is open keeps link AND unlink pairs 100% symmetric.
/// Exact 13-byte RIP-free prologue (`push r14; push rsi; push rdi; push rbp; push rbx; sub rsp, 0x100`).
pub const RVA_UI_DATAMODEL_PATH_CANONICALIZE: usize = 0x0191_1CB0;
pub const ENTRY_UI_DATAMODEL_PATH_CANONICALIZE: &[u8] = &[
    0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x00, 0x01, 0x00, 0x00,
];
/// `CreateAndInsertUIItem(creator, target_container, item_desc, insert_idx)` (`0x141998390`).
pub const RVA_UI_ITEM_CREATOR_CREATE_ITEM: usize = 0x0199_8390;
pub const ENTRY_UI_ITEM_CREATOR_CREATE_ITEM: &[u8] = &[
    0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x41, 0x8A, 0x58, 0x28,
];
/// `ClearUIItems(creator, target_container)` (`0x14100C610`).
pub const RVA_UI_ITEM_CREATOR_CLEAR_ITEMS: usize = 0x0100_C610;
pub const ENTRY_UI_ITEM_CREATOR_CLEAR_ITEMS: &[u8] =
    &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x50, 0x48];
/// `GetUIContainerInterfaceId(out_hash: *mut u32)` (`0x14066A3D0`).
pub const RVA_UI_GET_CONTAINER_IFACE_ID: usize = 0x0066_A3D0;
pub const ENTRY_UI_GET_CONTAINER_IFACE_ID: &[u8] =
    &[0x8B, 0x05, 0x12, 0xA7, 0x30, 0x06, 0x89, 0x01, 0xC3];
/// `fwuiPathDataContext` vtable (`0x146318D70`, verified in `0x14100CD02` & `0x14105BC35`).
pub const RVA_UI_PATH_DATA_CONTEXT_VTABLE: usize = 0x0631_8D70;
/// `UIScriptEventMgr::PushEvent(mgr, channel_hash, event_ptr) -> u32` (`0x141B96760`).
/// Exact 19-byte RIP-free prologue.
pub const RVA_UI_SCRIPT_EVENT_PUSH: usize = 0x01B9_6760;
pub const ENTRY_UI_SCRIPT_EVENT_PUSH: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x78,
    0x01, 0x00, 0x00,
];
/// `parStructure::RegisterStatic(static_data, 0) -> parStructure*` (`0x140C884B0`).
pub const RVA_PAR_REGISTER_STATIC: usize = 0x00C8_84B0;
pub const ENTRY_PAR_REGISTER_STATIC: &[u8] =
    &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCB];
/// `CreateParDataModelNode(out_sp16, root_hash_ptr)` (`0x1414E7310`).
pub const RVA_CREATE_PAR_DATAMODEL_NODE: usize = 0x014E_7310;
pub const ENTRY_CREATE_PAR_DATAMODEL_NODE: &[u8] =
    &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28];
/// `CParDataModelNode::Bind(node_base, cpp_struct, par_struct, 0)` (`0x141B18240`).
pub const RVA_PAR_DATAMODEL_BIND: usize = 0x01B1_8240;
pub const ENTRY_PAR_DATAMODEL_BIND: &[u8] = &[
    0x48, 0x89, 0x91, 0xB8, 0x04, 0x00, 0x00, 0x4C, 0x89, 0x81, 0xC0, 0x04, 0x00, 0x00,
];
/// `UIDataModelMgr::RegisterRoot(ui_mgr, sp16_iface_ptr)` (`0x141B18260`).
pub const RVA_UI_DATAMODEL_REGISTER_ROOT: usize = 0x01B1_8260;
pub const ENTRY_UI_DATAMODEL_REGISTER_ROOT: &[u8] = &[
    0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x50, 0x48, 0x83, 0x3A, 0x00,
];
/// `UIDataModel::BuildPropertyPathKey(out_pair, path_ptr, path_len)` (`0x1403877D0`).
pub const RVA_UI_DATAMODEL_BUILD_PATH: usize = 0x0038_77D0;
pub const ENTRY_UI_DATAMODEL_BUILD_PATH: &[u8] = &[
    0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89, 0xD7, 0x48, 0x89, 0xCE,
];
/// `UIDataModelMgr::NotifyPropertyChanged(ui_mgr, pair_ptr)` (`0x140787A70`).
pub const RVA_UI_DATAMODEL_NOTIFY_PROP: usize = 0x0078_7A70;
pub const ENTRY_UI_DATAMODEL_NOTIFY_PROP: &[u8] = &[
    0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x38, 0x80, 0xB9, 0x10, 0x2B, 0x08, 0x00, 0x01,
];
/// `atHashStringNamespace::Hash(ns, cstr) -> u32` (`0x144FC2180`).
pub const RVA_HASH32_NS: usize = 0x04FC_2180;
pub const ENTRY_HASH32_NS: &[u8] = &[0x89, 0xC8, 0x48, 0x8B, 0x0D, 0x8F, 0xCB, 0xA3, 0x04];
/// `atHashString64Namespace::Hash(ns, cstr) -> u64` (`0x144F66800`).
pub const RVA_HASH64_NS: usize = 0x04F6_6800;
pub const ENTRY_HASH64_NS: &[u8] = &[0x89, 0xC8, 0x48, 0x8B, 0x0D, 0x27, 0x85, 0xA9, 0x04];
/// `UIAPPS::REQUEST_UIAPP_TRANSITION_BY_HASH(app_hash, trans_hash) -> u8` (`0x1444D0A50`).
pub const RVA_REQUEST_UIAPP_TRANSITION: usize = 0x044D_0A50;
pub const ENTRY_REQUEST_UIAPP_TRANSITION: &[u8] = &[
    0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40, 0x89, 0xD6, 0x89, 0xCF,
];
/// `PlaySoundFrontend(sound_hash32, soundset_cstr, arg2=0)` (`0x1443DD870`).
pub const RVA_PLAY_SOUND_FRONTEND: usize = 0x043D_D870;
pub const ENTRY_PLAY_SOUND_FRONTEND: &[u8] =
    &[0x56, 0x53, 0x48, 0x83, 0xEC, 0x38, 0x89, 0xCE, 0x31, 0xC9];
/// `uiUnlockEvaluatorMission::Evaluate(0, mission_hash) -> u8` (`0x14238E4C0`, vtable `0x1461CC040`,
/// `parStructure` static data `0x146874388`, `CS_JOAAT("uiUnlockEvaluatorMission") = 0xE32D_E0EB`).
/// Ignores `rcx`; builds stat key `{0x88B7A27F, 0, mission_hash}` via `0x1401807D0` and queries
/// `CProgressionMgr` completion bool via `0x14332FAD0`.
pub const RVA_MISSION_UNLOCK_EVAL: usize = 0x0238_E4C0;
pub const ENTRY_MISSION_UNLOCK_EVAL: &[u8] = &[
    0x56, 0x48, 0x83, 0xEC, 0x30, 0x85, 0xD2, 0x74, 0x27, 0x48, 0x8D, 0x74,
];
/// `GetMissionProgressionMgr() -> CProgressionMgr*` (`0x140203E00`).
pub const RVA_GET_PROGRESSION_MGR: usize = 0x0020_3E00;
pub const ENTRY_GET_PROGRESSION_MGR: &[u8] = &[
    0x48, 0x83, 0xEC, 0x28, 0x48, 0x8B, 0x0D, 0x8D, 0xF1, 0x71, 0x0A,
];
pub const RVA_PROGRESSION_ROOT_PTR: usize = 0x0A92_2F98;
pub const RVA_UI_DATAMODEL_MGR_PTR: usize = 0x09E2_4DA8;
pub const RVA_PAR_MANAGER_PTR: usize = 0x0ABC_D240;
pub const RVA_PAR_ATTR_BINDING_RW: usize = 0x0686_4BD0;
pub const RVA_PAR_ATTR_BINDING_RW_VTABLE: usize = 0x061B_5A60;
pub const RVA_UIAPP_MGR_PTR: usize = 0x0999_ABD8;
/// Native `rage::fwuiDynamicList` ABI verified in `game_scarlett_master.exe` (1.0.2.1) & `sixm-client/src/phone_ui.rs`.
pub const RVA_DYNAMIC_LIST_GET_PAR_STRUCT: usize = 0x058B_30C0;
pub const ENTRY_DYNAMIC_LIST_GET_PAR_STRUCT: &[u8] =
    &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x8B, 0x05];
pub const RVA_DYNAMIC_LIST_CTOR: usize = 0x05BD_CD10;
pub const ENTRY_DYNAMIC_LIST_CTOR: &[u8] = &[0x48, 0x89, 0xC8, 0x4C, 0x8D, 0x05, 0xF6, 0x8A];
pub const RVA_DYNAMIC_LIST_VTABLE: usize = 0x0662_5810;
pub const RVA_PURECALL_STUB: usize = 0x05F4_0510;
pub const RVA_DYNAMIC_LIST_RESIZE: usize = 0x05BA_9AB0;
pub const ENTRY_DYNAMIC_LIST_RESIZE: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54];
pub const RVA_DYNAMIC_LIST_SET_ELEMENT: usize = 0x0230_E370;
pub const ENTRY_DYNAMIC_LIST_SET_ELEMENT: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54];
pub const RVA_DYNAMIC_LIST_GET_SLOT: usize = 0x0230_3950;
pub const ENTRY_DYNAMIC_LIST_GET_SLOT: &[u8] = &[0x44, 0x8B, 0x89, 0x28, 0x01, 0x00, 0x00, 0x44];
/// `joaat("com_kbos_neighb")` — Pipework mission hash verified directly in `data.rpf` (`bb07e51b07f62c2d.zmt`).
pub const MISSION_HASH_PIPEWORK: u32 = 0xC851_3199;
pub const CELLPHONE_APP_HASH: u32 = 0xC44A_10D7;

/// Read-only clock globals (`fwTimer::Clock`, verified in `fwTimer::Update` `0x1422264D0`),
/// `CAnimScene` frame mirrors (`0x148002EF4` & `0x1492D7D78`, verified in `0x1416F8140` & `0x145228E90`),
/// `g_AnimScenePool` (`0x14A9ECAC8`, verified in `CAnimSceneManager::Update` `0x14315607D`), and
/// `audSoundManager` pauseable timer groups (`0x14AA31A80` stride `0x20`, group list `0x14764E778`/`0x14764E780`,
/// verified in `audSoundManager::UpdateTimers` `0x14043CD60` & `audNorthAudioEngine::Pause` `0x140A789B0`).
pub const RVA_GAME_CLOCK_MAIN: usize = 0x0ABB_EF40;
pub const RVA_GAME_CLOCK_UNSCALED: usize = 0x0A94_3768;
pub const RVA_SYS_CLOCK_MAIN: usize = 0x0AB5_D010;
pub const RVA_ANIM_SCENE_GAME_FRAME: usize = 0x0800_2EF4;
pub const RVA_ANIM_SCENE_SYS_FRAME: usize = 0x092D_7D78;
pub const RVA_ANIM_SCENE_POOL_PTR: usize = 0x0A9E_CAC8;
/// `PedCompIsReqMode(ped_comp: usize) -> u8` (`0x140ABF950`, verified inside `RVA_PUT_PIECE` at
/// `0x143850C70`). Returns `1` for player peds (async `req_alloc -> req_submit`) and `0` for
/// NPCs like Mandy (`cs_mandy`, direct NPC path `0x1419E50C0` remove / `0x142797AE0` add).
pub const RVA_PED_COMP_IS_REQ_MODE: usize = 0x00AB_F950;
pub const ENTRY_PED_COMP_IS_REQ_MODE: &[u8] =
    &[0x48, 0x83, 0xEC, 0x28, 0xE8, 0x47, 0x80, 0xB0, 0xFF];

/// `rage::scrFiberScheduler::DrainPending() -> u8` (`0x141D608B0`, verified against 1.0.2.1).
/// Has 8 callers across pre-/post-physics and worker frame pumps (`0x142BC132C`, `0x143D960FE`,
/// `0x143D96141`, `0x143D9671A`, `0x143DEC125`, `0x145B31B3E`, etc.) that run OUTSIDE
/// `scrThread::UpdateAll`. Skipping and returning `0` (empty queue) while `is_engine_paused()`
/// prevents Pipework's async mission fibers from advancing and teleporting Mandy mid-scene.
/// Exact 12-byte prologue (8 register pushes, zero RIP-rel, stops before `mov eax, 0x3048`).
pub const RVA_SCR_FIBER_DRAIN: usize = 0x01D6_08B0;
pub const ENTRY_SCR_FIBER_DRAIN: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53,
];

/// `rage::scrThread::UpdateAll(u32 insCount)` (`0x143DEC110`) & verified `sm_Threads` offsets
/// (`0x143DEC159..0x143DEC1E7`, `0x1429D5E60`).
/// At `0x143DEC1E0`: `cmp dword ptr [rdi + 0x34C], 0x64; je skip` pauses a single thread cleanly
/// without killing it or resetting its state; `[rdi + 0x39E] == 1` identifies pauseable mission/story
/// scripts (leaving system/HUD/UI/streaming threads completely untouched).
pub const RVA_SCR_UPDATE_ALL: usize = 0x03DE_C110;
pub const ENTRY_SCR_UPDATE_ALL: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xA0, 0x00, 0x00, 0x00,
];
pub const RVA_SCR_THREADS_DATA: usize = 0x09DF_7858;
pub const RVA_SCR_THREADS_COUNT: usize = 0x09DF_7860;
pub const SCR_THREAD_STATE_OFF: usize = 0x344;
pub const SCR_THREAD_ID_OFF: usize = 0x348;
// --- Verified game functions called directly (prologue checked before calling) ---
pub const RVA_GET_ENTITY_SKELETON: usize = 0x04E2_58A0;
pub const ENTRY_GET_ENTITY_SKELETON: &[u8] = &[
    0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCE, 0xE8, 0x43, 0x00, 0x00,
];

pub const RVA_GET_BONE_IDX_FROM_TAG: usize = 0x0007_46E0;
pub const ENTRY_GET_BONE_IDX_FROM_TAG: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53,
];

pub const RVA_GET_ENTITY_BONE_POS: usize = 0x00AA_A700;
pub const ENTRY_GET_ENTITY_BONE_POS: &[u8] = &[
    0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x58, 0x4C, 0x89, 0xC6,
];

pub const RVA_PUT_PIECE: usize = 0x0385_0C10;
pub const ENTRY_PUT_PIECE: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x56];

pub const RVA_ITEM_DEF: usize = 0x0006_5FB0;
pub const ENTRY_ITEM_DEF: &[u8] = &[
    0x0F, 0xB6, 0xC1, 0x48, 0x8D, 0x0C, 0x40, 0xC1, 0xE1, 0x04, 0x48, 0x03,
];

pub const RVA_LOCK: usize = 0x0000_4B40;
pub const RVA_UNLOCK: usize = 0x04D9_DAB0;
pub const ENTRY_UNLOCK: &[u8] = &[0x48, 0x8B, 0x01, 0xFF, 0x49, 0x10];
pub const RVA_NATIVES_LOCK: usize = 0x0AAD_44E0;

// Streaming look preloader (verified in `swap/wears.rs` for 1.0.2.1)
pub const RVA_DEFAULT_LOOK: usize = 0x05B5_6080;
pub const ENTRY_DEFAULT_LOOK: &[u8] = &[0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x28];
pub const RVA_LOAD_LOOK: usize = 0x05BA_FA20;
pub const ENTRY_LOAD_LOOK: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x70];

// Script-thread entity control & native feed toast functions (verified by disassembly of 1.0.2.1)
/// `EntityPtrToRef16(entity: *mut u8, out_ref: *mut [u64; 2], mode: u32)` (`0x1402A6520`, mode=2).
pub const RVA_ENTITY_TO_REF16: usize = 0x002A_6520;
pub const ENTRY_ENTITY_TO_REF16: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x38];

/// `PLAYER::GET_PLAYER_INTERACTION_TARGET_ENTITY` inner (`0x1420F4C30`):
/// `(player_index, out_ref16, include_blocked, include_item_target) -> bool`.
pub const RVA_GET_PLAYER_INTERACTION_TARGET_ENTITY: usize = 0x020F_4C30;
pub const ENTRY_GET_PLAYER_INTERACTION_TARGET_ENTITY: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x28,
];
pub(super) const RVA_LOAD_LOOK_REQUEST_DTOR: usize = 0x05DA_07D0;
pub(super) const ENTRY_LOAD_LOOK_REQUEST_DTOR: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20];

/// `FREEZE_ENTITY_POSITION` inner (`0x143C32630`, called under `RVA_NATIVES_LOCK`).
pub const RVA_FREEZE_ENTITY: usize = 0x03C3_2630;
pub const ENTRY_FREEZE_ENTITY: &[u8] =
    &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x30];

/// `SET_ENTITY_COLLISION` direct `CEntity*` inner (`0x1420833E0`).
pub const RVA_SET_ENTITY_COLLISION: usize = 0x0208_33E0;
pub const ENTRY_SET_ENTITY_COLLISION: &[u8] = &[0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x28];

/// the Xbox title native synchronous physics `WorldProbe` raycast primitives (verified by disassembly of
/// `0x144B9C030` and `0x140FDBA70` in `game_scarlett_master.exe` 1.0.2.1):
/// - `CShapeTestProbeDesc::Ctor` (`0x1451AE520`): initializes 0x500-byte probe descriptor on stack.
/// - `CShapeTestProbeDesc::GetProbe` (`0x144FEBB80`): returns `desc + 0x4A0` inner probe pointer.
/// - `SetStartAndEnd` (`0x1451AE4B0`): sets 16-byte aligned start/end `Vec4` endpoints.
/// - `SetResultsStructure` (`0x144F65500`): attaches `phIntersection` hit buffer (`0x30` bytes/hit).
/// - `SubmitSyncProbe` (`0x14141ABE0` -> `0x140411760`): runs synchronous raycast against `PHLEVEL`,
///   writing hit world position `(x, y, z)` at `[hit + 0x00..0x0C]` and returning hit count.
pub const RVA_WORLD_PROBE_CTOR: usize = 0x051A_E520;
pub const ENTRY_WORLD_PROBE_CTOR: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCE];
pub const RVA_WORLD_PROBE_GET: usize = 0x04FE_BB80;
pub const ENTRY_WORLD_PROBE_GET: &[u8] = &[0x48, 0x8D, 0x81, 0xA0, 0x04, 0x00, 0x00, 0xC3];
pub const RVA_WORLD_PROBE_SET_SE: usize = 0x051A_E4B0;
pub const ENTRY_WORLD_PROBE_SET_SE: &[u8] = &[0xC4, 0xC1, 0x78, 0x28, 0x00, 0xC5, 0xF8, 0x28];
pub const RVA_WORLD_PROBE_SET_RES: usize = 0x04F6_5500;
pub const ENTRY_WORLD_PROBE_SET_RES: &[u8] = &[0x41, 0x81, 0xF8, 0xFE, 0xFF, 0x00, 0x00, 0xB8];
pub const RVA_WORLD_PROBE_SUBMIT: usize = 0x0141_ABE0;
pub const ENTRY_WORLD_PROBE_SUBMIT: &[u8] = &[0x48, 0x89, 0x91, 0x70, 0x04, 0x00, 0x00, 0x4C];
/// Verified RAGE 9 `WorldProbe` include flags:
/// - `0x4` (`FindGroundZ` `0x140FDBC34`): static world/map/interior geometry (floors, walls, stairs).
/// - `0x2084` (`0x143468401`): map + objects/furniture/cover (floors, walls, beds, couches, tables).
pub const WORLD_PROBE_FLAGS_MAP: u64 = 0x0004;
pub const WORLD_PROBE_FLAGS_MAP_AND_PROPS: u64 = 0x2084;
pub const WORLD_PROBE_TYPE_FLAGS: u64 = 0x0040_0000;

/// Verified `CInteriorProxy` & `CDoorSystemData` globals and helpers (`game_scarlett_master.exe` 1.0.2.1):
/// - `RVA_INTERIOR_PROXY_POOL` (`0x09E5_76C8`): `fwPool<CInteriorProxy>` (`+0x00` arch_key, `+0x30` bboxMin, `+0x40` bboxMax)
/// - `RVA_DOOR_SYSTEM_POOL` (`0x07C2_2DF0`): `fwPool<CDoorSystemData>` (`+0x2C` entity_id, `+0x34` flags)
/// - `GetInteriorAtCoords` (`0x0196_E550`) & `GetDoorEntity` (`0x054A_A3E0`).
pub const RVA_INTERIOR_PROXY_POOL: usize = 0x09E5_76C8;
pub const RVA_DOOR_SYSTEM_POOL: usize = 0x07C2_2DF0;
pub const RVA_GET_INTERIOR_AT_COORDS: usize = 0x0196_E550;
pub const ENTRY_GET_INTERIOR_AT_COORDS: &[u8] =
    &[0x48, 0x83, 0xEC, 0x38, 0xC5, 0xF8, 0x28, 0x01, 0x48, 0x8D];
pub const RVA_GET_DOOR_ENTITY: usize = 0x054A_A3E0;
pub const ENTRY_GET_DOOR_ENTITY: &[u8] =
    &[0x81, 0xF9, 0xFF, 0xFF, 0x01, 0x00, 0x74, 0x4D, 0x48, 0x8B];
pub(super) const PROXY_ARCH_KEY_OFF: usize = 0x00;
pub(super) const PROXY_BBOX_MIN_OFF: usize = 0x30;
pub(super) const PROXY_BBOX_MAX_OFF: usize = 0x40;
pub(super) const DOOR_ENTITY_ID_OFF: usize = 0x2C;
pub(super) const DOOR_FLAGS_OFF: usize = 0x34;
pub(super) const DOOR_LOCK_MASK: u32 = 0x01B8_0441;

/// `CEntity::SetIsVisibleForModule(ent, module_bit, visible, update_attached)` (`0x140B19CC0`,
/// verified against 1.0.2.1). Clears/sets `1 << module_bit` in the entity's 32-bit visibility
/// extension, updates `[ent + 0x34]` bit 0 (`IS_VISIBLE`), immediately updates `CObject` drawables
/// (`0x1409AD580`) & render-thread visibility (`0x1402E5B80`), and when `update_attached = 1`
/// propagates cleanly to attached children (e.g. the cigar box's hinged lid).
pub const RVA_SET_ENTITY_VISIBLE_MODULE: usize = 0x00B1_9CC0;
pub const ENTRY_SET_ENTITY_VISIBLE_MODULE: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x50, 0x45, 0x89,
];

/// `SET_ENTITY_COORDS` inner (`0x141B74350`, heading in radians, called under `RVA_NATIVES_LOCK`).
pub const RVA_SET_ENTITY_COORDS: usize = 0x01B7_4350;
pub const ENTRY_SET_ENTITY_COORDS: &[u8] = &[
    0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x98, 0x00, 0x00, 0x00,
];

/// Native `camInterface::FadeOut(duration_ms: u32, hold_black: u8)` (`0x143DDC280`):
/// fades the viewport smoothly to solid ARGB black (`0xFF000000`) and holds black at the end
/// when `hold_black = 1` (verified against engine callers `0x006AE67C` & `0x021C3B97`).
pub const RVA_CAM_FADE_OUT: usize = 0x03DD_C280;
pub const ENTRY_CAM_FADE_OUT: &[u8] = &[0x48, 0x83, 0xEC, 0x38, 0x4C, 0x8D, 0x44, 0x24];

/// Native `camInterface::FadeIn(duration_ms: u32)` (`0x145B6DA90`):
/// fades the viewport smoothly back in from solid black (verified against engine callers
/// `0x006AE653` & `0x021C3BA5`).
pub const RVA_CAM_FADE_IN: usize = 0x05B6_DA90;
pub const ENTRY_CAM_FADE_IN: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0x48, 0x8D, 0x54, 0x24];

/// Native `camInterface::IsFadedOut() -> u8` (`0x144F862F0`, wrapped by script native `0x03CD4910`).
pub const RVA_CAM_IS_FADED_OUT: usize = 0x04F8_62F0;
pub const ENTRY_CAM_IS_FADED_OUT: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0xE8, 0x27, 0x00, 0x00];

/// Native `camInterface::IsFadedIn() -> u8` (`0x144F61CE0`, wrapped by script native `0x03CD48C0`).
pub const RVA_CAM_IS_FADED_IN: usize = 0x04F6_1CE0;
pub const ENTRY_CAM_IS_FADED_IN: &[u8] = &[0x48, 0x83, 0xEC, 0x28, 0xE8, 0x37, 0x46, 0x02];

/// Legacy `RVA_CLEAR_PED_TASKS_IMM` (`0x144AA4B50`, retained unchanged for existing callers).
pub const RVA_CLEAR_PED_TASKS_IMM: usize = 0x04AA_4B50;
pub const ENTRY_CLEAR_PED_TASKS_IMM: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40];

/// Real `TASK::CLEAR_PED_TASKS` inner (`0x1444F74C0`, wrapper `0x1444BD540`, hash `0x73B08EDD443F0130`):
/// `(ped_ref16: *const EntityRef16, clear_non_temp_events: u8, clear_primary: u8, clear_secondary: u8, reset_motion: u8)`
/// calls `0x145C79E80(ped, clear_primary, clear_secondary)` (graceful `MakeAbortable` + task quit without
/// freeing `CTask*` mid-update), optionally clears non-temp events (`0x1409C4A90`) and resets locomotion
/// desired speed (`0x145419180`), and clears event group (`0x141C97AE0`).
pub const RVA_CLEAR_PED_TASKS_PRIMARY: usize = 0x044F_74C0;
pub const ENTRY_CLEAR_PED_TASKS_PRIMARY: &[u8] = &[
    0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x50, 0x48, 0x8B,
];

/// `TASK::CLEAR_PED_SECONDARY_TASK` inner (`0x1444F75D0`, wrapper `0x1444BD4D0`, hash `0x06DF28F8E8931309`,
/// takes `CPed*` directly): calls `0x145C79E80(ped, 0, 1)` (secondary task tree only) + `0x141C97AE0(eventGroup, -1)`.
pub const RVA_CLEAR_PED_TASKS: usize = 0x044F_75D0;
pub const ENTRY_CLEAR_PED_TASKS: &[u8] = &[
    0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x85, 0xC9, 0x74, 0x3E, 0x48, 0x89,
];

/// Real `TASK::CLEAR_PED_TASKS_IMMEDIATELY` inner (`0x141C97670`, wrapper `0x1444BD5C0`):
/// `(ped_ref16: *const EntityRef16, keep_secondary: u8, force_idle_motion: u8)`
/// resolves `CPed*` (`0x14526E340`), zeroes physics velocity, invokes `CPed::ClearTasksImmediately`
/// (`0x141C97B40`), and when `force_idle_motion == 1` forces `MOTIONSTATE_IDLE` (`0x9072A713`).
pub const RVA_CLEAR_PED_TASKS_IMM_REAL: usize = 0x01C9_7670;
pub const ENTRY_CLEAR_PED_TASKS_IMM_REAL: &[u8] = &[
    0x56, 0x53, 0x48, 0x83, 0xEC, 0x38, 0x48, 0x8B, 0x01, 0x48, 0x8B, 0x49,
];

/// Real `TASK::STOP_ANIM_TASK` inner (`0x1444EC5A0`, wrapper `0x1444C41A0`):
/// `(entity_ref16: *const EntityRef16, dict_hash: u32, clip_hash: u32, blend_out_delta: f32)`
/// finds the active `CTaskScriptedAnimation` matching `(dict_hash, clip_hash)` and blends it out cleanly.
pub const RVA_STOP_ANIM_TASK: usize = 0x044E_C5A0;
pub const ENTRY_STOP_ANIM_TASK: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x60,
];

// --- Verified Milestone 3: 2-Stage Ped Model Streaming, World-Space Ped Spawning, AI Tasks, Blips & GPS ---
/// `rage::sysMemAllocator::Allocate` (`0x144F97130`, live-verified in `mod-burglary`).
pub const RVA_GAME_ALLOC: usize = 0x04F9_7130;
pub const ENTRY_GAME_ALLOC: &[u8] = &[0xBA, 0x10, 0x00, 0x00, 0x00, 0xE9, 0x36, 0x50, 0xE0, 0xFF];

/// 2-stage TLS-free model streaming pipeline (live-verified in `mod-burglary/src/rva.rs`):
/// Stage 1: `CModelRequest::Request` (`0x016F_74F0`) / `HasLoaded` (`0x0207_8B00`) / `Release` (`0x0161_1D80`).
/// Stage 2: `strModelRequest::Request` (`0x007A_0F90`, flags=`0x16`) / `IsRequested` (`0x0530_80E0`) /
///          `Release` (`0x052D_56F0`), plus `CModelInfo::HasLoaded(model_idx)` (`0x04F1_6110`, works directly for peds `type==5`).
pub const RVA_MODEL_REQ_REQUEST: usize = 0x016F_74F0;
pub const ENTRY_MODEL_REQ_REQUEST: &[u8] =
    &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x60, 0x48, 0x89, 0xD3];
pub const RVA_MODEL_REQ_HAS_LOADED: usize = 0x0207_8B00;
pub const ENTRY_MODEL_REQ_HAS_LOADED: &[u8] =
    &[0x0F, 0xB6, 0x41, 0x14, 0x83, 0xF8, 0x01, 0x75, 0x09, 0x48];
pub const RVA_MODEL_REQ_RELEASE: usize = 0x0161_1D80;
pub const ENTRY_MODEL_REQ_RELEASE: &[u8] =
    &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x0F, 0xB6, 0x41, 0x14, 0x83];
pub const RVA_STR_REQ_MODEL: usize = 0x007A_0F90;
pub const ENTRY_STR_REQ_MODEL: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57];
pub const RVA_STR_REQ_HAS_LOADED: usize = 0x0530_80E0;
pub const ENTRY_STR_REQ_HAS_LOADED: &[u8] =
    &[0x0F, 0xB7, 0x01, 0xA9, 0xFF, 0x3F, 0x00, 0x00, 0x0F, 0x85];
pub const RVA_STR_REQ_RELEASE: usize = 0x052D_56F0;
pub const ENTRY_STR_REQ_RELEASE: &[u8] =
    &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x0F, 0xB7, 0x01, 0xA9, 0xFF];
pub const RVA_MODEL_HAS_LOADED: usize = 0x04F1_6110;
pub const ENTRY_MODEL_HAS_LOADED: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54];
pub const RVA_STR_REQ_TAG: usize = 0x0AAE_B6EC;

/// `CPedFactory::CreatePedDirect` (`0x143B6A750`) look-resolution & look-loaded helpers:
/// - `GetModelLookEntry(model_idx, look_idx) -> *const LookEntry` (`0x145B56120` -> `0x141D6FCE0`):
///   returns the `0x20`-byte look entry `{ +0x00: u32 look_id, +0x04: u32 outfit_store_id, ... }`, or NULL past end.
/// - `HasLookLoaded(model_idx, look12, flags) -> u8` (`0x14032AC60`): returns 1 once the look's clothing/body pack is resident.
/// - `MANDY_PIPEWORK_OUTFIT_ID` (`0x181B_1544`): Mandy's authentic Pipework Character (bikini top `0x662D_9BF7`,
///   g-string `0x191C_995C`, flip-flops `0x9690_A6D0`, necklace `0xBCB9_EEF9`, plus Pipework hair/head/body).
pub const RVA_GET_MODEL_LOOK_ENTRY: usize = 0x05B5_6120;
pub const ENTRY_GET_MODEL_LOOK_ENTRY: &[u8] = &[
    0x56, 0x48, 0x83, 0xEC, 0x20, 0x89, 0xD6, 0xE8, 0xA4, 0xC8, 0x33, 0xFF,
];
pub const RVA_HAS_LOOK_LOADED: usize = 0x0032_AC60;
pub const ENTRY_HAS_LOOK_LOADED: &[u8] = &[
    0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x38, 0x89, 0xC8, 0xF7,
];
pub const MANDY_PIPEWORK_OUTFIT_ID: u32 = 0x181B_1544;

/// Native in-game `CEntityPromptNameComponent` (ECS slot `0x6a`, pool `0x1499AB020`, manager `0x14993C290`):
/// read directly by `GetPedPromptDisplayName` (`0x142FF4F50` -> `0x1430454B0` -> `dword [comp + 0x20]`)
/// and formatted through `CTheText` (`0x1436FA1C5` -> `0x1422DB5B0` -> `0x141816DD0`) so locking onto
/// Mandy displays `"MANDY"` (`0x2CF6_1041`) instead of ambient `"LOCAL"`.
pub const RVA_GET_ENTITY_PROMPT_NAME_COMP: usize = 0x0275_1110;
pub const ENTRY_GET_ENTITY_PROMPT_NAME_COMP: &[u8] = &[
    0xB8, 0x11, 0x05, 0x00, 0x00, 0x48, 0x8D, 0x15, 0x94, 0xE2, 0x46, 0x08,
];
pub const RVA_ADD_ENTITY_PROMPT_NAME_COMP: usize = 0x01A5_CAE0;
pub const ENTRY_ADD_ENTITY_PROMPT_NAME_COMP: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0xB8,
];
pub const RVA_ENTITY_PROMPT_NAME_MGR: usize = 0x0993_C290;
pub const RVA_ENTITY_PROMPT_NAME_POOL: usize = 0x099A_B020;
/// Verified stock `CTheText` label hash for `"Mandy"` (proven live in Contacts & WhatUp! chat header).
pub const MANDY_PROMPT_NAME_HASH: u32 = 0x2CF6_1041;

/// 100% TLS-free world-space ped creation & cleanup (verified at `0x144BEFC20`, `0x144C0CC00`, `0x143B6A750`, `0x1409EA7E0`).
/// When `byte [params + 8] == 0x22`, `CPedFactory::CreatePedDirect` (`0x143B6A750`) automatically resolves
/// and applies the ped's stock default outfit (`0x14075F0E0` + `0x14032AC60` + `0x145BAFA20`), constructs `CPed`,
/// and adds it to `CGameWorld` (`0x141081000`).
pub const RVA_PED_CREATE_PARAMS_INIT: usize = 0x009A_C2E0;
pub const ENTRY_PED_CREATE_PARAMS_INIT: &[u8] =
    &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x38, 0xC5, 0xF8, 0x29, 0x74];
pub const RVA_PED_CREATE_DIRECT: usize = 0x03B6_A750;
pub const ENTRY_PED_CREATE_DIRECT: &[u8] =
    &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x80, 0x79, 0x08];
pub const RVA_PED_POST_SPAWN_INIT: usize = 0x0128_AC60;
pub const ENTRY_PED_POST_SPAWN_INIT: &[u8] =
    &[0x56, 0x53, 0x48, 0x83, 0xEC, 0x58, 0x44, 0x89, 0xC3, 0x41];
/// Universal lock-free, double-delete-safe `CEntity::QueueDestroy(CEntity*) -> u8` (`0x1409EA7E0`,
/// reads `[entity + 0x30]` entity kind so it works on `CPed`, `CVehicle`, and `CObject`).
/// Exact 8-byte RIP-free instruction-boundary prologue (`push rsi; sub rsp, 0x20; mov rsi, rcx`).
pub const RVA_QUEUE_DESTROY_ENTITY: usize = 0x009E_A7E0;
pub const ENTRY_QUEUE_DESTROY_ENTITY: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCE];
/// Direct `CPed::Destroy(CPed* ped, u8 arg2) -> u8` (`0x14124D700`, single funnel for ALL 10 ped
/// destruction sites including `QueueDestroy` drain `0x14138BBC5` AND population/area cleanup
/// `0x141AA60E0` which bypasses `CEntity::QueueDestroy` for `kind == 3` peds!).
/// Exact 8-byte RIP-free instruction-boundary prologue (`push rsi; sub rsp, 0x20; mov rsi, rcx`).
pub const RVA_DESTROY_PED: usize = 0x0124_D700;
pub const ENTRY_DESTROY_PED: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCE];
/// Direct `CVehicle::Destroy(CVehicle* veh, u8 arg2) -> u8` (`0x142363D20`, all 8 direct vehicle
/// destruction sites including `QueueDestroy` drain `0x14138BC1D`).
/// Exact 10-byte RIP-free instruction-boundary prologue (`push r15; push r14; push r12; push rsi; push rdi; push rbp; push rbx`).
pub const RVA_DESTROY_VEHICLE: usize = 0x0236_3D20;
pub const ENTRY_DESTROY_VEHICLE: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53];
/// Population/scenario ped-deletion gate `CanPedBeDeleted(CPed*, u8 allow_flag) -> u8` (`0x1450C1070`,
/// 8 callers across `CPedPopulation` and scenario cleanup at `0x144A7xxxx`).
/// Exact 7-byte RIP-free instruction-boundary prologue (`push rsi; push rdi; push rbx; sub rsp, 0x20`).
pub const RVA_CAN_PED_BE_DELETED: usize = 0x050C_1070;
pub const ENTRY_CAN_PED_BE_DELETED: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20];

/// `ReqApply(CPed*, u32 req_id, cb_ok, cb_fail) -> u8` (`0x1427782F0`, verified against 1.0.2.1).
/// Invoked asynchronously by `cb1` (`RVA_CB1_INVOKE = 0x0279_9230`) when an atomic clothing request
/// completes streaming; synchronously calls `DRESS` (`0x1419E4E60`) -> `APPLY_OUTFIT` (`0x142778520`).
/// Exact 13-byte RIP-free instruction-boundary prologue (`push r14..rbx; sub rsp, 0x80`).
pub const RVA_REQ_APPLY: usize = 0x0277_82F0;
pub const ENTRY_REQ_APPLY: &[u8] = &[
    0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x80, 0x00, 0x00, 0x00,
];

/// `APPLY_OUTFIT(CPed*, const Look12*, u8 mode, ...) -> u8` (`0x142778520`, verified against 1.0.2.1).
/// Single engine funnel for all 6 outfit-application call sites (`0x1406E8535`, `DRESS` `0x1419E4EC8`,
/// `0x142797E32`, `0x1439990B1`, `0x1439991E8`, `0x1439993C3`), every one of which handles `0`
/// (refused) cleanly by invoking `cb_fail` / freeing `req_id` / returning synchronously.
/// Note: NOT placed in `verify_all_entries` because `undress-wardrobe`'s Character Swap hooks
/// `0x142778520` with an `E9` thunk before `intimacy::install`; `crate::vise::host::detour` chains
/// cleanly ahead of it via `ExternalDetour::Rel32`.
pub const RVA_APPLY_OUTFIT: usize = 0x0277_8520;
pub const ENTRY_APPLY_OUTFIT: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x08,
    0x01, 0x00, 0x00,
];

/// Read-only ped state queries (100% TLS-free):
/// - `IsPedDeadOrDying(ped_ref: u32) -> u8` (`0x144E23920`: checks `death_state in {5, 6}`).
/// - `GetPedVehicle(ped_ref: u32) -> CVehicle*` (`0x144EB3750` -> `0x144EB3780` -> `0x144EB37F0`).
pub const RVA_IS_PED_DEAD_OR_DYING: usize = 0x04E2_3920;
pub const ENTRY_IS_PED_DEAD_OR_DYING: &[u8] =
    &[0x48, 0x83, 0xEC, 0x28, 0xE8, 0x17, 0x00, 0x00, 0x00, 0x83];
pub const RVA_GET_PED_VEHICLE: usize = 0x04DD_7510;
pub const ENTRY_GET_PED_VEHICLE: &[u8] = &[
    0x48, 0x83, 0xEC, 0x28, 0xE8, 0x27, 0x00, 0x00, 0x00, 0x48, 0x85, 0xC0, 0x74, 0x0F, 0xF6, 0x40,
];

/// Verified native in-game `CPedGroup` / `CPedGroups` companion follower implementations (called under `RVA_NATIVES_LOCK`):
/// - `PED::GET_PED_GROUP_INDEX` (`0x145E8F3B0`, wrapper `0x144BCC890`, hash `0x4B18598A0E9D1ECC`):
///   `(out_group_id: *mut GroupId16, ped: *const CPed)` — returns the ped's 16-byte `GroupId16` (for Jason,
///   converts his permanent `PLAYER_GROUP` index `[group + 0x12E0]` when `[group + 0x1260] == 6`).
/// - `PED::SET_GROUP_SEPARATION_RANGE` (`0x144BE2E40`, wrapper `0x144BD70A0`, hash `0x73011B1BBEFD387A`):
///   `(group_id: *const GroupId16, range: f32)` — writes `CPedGroup + 0x101C` (`m_fMaxSeparation`) via `0x141AE8850`.
/// - `PED::SET_GROUP_FORMATION` (`0x144BE2E90`, wrapper `0x144BD7040`, hash `0x508173E131D0A03C`):
///   `(group_id: *const GroupId16, formation_type: i32)` — maps enum via `0x14413BA80` -> `0x14127F310` (`0` = default).
/// - `PED::SET_PED_AS_GROUP_MEMBER` (`0x144BE21E0`, wrapper `0x144BD7B80`, hash `0x9A24CE4A60CB7F01`):
///   `(ped_ref: *const EntityRef16, group_id: *const GroupId16)` — checks `IsWithinSeparationRange` (`0x144151920`),
///   calls `CPedGroupMembership::AddFollower` (`0x141817240`), updates `CPedGroup::Process` (`0x140E6D980`),
///   and links follower into native `CPedGroupIntelligence` (`0x140F94B30` -> `CTaskFollowLeaderInFormation` + vehicle sync).
/// - `PED::SET_PED_NEVER_LEAVES_GROUP` (`0x144BE1A70`, wrapper `0x144BD8430`, hash `0x4C0DB9B8D1D0BDBF`):
///   `(ped_ref: *const EntityRef16, group_id: *const GroupId16, toggle: u8)` — sets bit `0x1C` of `[ped_config_flags + 0xE40]`.
/// - `PED::IS_PED_IN_GROUP_OF` (`0x144BE7A90`, wrapper `0x144BD0840`, hash `0xCB98EE6E644FE1C7`):
///   `(ped: *const CPed, group_id: *const GroupId16, check_leader: u8) -> u8` — checks group membership.
/// - `PED::REMOVE_PED_FROM_GROUP` (`0x144BE5690`, wrapper `0x144BD43F0`, hash `0x04EB943D128BFF80`):
///   `(ped_ref: *const EntityRef16)` — removes non-player ped from `CPedGroupMembership` (`0x140997760`),
///   updates `CPedGroup::Process` (`0x140E6D980`), and unlinks from group intelligence (`0x1404DFA50`).
pub const RVA_GET_PED_GROUP_INDEX: usize = 0x05E8_F3B0;
pub const ENTRY_GET_PED_GROUP_INDEX: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40, 0xC5];
pub const RVA_SET_GROUP_SEPARATION_RANGE: usize = 0x04BE_2E40;
pub const ENTRY_SET_GROUP_SEPARATION_RANGE: &[u8] =
    &[0x48, 0x83, 0xEC, 0x48, 0xC5, 0xF8, 0x29, 0x74];
pub const RVA_SET_GROUP_FORMATION: usize = 0x04BE_2E90;
pub const ENTRY_SET_GROUP_FORMATION: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x38, 0xC5, 0xF8];
pub const RVA_SET_PED_AS_GROUP_MEMBER: usize = 0x04BE_21E0;
pub const ENTRY_SET_PED_AS_GROUP_MEMBER: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53];
pub const RVA_SET_PED_NEVER_LEAVES_GROUP: usize = 0x04BE_1A70;
pub const ENTRY_SET_PED_NEVER_LEAVES_GROUP: &[u8] =
    &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC];
pub const RVA_IS_PED_IN_GROUP_OF: usize = 0x04BE_7A90;
pub const ENTRY_IS_PED_IN_GROUP_OF: &[u8] = &[0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x38];
pub const RVA_REMOVE_PED_FROM_GROUP: usize = 0x04BE_5690;
pub const ENTRY_REMOVE_PED_FROM_GROUP: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x38, 0x48, 0x8B];

/// `PED::SET_PED_SWEAT` (`0x1404BDA790`, hash `0xA69C82E0D84FBFA0`) — script-VM native handler
/// taking `(EntityRef16 handle[2 slots], f32 sweat)`. Delights Show Night uses `40/70/100` for
/// the visible dance sweat; values above `1.0` overdrive RAGE9's water-drip sheet. Must be called
/// through VISE's `invoke_native` (which builds the `Gta6NativeCallCtx` call frame), never as a
/// direct C function. Kept as a version-checked sentinel; see `set_ped_sweat_locked`.
pub const RVA_SET_PED_SWEAT: usize = 0x04BD_A790;
pub const ENTRY_SET_PED_SWEAT: &[u8] = &[
    0x56, 0x48, 0x83, 0xEC, 0x40, 0xC5, 0xF8, 0x29, 0x74, 0x24, 0x30, 0x83, 0x79, 0x10, 0x00, 0x48,
];
/// Native hashes (VISE `profiles/natives.1.0.2.1.json`):
/// `PED::SET_PED_SWEAT` and `PED::_CLEAR_PED_SWEAT` (the latter restores automatic sweating).
pub const NATIVE_SET_PED_SWEAT: u64 = 0xA69C_82E0_D84F_BFA0;
pub const NATIVE_CLEAR_PED_SWEAT: u64 = 0xEBD9_4156_96AC_CF5C;

/// Verified native in-game companion relationship & non-temporary event blocking RVAs (1.0.2.1):
/// - `REL_PLAYER_ALLY_HASH = 0xA448_EF1C` (`joaat("REL_PLAYER_ALLY")`, `.rdata 0x1465B0328`):
///   used by the game's own `CPedGroup` companion recruitment (`0x1439A702C..0x1439A704E`) and
///   friendly-target checks (`0x1427FC97A`).
/// - `RVA_SET_PED_REL_GROUP_HASH` (`0x141742AA0`): `fn(ped: CPed*, hash: *const u32, set_default: u8)` —
///   resolves `CRelationshipGroup*` (`0x140113960`), sets both current (`+0x50`) and default (`+0x40`)
///   relationship groups via `0x1420861B0`, and updates the relationship registry (`0x143C60840`).
/// - `RVA_GET_REL_GROUP` (`0x144FC0450`): `fn(ped: CPed*) -> *const CRelationshipGroup` (`+0x10 = u32 hash`).
/// - `RVA_SET_PED_CONFIG_FLAG` (`0x141267370`): `fn(ped: CPed*, flag: u32, enable: u8)` — used with
///   `PED_CONFIG_FLAG_PLAYER_ALLY_COMPANION = 222` (`orb $0x40, [flags+0x2B]` at `0x1439A704E`).
/// - `RVA_GET_PED_INTEL_EVENTS` (`0x144D9F7C0`) + `RVA_CLEAR_PED_NON_TEMP_EVENTS` (`0x1409C4A90`) +
///   `RVA_GET_PED_EVENT_BLOCKING_COMP` (`0x144EDA820`) + `RVA_SET_PED_EVENT_BLOCKING` (`0x140439150`):
///   verified directly from `PED::SET_BLOCKING_OF_NON_TEMPORARY_EVENTS` (`0x144BDFF80`, hash `0x1F04AC9828A5330A`).
///   Calling slot `source = 1` with `duration_sec = -1.0` sets infinite expiry (`0xFFFF_FFFF`) into
///   `[comp + 0x78]` and `[comp + 0xC8]` with zero script-thread lifetime dependency, stopping ambient
///   flee/panic/911-phone witness reactions while preserving `CPedGroup` follow & vehicle-boarding AI.
pub const REL_PLAYER_ALLY_HASH: u32 = 0xA448_EF1C;
pub const PED_CONFIG_FLAG_PLAYER_ALLY_COMPANION: u32 = 222;
pub const RVA_SET_PED_REL_GROUP_HASH: usize = 0x0174_2AA0;
pub const ENTRY_SET_PED_REL_GROUP_HASH: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48];
pub const RVA_GET_REL_GROUP: usize = 0x04FC_0450;
pub const ENTRY_GET_REL_GROUP: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x89, 0xCE];
pub const RVA_SET_PED_CONFIG_FLAG: usize = 0x0126_7370;
pub const ENTRY_SET_PED_CONFIG_FLAG: &[u8] = &[0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x28];
pub const RVA_GET_PED_INTEL_EVENTS: usize = 0x04D9_F7C0;
pub const ENTRY_GET_PED_INTEL_EVENTS: &[u8] = &[0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D];
pub const RVA_CLEAR_PED_NON_TEMP_EVENTS: usize = 0x009C_4A90;
pub const ENTRY_CLEAR_PED_NON_TEMP_EVENTS: &[u8] =
    &[0x45, 0x89, 0xC1, 0x41, 0x89, 0xD0, 0x31, 0xD2];
pub const RVA_GET_PED_EVENT_BLOCKING_COMP: usize = 0x04ED_A820;
pub const ENTRY_GET_PED_EVENT_BLOCKING_COMP: &[u8] =
    &[0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D];
pub const RVA_SET_PED_EVENT_BLOCKING: usize = 0x0043_9150;
pub const ENTRY_SET_PED_EVENT_BLOCKING: &[u8] = &[0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57];

/// Verified native in-game `TASK_*` script-thread implementations (called under `RVA_NATIVES_LOCK`):
/// - `TASK_FOLLOW_NAV_MESH_TO_COORD` (`0x1444E80A0`, wrapper `0x1444C5780`, hash `0xB18F2271E4EB8ABE`, `tid=0x41`):
///   full RAGE navmesh pathfinder (`CTaskComplexControlMovement` `0x108` + `0x1434F0A30`, `m_fWarpTimer = timeout * 0.001`,
///   so `-1` disables warping) — walks cleanly around walls, furniture, doors, and down stairs on dismissal.
/// - `TASK_WANDER_STANDARD` (`0x1444D4DC0`, wrapper `0x1444CA840`, hash `0x503859E25F493741`):
///   makes a dismissed ped stroll naturally along sidewalks/streets using navmesh.
/// - `TASK_GO_STRAIGHT_TO_COORD` (`0x1444E8930`, wrapper `0x1444C53D0`, hash `0x404713338D66876C`, `tid=0x39`).
/// - `TASK_ENTER_VEHICLE` (`0x144BFD0F0`, wrapper `0x144BF9D30`, hash `0x4A5BE6D558397AB4`, `tid=0x1E`).
/// - `TASK_LEAVE_VEHICLE` (`0x1444E1EA0` -> `0x1444E1F00`, `tid=0x35`, hash `0x5B6F41FD2C24319E`).
/// - `GetPedIntelligence` (`0x144DA10F0`) + `FindTaskActiveByType` (`0x144F3EA60`, verified via `0x144A980C0`):
///   read-only check whether a primary `aiTask` (e.g. `TASK_ID_CONTROL_MOVEMENT = 0x108`) is still active on `ped`.
pub const RVA_TASK_FOLLOW_NAV_MESH_TO_COORD: usize = 0x044E_80A0;
pub const ENTRY_TASK_FOLLOW_NAV_MESH_TO_COORD: &[u8] = &[
    0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x80, 0x05, 0x00,
];
pub const RVA_TASK_WANDER_STANDARD: usize = 0x044D_4DC0;
pub const ENTRY_TASK_WANDER_STANDARD: &[u8] = &[
    0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0x88, 0x00, 0x00, 0x00,
];
pub const RVA_GET_PED_INTELLIGENCE: usize = 0x04DA_10F0;
pub const ENTRY_GET_PED_INTELLIGENCE: &[u8] = &[
    0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00, 0x06, 0x00,
];
/// TLS-free ped clothing/body instance component lookup (`GetReqInfo(handle)` `0x144E59150`,
/// verified in `0x141D25A40` & `0x140F21D7A` where `byte [req_info + 0x2B] & 0x08` is `is_male`).
pub const RVA_GET_REQ_INFO: usize = 0x04E5_9150;
pub const ENTRY_GET_REQ_INFO: &[u8] = &[0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00];
pub const RVA_FIND_TASK_ACTIVE_BY_TYPE: usize = 0x04F3_EA60;
pub const ENTRY_FIND_TASK_ACTIVE_BY_TYPE: &[u8] = &[
    0x8B, 0x05, 0xF2, 0x57, 0xCF, 0x02, 0x4C, 0x8D, 0x0D, 0xA3, 0x65, 0xA1,
];
pub const TASK_ID_CONTROL_MOVEMENT: u32 = 0x108;
/// Native task-tree type constructed by TASK_ENTER_VEHICLE at 0x141BAB940/0x141BABCD5.
pub const TASK_TYPE_ENTER_VEHICLE: u32 = 0x9D;
/// Verified `TASK_TURN_PED_TO_FACE_ENTITY` script task ID (`0x1444EC41C: mov r8d, 5`).
pub const TASK_ID_TURN_TO_FACE_ENTITY: u32 = 0x05;
/// Verified `CTaskEnterVehicle` script task ID passed to `GivePedTask` (`0x1458039AA: mov r8d, 0x30`)
/// and polled via `GET_SCRIPT_TASK_STATUS(ped, 0x30)` (`0x044F_5070`) in the game's Taxi/RydeMe script (`d2601e252151e04b`).
pub const TASK_ID_ENTER_VEHICLE: u32 = 0x30;
/// Verified `CTaskLeaveVehicle` script task ID (`0x35`) assigned by `TASK_LEAVE_VEHICLE`.
pub const TASK_ID_LEAVE_VEHICLE: u32 = 0x35;
/// Verified `CTaskVehicleGoToPointWithAvoidanceAutomobile` script task ID passed to `GiveVehicleDriveTask`
/// (`0x145C3A770: mov dword ptr [rsp + 0x30], 0xcd`) and polled via `GET_SCRIPT_TASK_STATUS(ped, 0xCD)` (`0x044F_5070`).
pub const TASK_ID_VEHICLE_DRIVE_TO_COORD: u32 = 0xCD;
/// Verified `CTaskScriptedAnimation` script task ID passed to `GivePedTask` inside `TASK::TASK_SCRIPTED_ANIMATION`
/// (`0x1444F2D54: mov r8d, 0x97`) and polled via `GET_SCRIPT_TASK_STATUS(ped, 0x97)`.
pub const TASK_ID_SCRIPTED_ANIM: u32 = 0x97;
/// Verified `TASK::GET_SCRIPT_TASK_STATUS(const EntityRef16* ped_ref, u32 script_task_id) -> i32`
/// (`0x1444F5070`, wrapper `0x1444BF470`, hash `0x79CD772A880E4147`).
/// Returns `0` (Waiting) or `1` (Performing) while active, `7` when finished/not running.
/// Automatically handles both ped tasks (`0x05`, `0x30`, `0x35`, `0x41`) and vehicle tasks (`0xCD`).
pub const RVA_GET_SCRIPT_TASK_STATUS: usize = 0x044F_5070;
pub const ENTRY_GET_SCRIPT_TASK_STATUS: &[u8] = &[
    0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x89, 0xCF, 0x89, 0xD1, 0xE8, 0xDF,
];
/// Verified `TASK::TASK_TURN_PED_TO_FACE_ENTITY(const EntityRef16* ped_ref, CEntity* target, i32 duration_ms)`
/// (`0x1444EC280`, wrapper `0x1444C4340`, hash `0xD0373A9A68626CC8`, `tid = 0x05`).
pub const RVA_TASK_TURN_PED_TO_FACE_ENTITY: usize = 0x044E_C280;
pub const ENTRY_TASK_TURN_PED_TO_FACE_ENTITY: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xA0, 0x00,
];
/// `TASK::TASK_COMBAT_PED` inner (`0x1444EA980`), called with 16-byte script refs.
pub const RVA_TASK_COMBAT_PED: usize = 0x044E_A980;
pub const ENTRY_TASK_COMBAT_PED: &[u8] = &[
    0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0xB0, 0x00, 0x00, 0x00,
];

/// Native PTFX streaming & non-looped coordinate playback RVAs (1.0.2.1).
/// Disassembly verified: `0x03C2_22E0` -> `0x03C2_20E0` (`START_PARTICLE_FX_NON_LOOPED_AT_COORD`),
/// whereas `0x03C2_30B0` -> `0x03C2_2EE0` is the looped variant returning a handle.
pub const RVA_REQ_NAMED_PTFX: usize = 0x0446_BB40;
pub const ENTRY_REQ_NAMED_PTFX: &[u8] =
    &[0x56, 0x48, 0x83, 0xEC, 0x60, 0x89, 0xCE, 0xE8, 0x24, 0xE8];
pub const RVA_HAS_NAMED_PTFX: usize = 0x0446_CA30;
pub const ENTRY_HAS_NAMED_PTFX: &[u8] =
    &[0x48, 0x83, 0xEC, 0x28, 0xE8, 0xE7, 0x70, 0x51, 0xFE, 0x48];
pub const RVA_USE_PTFX_ASSET: usize = 0x03C2_1790;
pub const ENTRY_USE_PTFX_ASSET: &[u8] =
    &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x89, 0xCE, 0xE8, 0xD4, 0x8B];
pub const RVA_START_PTFX_NL_COORD: usize = 0x03C2_22E0;
pub const ENTRY_START_PTFX_NL_COORD: &[u8] = &[
    0x56, 0x48, 0x81, 0xEC, 0x90, 0x00, 0x00, 0x00, 0xC4, 0xC1, 0x78, 0x28,
];

/// Verified native jump/climb stage-blocking detours & club shift staff/trespass RVAs (1.0.2.1).
/// - `RVA_IS_JUMP_OR_CLIMB_BLOCKED` (`0x009F_5140`, 7-byte RIP-free prologue): checks the 96-bit
///   `JumpClimbVolumeLockMask` (`0x05F0_2ED0`) + `[CPlayerInfo + 0x10C0]` interior climb ban.
/// - `RVA_IS_POS_IN_RESTRICTED_CLIMB_ZONE` (`0x0541_4F10`, 12-byte RIP-free prologue): called inside
///   `CanClimbHandHold` (`0x040D_F589`, `0x040D_F707`) on stage ledge & stand-up positions.
/// - `RVA_PROCESS_PED_BLOCKING_PUSH_OUT` (`0x00BF_8E50`, 11-byte RIP-free prologue): called by ped
///   locomotion/motion tasks to slide/steer the player off stage blocking polygons (`[CPlayerInfo+0x1068]`)
///   and re-assert jump/action block bits (`[CPlayerInfo+0x1080]+0x101 |= 0x80`, `[CPedIntelligence+0x16D] |= 4`).
pub const RVA_IS_JUMP_OR_CLIMB_BLOCKED: usize = 0x009F_5140;
pub const ENTRY_IS_JUMP_OR_CLIMB_BLOCKED: &[u8] = &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20];
pub const RVA_IS_POS_IN_RESTRICTED_CLIMB_ZONE: usize = 0x0541_4F10;
pub const ENTRY_IS_POS_IN_RESTRICTED_CLIMB_ZONE: &[u8] = &[
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53,
];
pub const RVA_PROCESS_PED_BLOCKING_PUSH_OUT: usize = 0x00BF_8E50;
pub const ENTRY_PROCESS_PED_BLOCKING_PUSH_OUT: &[u8] = &[
    0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x88, 0x00, 0x00, 0x00,
];

/// Native shift worker clearing, scenario blocking & trespass authorization RVAs (1.0.2.1).
pub const RVA_STOP_CURRENT_PLAYING_SPEECH: usize = 0x03CE_A820;
pub const ENTRY_STOP_CURRENT_PLAYING_SPEECH: &[u8] = &[
    0x48, 0x83, 0xEC, 0x28, 0x48, 0x85, 0xC9, 0x74, 0x24, 0x8B, 0x89, 0x9C,
];
pub const RVA_SAFE_DESTROY_PED_CORE: usize = 0x01A2_3380;
pub const ENTRY_SAFE_DESTROY_PED_CORE: &[u8] = &[
    0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x8B, 0xB9, 0x9C, 0x00, 0x00, 0x00,
];
pub const RVA_ADD_SCENARIO_BLOCKING_AABB: usize = 0x02CE_FA90;
pub const ENTRY_ADD_SCENARIO_BLOCKING_AABB: &[u8] = &[
    0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40, 0x80, 0x3D, 0x06, 0x79, 0xF3,
];
pub const RVA_REMOVE_SCENARIO_BLOCKING_AREA: usize = 0x058C_A8C0;
pub const ENTRY_REMOVE_SCENARIO_BLOCKING_AREA: &[u8] = &[
    0x48, 0x83, 0xEC, 0x28, 0x83, 0xF9, 0xFF, 0x74, 0x38, 0x89, 0xC8, 0x25,
];
pub const RVA_GET_COMP_33: usize = 0x04DA_6540;
pub const ENTRY_GET_COMP_33: &[u8] = &[
    0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00, 0x06, 0x00,
];
pub const RVA_GET_WANTED_COMP: usize = 0x04F6_8B80;
pub const ENTRY_GET_WANTED_COMP: &[u8] =
    &[0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00];
pub const RVA_RESET_TRESPASS_SUBTRACKER: usize = 0x0583_5130;
pub const ENTRY_RESET_TRESPASS_SUBTRACKER: &[u8] = &[
    0xC5, 0xFA, 0x10, 0x0D, 0xF0, 0x73, 0x92, 0x00, 0x31, 0xC0, 0xC5, 0xF8,
];
pub const RVA_GET_PED_FLAGS: usize = 0x04EF_6280;
pub const ENTRY_GET_PED_FLAGS: &[u8] =
    &[0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00];
/// Verified ECS ped component `0x13` getter (`0x1450BD950`), checked for `+0x11 bit 7` in both
/// `JumpDisabledCheck` (`0x0433_DD50`) and `ClimbDisabledCheck` (`0x0433_DD10`).
pub const RVA_GET_COMP_13_JUMP_CLIMB: usize = 0x050B_D950;
pub const ENTRY_GET_COMP_13_JUMP_CLIMB: &[u8] = &[
    0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00, 0x06, 0x00,
];
pub const RVA_IS_PED_IN_CZ_ROSTER: usize = 0x04BE_87A0;
pub const ENTRY_IS_PED_IN_CZ_ROSTER: &[u8] = &[
    0x48, 0x83, 0xEC, 0x28, 0x48, 0x8B, 0x05, 0xAD, 0x08, 0xE0, 0x05, 0x44,
];
pub const RVA_GET_COMP_3B_PED_CZ: usize = 0x04EF_6110;
pub const ENTRY_GET_COMP_3B_PED_CZ: &[u8] = &[
    0x89, 0xC8, 0x25, 0x00, 0x00, 0x3E, 0x00, 0x3D, 0x00, 0x00, 0x06, 0x00,
];
pub const RVA_GET_PED_CZ_HASH: usize = 0x0214_5130;
pub const ENTRY_GET_PED_CZ_HASH: &[u8] = &[
    0x56, 0x48, 0x83, 0xEC, 0x30, 0x31, 0xF6, 0x48, 0x85, 0xC9, 0x74, 0x25,
];
pub const RVA_SET_CZ_GROUP_ALERTED: usize = 0x04BD_F660;
pub const ENTRY_SET_CZ_GROUP_ALERTED: &[u8] = &[
    0x48, 0x8B, 0x05, 0xF1, 0x99, 0xE0, 0x05, 0x44, 0x8B, 0x88, 0x80, 0x00,
];
pub const DEFAULT_NAVMESH_FINAL_HEADING: f32 = 40_000.0;
pub const RVA_TASK_GO_STRAIGHT_TO_COORD: usize = 0x044E_8930;
pub const ENTRY_TASK_GO_STRAIGHT_TO_COORD: &[u8] = &[
    0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xE8, 0x03, 0x00, 0x00, 0xC5, 0xF8, 0x29, 0xBC,
];
/// Verified real `TASK::TASK_ENTER_VEHICLE` (`0x145803700`, wrapper `0x144BFA020`,
/// hash `0xB92F63573DF1AF55`, `tid = 0x30`) used by the game's Taxi/RydeMe scripts (`d2601e252151e04b`).
/// Translates script seat indices directly (`inc ebp`: `-1` driver -> `0`, `0` front passenger -> `1`).
pub const RVA_TASK_ENTER_VEHICLE: usize = 0x0580_3700;
pub const ENTRY_TASK_ENTER_VEHICLE: &[u8] = &[
    0x48, 0x81, 0xEC, 0xC8, 0x00, 0x00, 0x00, 0xC5, 0xF8, 0x28, 0x01, 0xC5,
];
pub const RVA_TASK_LEAVE_VEHICLE: usize = 0x044E_1EA0;
pub const ENTRY_TASK_LEAVE_VEHICLE: &[u8] = &[
    0x48, 0x83, 0xEC, 0x68, 0xC4, 0xC1, 0x78, 0x10, 0x01, 0x4C, 0x8D, 0x4C, 0x24, 0x50,
];
/// Verified `PED::SET_PED_INTO_VEHICLE(CPed* ped, const EntityRef16* veh_ref, i32 seat)`
/// (`0x144C03010`, wrapped by `0x144BF8EA0`, hash `0x61e3f9c208a4f29d`). `seat = -1` driver, `0` front passenger.
pub const RVA_SET_PED_INTO_VEHICLE: usize = 0x04C0_3010;
pub const ENTRY_SET_PED_INTO_VEHICLE: &[u8] =
    &[0x48, 0x83, 0xEC, 0x38, 0xC5, 0xF8, 0x10, 0x02, 0x48, 0x8D];
/// Verified `CVehicle::SetDoorLockState(veh_comp, lock_state, flag, skip_door_copy)` (`0x140FC5030`,
/// live-verified in `classic-mode`; NOT in `verify_entry_bytes` because `classic-mode` detours it
/// ahead of `intimacy` and passes `lock_state = 1` (`CARLOCK_UNLOCKED`) cleanly through to `orig`).
pub const RVA_SET_VEHICLE_LOCK_STATE: usize = 0x00FC_5030;

/// Verified Taxi & RydeMe (Uber) passenger-ride vehicle/ped setup natives disassembled directly
/// from `story000_script.rpf` (`d2601e252151e04b` `FUNC 0x3d4252`, `0x3d4892`, `0x4461b0`):
/// - `RVA_SET_VEH_LOCK_FLAG` (`0x0214_6120`, wrapper `0x4bf95f0`, hash `0xd9ccaff54577e7de`):
///   sets flag bit `44` (`0x2C`) on `CVehicleLockComponent` for passenger-ride entry.
/// - `RVA_SET_VEH_EXCLUSIVE_DRIVER` (`0x04A9_D860`, wrapper `0x4a931d0`, hash `0xc46b9c49394640ed`):
///   stores the driver pool handle in `veh_ext + 0xF30` (`SET_VEHICLE_EXCLUSIVE_DRIVER`).
/// - `RVA_SET_VEH_INDIVIDUAL_DOOR_LOCK` (`0x05E8_B5C0`, wrapper `0x4a93910`, hash `0x6a33bf09560e28ae`):
///   `SET_VEHICLE_INDIVIDUAL_DOORS_LOCKED(veh, door, lock)` (`0` driver, `1` front pass; `1` unlocked, `2` locked).
/// - `RVA_SET_PED_CONFIG_FLAG` (`0x0126_7310`, wrapper `0x4bd8670`, hash `0x40be3b9ce6ec01b3`):
///   `PED::SET_PED_CONFIG_FLAG(ped, flag, enabled)` (Taxi driver: `3/180/916/982/1032`, player: `539`).
/// - `RVA_SET_PED_REL_GROUP_HASH` (`0x0174_2A40`, wrapper `0x4bda5d0`, hash `0x7d62226d37f58b53`):
///   `PED::SET_PED_RELATIONSHIP_GROUP_HASH(ped, hash)` (Taxi driver group `0x52F3_C299`).
/// - `RVA_SET_PED_PASSENGER_OPT` (`0x0214_46D0`, wrapper `0x4bd8e60`, hash `0x1ea21dd31bb8ea95`):
///   player passenger-ride flag `(player, 3, 1, 1)` used in `d2601e252151e04b` `0x3d4dff`.
pub const RVA_SET_VEH_LOCK_FLAG: usize = 0x0214_6120;
pub const ENTRY_SET_VEH_LOCK_FLAG: &[u8] = &[
    0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x8B, 0x01, 0x48, 0x8B,
];
pub const RVA_SET_VEH_EXCLUSIVE_DRIVER: usize = 0x04A9_D860;
pub const ENTRY_SET_VEH_EXCLUSIVE_DRIVER: &[u8] = &[
    0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x41, 0x83, 0xF8, 0x01, 0x77,
];
pub const RVA_SET_VEH_INDIVIDUAL_DOOR_LOCK: usize = 0x05E8_B5C0;
pub const ENTRY_SET_VEH_INDIVIDUAL_DOOR_LOCK: &[u8] = &[
    0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x38, 0x48, 0x8B, 0x01, 0x48,
];
pub const RVA_SET_PED_PASSENGER_OPT: usize = 0x0214_46D0;
pub const ENTRY_SET_PED_PASSENGER_OPT: &[u8] = &[
    0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x8B, 0x01, 0x48, 0x8B,
];
/// Verified Taxi/RydeMe driver relationship group hash (`d2601e252151e04b` `0x3d429a` & `0x4463dd`).
pub const REL_GROUP_TAXI_DRIVER: u32 = 0x52F3_C299;

/// Verified native in-game `TASK_VEHICLE_*` driving & parking tasks (disassembled from `commands_task.cpp`
/// wrappers `0x1444C9250`, `0x1444C9390`, `0x1444C9C00`, `0x1444C9430`):
/// - `TASK_VEHICLE_DRIVE_TO_COORD` (Taxi/RydeMe: `0x05C3_A530` -> `0x05C3_A5D0`, wrapper `0x1444C9250`,
///   hash `0xEBCABA7C80DBE5F2`, `tid = 0xCD`; returns allocated `CTask*` != 0 on acceptance).
/// - `TASK_VEHICLE_DRIVE_TO_COORD_LONGRANGE` (`0x044D_A330`, wrapper `0x1444C9390`)
/// - `TASK_VEHICLE_PARK` (`0x044D_8670`, wrapper `0x1444C9C00`)
/// - `TASK_VEHICLE_DRIVE_WANDER` (`0x01B7_E0E0`, wrapper `0x1444C9430`)
pub const RVA_TASK_VEH_DRIVE_TO_COORD_TAXI: usize = 0x05C3_A530;
pub const ENTRY_TASK_VEH_DRIVE_TO_COORD_TAXI: &[u8] = &[
    0x48, 0x81, 0xEC, 0x98, 0x00, 0x00, 0x00, 0xC4, 0xC1, 0x78, 0x28, 0x10,
];
pub const RVA_TASK_VEH_DRIVE_TO_COORD: usize = 0x044D_A330;
pub const ENTRY_TASK_VEH_DRIVE_TO_COORD: &[u8] =
    &[0x48, 0x83, 0xEC, 0x78, 0xC4, 0xC1, 0x78, 0x28, 0x08, 0x4C];
pub const RVA_TASK_VEH_PARK: usize = 0x044D_8670;
pub const ENTRY_TASK_VEH_PARK: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81];
pub const RVA_TASK_VEH_WANDER: usize = 0x01B7_E0E0;
pub const ENTRY_TASK_VEH_WANDER: &[u8] =
    &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0xD0];
/// Taxi/RydeMe road-following driving flags verified in `d2601e252151e04b` (`0x3f2641` & `0x3f290d`).
pub const DRIVING_MODE_TAXI: i32 = 0x0010_4007;

/// Verified native in-game `STREAMING` Anim Dictionary & `TASK::TASK_SCRIPTED_ANIMATION` RVAs
/// (live-verified in `mod-burglary/src/rva.rs` on `game_scarlett_master.exe` 1.0.2.1).
pub const RVA_GET_CURRENT_SCRIPT_HANDLER: usize = 0x00A5_4D90;
pub const ENTRY_GET_CURRENT_SCRIPT_HANDLER: &[u8] =
    &[0x56, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x8D, 0x74, 0x24, 0x2C];
pub const RVA_DOES_ANIM_DICT_EXIST: usize = 0x0446_D550;
pub const ENTRY_DOES_ANIM_DICT_EXIST: &[u8] =
    &[0x56, 0x48, 0x83, 0xEC, 0x30, 0x85, 0xC9, 0x74, 0x5E, 0x48];
pub const RVA_REQUEST_ANIM_DICT: usize = 0x0446_BE10;
pub const ENTRY_REQUEST_ANIM_DICT: &[u8] =
    &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x68, 0x85, 0xC9, 0x0F, 0x84];
pub const RVA_HAS_ANIM_DICT_LOADED: usize = 0x0446_CCC0;
pub const ENTRY_HAS_ANIM_DICT_LOADED: &[u8] =
    &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x85, 0xC9, 0x0F, 0x84];
pub const RVA_REMOVE_ANIM_DICT: usize = 0x0446_C130;
pub const ENTRY_REMOVE_ANIM_DICT: &[u8] =
    &[0x56, 0x48, 0x83, 0xEC, 0x30, 0x85, 0xC9, 0x0F, 0x84, 0x8B];
pub const RVA_GET_ANIM_CLIP: usize = 0x0139_6220;
pub const ENTRY_GET_ANIM_CLIP: &[u8] =
    &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x40];
/// Verified `crClip::GetInitialTransform(Mat34V* out, crClip* clip, f32 phase, u8 include_mover)`
/// (`0x1408248E0`, called by `CTaskScriptedAnimation` at `0x144A3E256` when `AF_EXTRACT_INITIAL_OFFSET` is set).
pub const RVA_CLIP_GET_INITIAL_TRANSFORM: usize = 0x0082_48E0;
pub const ENTRY_CLIP_GET_INITIAL_TRANSFORM: &[u8] =
    &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0xC5, 0xF8, 0x29];
pub const RVA_TASK_SCRIPTED_ANIM: usize = 0x044F_2930;
pub const ENTRY_TASK_SCRIPTED_ANIM: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57];
pub const RVA_IS_ENTITY_PLAYING_ANIM: usize = 0x03C2_C2E0;
pub const ENTRY_IS_ENTITY_PLAYING_ANIM: &[u8] = &[
    0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40, 0x41, 0xF6, 0xC1, 0x01,
];

/// Verified `CTaskScriptedAnimation` `flags1` bits (`params.raw[0x38]` -> `[CTaskScriptedAnimation + 0x500]`,
/// verified directly from `0x144A3BFE6`, `0x144A3DFF1`, `0x144A3E574`, `0x144A3E66D` on 1.0.2.1):
pub const ANIM_FLAG_LOOPING: u64 = 1 << 0;
pub const ANIM_FLAG_NOT_INTERRUPTABLE: u64 = 1 << 3;
/// Enables kinematic physics override & per-frame ped push-out reset flags (`[ped_reset+0x220]` / `+0x234 |= 0x10000000`).
pub const ANIM_FLAG_OVERRIDE_PHYSICS: u64 = 1 << 8;
/// Extracts the clip's authored initial mover offset via `crClip::GetInitialTransform` (`0x0082_48E0`)
/// and composes it with `initial_pos` / `initial_rot` (`scene_origin * clip_initial_mover`).
pub const ANIM_FLAG_EXTRACT_INITIAL_OFFSET: u64 = 1 << 11;
/// Sets kinematic physics ped reset flag (`[ped_reset+0x237] |= 0x10`).
pub const ANIM_FLAG_USE_KINEMATIC_PHYSICS: u64 = 1 << 15;

/// Verified native bottom-center Mission Objectives (`uiObjectivesDataProvider`, live-proven in `mod-burglary`).
pub const RVA_OBJ_PROVIDER_PTR: usize = 0x09E2_4DE8;
pub const RVA_UIFEED_TYPE4_AUX_PTR: usize = 0x09E2_4DC8;
pub const RVA_OBJ_SET_STRING: usize = 0x0150_4870;
pub const ENTRY_OBJ_SET_STRING: &[u8] =
    &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x8D, 0x44, 0x24];
pub const RVA_OBJ_SHOW: usize = 0x0150_3450;
pub const ENTRY_OBJ_SHOW: &[u8] = &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89, 0xCE, 0x8A];
pub const RVA_OBJ_HIDE: usize = 0x0239_6E80;
pub const ENTRY_OBJ_HIDE: &[u8] = &[0x80, 0xB9, 0x35, 0x05, 0x00, 0x00, 0x01, 0x75, 0x1B, 0xC7];
pub const RVA_OBJ_SET_CACHED: usize = 0x0239_6E20;
pub const ENTRY_OBJ_SET_CACHED: &[u8] =
    &[0x56, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x89, 0xCE, 0x48, 0x8D];
pub const RVA_OBJ_CLEAR_CACHED: usize = 0x0239_6E60;
pub const ENTRY_OBJ_CLEAR_CACHED: &[u8] =
    &[0x80, 0xB9, 0x30, 0x03, 0x00, 0x00, 0x00, 0x74, 0x0F, 0x48];

/// Verified native in-game `CBlipManager` + `CGpsManager` (live-verified in `mod-burglary/src/rva.rs`).
pub const RVA_BLIP_GET_MGR: usize = 0x00C1_A840;
pub const ENTRY_BLIP_GET_MGR: &[u8] = &[0x48, 0x8B, 0x05, 0x89, 0x03, 0xD8, 0x08, 0xC3, 0xCC, 0xCC];
pub const RVA_BLIP_CREATE: usize = 0x00C1_C150;
pub const ENTRY_BLIP_CREATE: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x49];
pub const RVA_BLIP_DESTROY: usize = 0x001F_13D0;
pub const ENTRY_BLIP_DESTROY: &[u8] = &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x85, 0xD2, 0x74, 0x1D, 0x48];
pub const RVA_BLIP_FROM_HANDLE: usize = 0x0154_46D0;
pub const ENTRY_BLIP_FROM_HANDLE: &[u8] =
    &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x89, 0xCE, 0xE8, 0x64, 0x44];
pub const RVA_BLIP_SET_SPRITE: usize = 0x00C1_BA00;
pub const ENTRY_BLIP_SET_SPRITE: &[u8] =
    &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x85, 0xD2, 0x0F];
pub const RVA_BLIP_ADD_MODIFIER: usize = 0x00C1_BB10;
pub const ENTRY_BLIP_ADD_MODIFIER: &[u8] =
    &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x8A, 0x81, 0x4B, 0x01];
pub const RVA_BLIP_SET_NAME: usize = 0x00C1_B770;
pub const ENTRY_BLIP_SET_NAME: &[u8] =
    &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x8A, 0x81, 0x4B];
pub const RVA_BLIP_MAKE_STR: usize = 0x0375_E010;
pub const ENTRY_BLIP_MAKE_STR: &[u8] =
    &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x48];
pub const RVA_BLIP_FREE_STR: usize = 0x00C1_B950;
pub const ENTRY_BLIP_FREE_STR: &[u8] =
    &[0x56, 0x48, 0x83, 0xEC, 0x20, 0x31, 0xD2, 0x48, 0x89, 0xCE];
pub const RVA_BLIP_SET_COORDS: usize = 0x044E_F2D0;
pub const ENTRY_BLIP_SET_COORDS: &[u8] =
    &[0x56, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x89, 0xD6, 0xE8, 0xF3];
pub const RVA_GPS_SET_BLIP: usize = 0x022D_DFD0;
pub const ENTRY_GPS_SET_BLIP: &[u8] = &[0x89, 0x91, 0xBC, 0x04, 0x00, 0x00, 0x48, 0x8B, 0x89, 0xF0];
pub const RVA_MAP_SET_BLIP_ROUTE: usize = 0x02D1_EC70;
pub const ENTRY_MAP_SET_BLIP_ROUTE: &[u8] =
    &[0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0xD8, 0x00, 0x00];
pub const RVA_GPS_CLEAR_ROUTE: usize = 0x02A7_8F40;
pub const ENTRY_GPS_CLEAR_ROUTE: &[u8] =
    &[0xE9, 0x0B, 0x00, 0x00, 0x00, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC];
pub(super) const RVA_BLIP_COORD_SRC_VTABLE: usize = 0x066E_0090;
pub(super) const RVA_GPS_MGR_PTR: usize = 0x074F_C260;
pub(super) const RVA_GPS_ROUTE_MGR_PTR: usize = 0x07BC_7E88;
pub const GPS_ROUTE_COLOR_MISSION: u32 = 0x0490_DEB3;

/// Verified native in-game `CInventory` cash removal & HUD refresh RVAs (`game_scarlett_master.exe` 1.0.2.1,
/// cross-verified with `mod-burglary/src/rva.rs` and `0x142EC18F0` / `0x142ED7155` / `0x142FA05C7`).
pub const RVA_GET_LOCAL_INVENTORY: usize = 0x00D0_C870;
pub const ENTRY_GET_LOCAL_INVENTORY: &[u8] =
    &[0x48, 0x8B, 0x05, 0xC1, 0xA5, 0xE4, 0x09, 0x48, 0x85, 0xC0];
pub const RVA_GET_PED_INVENTORY: usize = 0x004D_D470;
pub const ENTRY_GET_PED_INVENTORY: &[u8] =
    &[0x48, 0x83, 0xEC, 0x28, 0xE8, 0x17, 0x00, 0x00, 0x00, 0x48];
pub const RVA_ITEM_DEF_DB_PTR: usize = 0x0ABB_75A0;
pub const RVA_ITEM_DEF_MGR_FIND: usize = 0x00B1_ED80;
pub const ENTRY_ITEM_DEF_MGR_FIND: &[u8] =
    &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x89, 0xD6, 0x48, 0x89];
pub const RVA_GET_CURRENCY_BALANCE: usize = 0x00B1_EF00;
pub const ENTRY_GET_CURRENCY_BALANCE: &[u8] =
    &[0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xA0, 0x00, 0x00, 0x00];
pub const RVA_GET_TOTAL_CASH: usize = 0x00B7_CA30;
pub const ENTRY_GET_TOTAL_CASH: &[u8] =
    &[0x48, 0x83, 0xEC, 0x28, 0x48, 0x8B, 0x05, 0xFD, 0xA3, 0xFD];
pub const RVA_IS_SP_CURRENCY_INV: usize = 0x00B7_CB20;
pub const ENTRY_IS_SP_CURRENCY_INV: &[u8] =
    &[0x48, 0x83, 0xEC, 0x28, 0x48, 0x8B, 0x01, 0xFF, 0x50, 0x08];
pub const RVA_HUD_REFRESH_ALL_CASH: usize = 0x05B7_6B10;
pub const ENTRY_HUD_REFRESH_ALL_CASH: &[u8] =
    &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40, 0xE8, 0xF4, 0x5D];
pub const RVA_HUD_SYNC_CASH: usize = 0x05A8_20C0;
pub const ENTRY_HUD_SYNC_CASH: &[u8] =
    &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0xBA, 0x83, 0x70, 0x40];
/// `CInventory::RemoveItemAutoResolve(inv, out_op_id, item_hash, qty, container_filter, reason_hash, flag_ptr, extra_u32)`.
pub const RVA_INV_REMOVE_ITEM_AUTO: usize = 0x02EC_18F0;
pub const ENTRY_INV_REMOVE_ITEM_AUTO: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57];
/// `CInventory::AddItemAutoResolve(inv, out_op_id, item_hash, qty, reason_hash, flag_ptr)` (`0x142EC47E0`,
/// live-verified in `mod-burglary` to credit persisted spendable Green Wallet cash `0x96F2_DE61`).
pub const RVA_INV_ADD_ITEM_AUTO: usize = 0x02EC_47E0;
pub const ENTRY_INV_ADD_ITEM_AUTO: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57];

pub const HASH_CURRENCY_CAT: u32 = 0x7C40_7083;
pub const HASH_SP_CASH_96F2: u32 = 0x96F2_DE61;
pub const INV_REMOVE_CONTAINER_FILTER: u32 = 0xA121_2100;
pub const INV_REMOVE_REASON_SPEND: u32 = 0x518E_5C1C;
pub const INV_GRANT_REASON_DEFAULT: u32 = 0xBC94_03C8;

// --- Verified globals ---
pub const RVA_PLAYER_PED: usize = 0x0AB5_6E38;
pub const RVA_PED_POOL: usize = 0x0ABB_6918;
/// `CVehiclePool` (`0x14ABBE8C8`, verified at `0x141D32DE9` & `0x140008C36`, `[veh + 0x30] == 2`,
/// same `fwBasePool` layout as `RVA_PED_POOL`).
pub const RVA_VEHICLE_POOL: usize = 0x0ABB_E8C8;
/// `CVehicle::GetNumSeats(CVehicle*) -> u32` (`0x1450E1770`, verified from `TASK_ENTER_VEHICLE`
/// `0x144BFD0F0` -> `0x141CA78DF` -> `0x1450E1770`, reads `[CVehicleModelInfo + 0x83C]`).
pub const RVA_VEH_GET_NUM_SEATS: usize = 0x050E_1770;
pub const ENTRY_VEH_GET_NUM_SEATS: &[u8] =
    &[0x48, 0x83, 0xEC, 0x28, 0xE8, 0x37, 0x4B, 0xCD, 0xFF, 0x48];
/// `GetSeatManager(veh_entity_id: u32) -> usize` (`0x144EB3780`) + `GetPedInSeat(seat_mgr + 0x40, seat + 1) -> CPed*`
/// (`0x144DB6390`), verified directly inside `VEHICLE::GET_PED_IN_VEHICLE_SEAT` (`0x144AAE900`).
pub const RVA_GET_SEAT_MANAGER: usize = 0x04EB_3780;
pub const ENTRY_GET_SEAT_MANAGER: &[u8] = &[
    0xB8, 0x11, 0x05, 0x00, 0x00, 0x48, 0x8D, 0x15, 0x24, 0xBC, 0xD0, 0x05,
];
pub const RVA_GET_PED_IN_SEAT: usize = 0x04DB_6390;
pub const ENTRY_GET_PED_IN_SEAT: &[u8] = &[
    0x83, 0xFA, 0x0F, 0x77, 0x5F, 0x89, 0xD0, 0x8B, 0x54, 0x81, 0x44, 0x48,
];
/// `CObjectPool` (`0x14ABBE2E8`, verified at `0x145AD8EC0`: `joaat("Object") == 0x39958261`, stride `0x110`,
/// `[obj + 0x30] == 4`, same `fwBasePool` layout as `RVA_PED_POOL`).
pub const RVA_OBJECT_POOL: usize = 0x0ABB_E2E8;
/// `CBuildingPool` (`0x14A9EC938`, verified at `0x145AD8E40`: `joaat("Building") == 0x5411E15C`, stride `0xE0`,
/// `[bldg + 0x30] == 1` via `0x145AD7BE0` -> `RVA_ENTITY_KIND_POOL_TABLE + 1*8`, same `fwBasePool` layout).
pub const RVA_BUILDING_POOL: usize = 0x0A9E_C938;
pub const RVA_COMP_MUL: usize = 0x0ABB_EECC;
pub const RVA_COMP_TABLE: usize = 0x0ABB_EED8;
pub const RVA_COMP_POOL: usize = 0x0ABB_EEE8;

// Model map globals (verified in `swap/wears.rs`)
pub(super) const RVA_MAP_COUNT: usize = 0x076D_5CD4;
pub(super) const RVA_MAP_BUCKETS: usize = 0x076D_5CD8;
pub(super) const RVA_IN_USE: usize = 0x076D_5CC0;
pub(super) const RVA_RECORDS: usize = 0x076D_5C98;
pub(super) const RVA_STRIDE: usize = 0x076D_5CA0;
pub(super) const BUCKET_STRIDE: usize = 0x58;
pub(super) const NO_MODEL: u32 = 0x003F_FFFF;

/// Verified 64-bit `mm3_64` model keys (`MANDY-MOD-PLAN.md`, `wardrobe.rs`, `swap/wears.rs`).
pub const MANDY_MODEL_KEY: u64 = 0x9546_0BFD_B390_7738;
pub const VICKI_MODEL_KEY: u64 = 0x6307_3D1E_E4A0_783A;
pub const JASON_MODEL_KEY: u64 = 0xFBF1_DAE4_1545_B75D;
pub const LUCIA_MODEL_KEY: u64 = 0x6B13_B6B4_3F95_9856;
/// Dancer ped model (`packs.rpf@3a60010`, proven in `swap/wears.rs:679`) that defines Mandy's exact
/// skin-tone-matched female genitals `0x1ee1_efb2` (parent `0x7f6c_d8ad` -> `bodygenitalsgen_fr1_008`,
/// lower diffuse `0x02c1b0930d8c1f3f`, byte-for-byte identical to Mandy's own `bodylowers` `0x2d33_8191`).
pub const MANDY_TONE_MODEL_KEY: u64 = 0x60C2_ED33_168C_A0AB;
/// Universal `fr1` nude pack (`packs.rpf@123e010`, `joaat=0x90e5d421`): defines ALL 4 shared `fr1`
/// nipple tones (`0x768f20fb`, `0x1e0360b1`, `0xc13281a0`, `0x42d6759a`) + exact diffuse-matched
/// `FEM_GENITALS` for Light Caucasian (`0x1ee1efb2`), Deep Brown (`0xcda1a082`), Olive/Latina
/// (`0x2b55a578`), and Fair/Asian (`0xf4e0c036`).
pub const ALL_TONES_NUDE_MODEL_KEY: u64 = 0x0C33_6006_DF26_28F4;
/// Vicki-tone nude pack (`packs.rpf@42a1010`, `joaat=0x0fa8550e`): defines Vicki's exact tanned
/// `FEM_GENITALS` (`0x0d0f4c0d`, live-verified in `wardrobe-genitals`).
pub const VICKI_GENITALS_MODEL_KEY: u64 = 0x701B_45EC_E9EE_F895;
/// Named `mr1` male genital source packs verified against `packs.rpf` (`SLOT_MALE_GENITALS = 0x2A7A_13A4`,
/// shared template `0xDC0F_0754` -> `bodygenitalsgen_mr1_000_regular_ws00_full`):
/// - Caucasian / Light-Tan (`0xF0B4_20A0`, `Base`): `cs_naked_john` (`@3947010`)
/// - Deep Brown / Black (`0x557E_EA34`, `Base`): `cs_boobie_ike` (`@3231010`)
/// - Olive / Latino / Middle Eastern (`0x1D30_F999`, `Base`): `cs_omar_dawoud` (`@39b3010`)
/// - Fair / Pale / Asian (`0x0E67_5C06`, `Base`): `cs_bert` (`@31e0010`)
pub const MALE_GEN_CAU_MODEL_KEY: u64 = 0x2A48_446C_69F9_D5FA;
pub const MALE_GEN_BLK_MODEL_KEY: u64 = 0x1AC3_3233_2A7E_7C3F;
pub const MALE_GEN_TAN_MODEL_KEY: u64 = 0x8137_9303_F4EC_ADD1;
pub const MALE_GEN_FAIR_MODEL_KEY: u64 = 0x2B7C_732F_AAC1_D224;
/// Where a model record keeps the hash its outfits are filed under (`swap/wears.rs`).
pub(super) const RECORD_WARDROBE_OFF: usize = 0x21C;

/// Verified entity offsets.
pub const ENT_MODEL_INFO_OFF: usize = 0x20;
pub const ENT_KIND_OFF: usize = 0x30;
/// `CEntity` flags word (`bit 0 = IS_VISIBLE`, verified in `CEntity::SetIsVisibleForModule` `0x140B19CC0`).
pub const ENT_FLAGS_OFF: usize = 0x34;
pub const ENT_RIGHT_OFF: usize = 0x40;
pub const ENT_FWD_OFF: usize = 0x50;
pub const ENT_UP_OFF: usize = 0x60;
pub const ENT_POS_OFF: usize = 0x70;
pub const ENT_HANDLE_OFF: usize = 0x9C;

/// Verified `CBaseModelInfo` (`fwArchetype`) offsets (`game_scarlett_master.exe` 1.0.2.1):
/// - `+0x30`: `m_bbMin` (`Vec4`, verified at `0x1413CE784` & `0x14053D6BC`).
/// - `+0x40`: `m_bbMax` (`Vec4`, verified at `0x1413CE789` & `0x14053D6C9`; `0x1413CE7C0` computes half-extents).
/// - `+0x60`: `m_key64` (64-bit `mm3_64` archetype hash, verified at `0x145247B4A`).
pub const MI_BB_MIN_OFF: usize = 0x30;
pub const MI_BB_MAX_OFF: usize = 0x40;
pub const MI_KEY64_OFF: usize = 0x60;
/// Verified `CPedModelInfo` species & gender offsets (`0x1433AB070`, `0x1427BCD34`, `0x144EAD9E0`):
/// - `+0x264`: `u32` species hash (`0` or `0xF6A7_0676 = joaat32("species_human")` for humans).
/// - `+0x294`: `u8` archetype flags (`bit 2 = 0x04` set => `"male"`, clear => `"female"`).
/// Per-instance override on `GetReqInfo(handle)` (`0x141D25A40`, `0x140F21D7A`):
/// - `+0x2B`: `u8` instance flags (`bit 3 = 0x08` set => `"male"`, clear => `"female"`).
pub const MI_SPECIES_OFF: usize = 0x264;
pub const MI_GENDER_FLAGS_OFF: usize = 0x294;
pub const REQ_INFO_GENDER_FLAGS_OFF: usize = 0x2B;
pub const PED_SPECIES_HUMAN: u32 = 0xF6A7_0676;

pub const RVA_PAD_UPDATE_SLOT: usize = 0x065F_1CD0;
pub const RVA_PAD_APPLY: usize = 0x00C1_6250;
pub const RVA_PAD_APPLY_SLOT: usize = 0x065F_1CF0;
/// `ioPad::m_isConnected` (`u8`), written every frame by `ioPad::SetConnected` (`0x141BCF170`)
/// and checked at `0x1407A464C` (`cmp byte ptr [rsi + 0x45C], 1`); `+0x28` is skipped if
/// `[0x149AB1CD8]` callback is NULL.
pub const PAD_CONNECTED_OFF: usize = 0x045C;
pub const PAD_LEFT_TRIGGER_OFF: usize = 0x48;
pub const PAD_RIGHT_TRIGGER_OFF: usize = 0x4C;
pub const PAD_LEFT_STICK_X_OFF: usize = 0x498;
pub const PAD_LEFT_STICK_Y_OFF: usize = 0x49C;
pub const PAD_RIGHT_STICK_X_OFF: usize = 0x4A0;
pub const PAD_RIGHT_STICK_Y_OFF: usize = 0x4A4;
pub const PAD_BUTTONS_OFF: usize = 0x4A8;
/// `ioPad::m_curButtons` (`u32`), copied from `[pad + 0x4A8]` at `0x1407A4655` and read by `ioPadGameInput::GetBtn` (`0x1451A4683`).
pub const PAD_CUR_BUTTONS_OFF: usize = 0x30;

/// Verified in-image `.rdata` `ioEffect` vtables whose `vtable[1]` returns the effect kind (`2`, `3`, `5`, `8`).
pub const RVA_EFFECT_VTBL_OFF: usize = 0x065F_0AD0;
pub const RVA_EFFECT_VTBL_FEEDBACK: usize = 0x065F_0AF0;
pub const RVA_EFFECT_VTBL_VIBRATION: usize = 0x065F_0B30;
pub const RVA_EFFECT_VTBL_SLOPE: usize = 0x065F_0B90;
