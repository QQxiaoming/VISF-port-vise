//! Scene finisher, authored climax clip selection and after-scene recovery.
//!
//! Follows the flow of Kino141/VISF's `finisher.rs` + `getup.rs` + `limp.rs`, ported into the
//! VISE-only plugin framework:
//!
//! 1. Pressing *End Scene* starts a finisher instead of cutting the scene off: build-up ->
//!    `shake_count` shakes -> climax -> recovery. Pressing *End Scene* again skips to the end.
//! 2. At the climax beat, if the current stage has a matched one-shot clip in `assets/climax/`
//!    (`<pack>__<stage>`), `lib.rs` plays it via `skeleton::set_stage` and restores the looping
//!    stage once the clip reaches its last frame. Stages without a matched clip keep the loop.
//! 3. When the finisher completes, the scene ends and after-scene limp (`TASK_KNOCKED_OUT`) is
//!    queued for the actors (skipped in constrained car scenes).
//!
//! The OCum D3D12 particle/decal visual from upstream is intentionally not ported: this plugin
//! does not hook the game's render pipeline.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};

use super::audio;
use super::pack::{AnimPack, ContactMode, OralRole, Stage};
use crate::runtime::rva::{self, EntityRef16};

/// Master toggle for finishers (Mod Settings > Finisher).
static FINISHERS: AtomicBool = AtomicBool::new(true);

pub fn enabled() -> bool {
    FINISHERS.load(Ordering::Relaxed)
}

pub fn set_enabled(on: bool) {
    FINISHERS.store(on, Ordering::Relaxed);
}

/// Finisher timeline, matching upstream `extra_switches.rs` defaults.
#[derive(Clone, Copy, Debug)]
pub struct Tuning {
    pub build_ms: u64,
    pub build_extra_speed: f32,
    pub shake_count: u32,
    pub shake_ms: u64,
    pub shake_pause_ms: u64,
    pub climax_speed: f32,
    pub recovery_ms: u64,
    pub crawl_speed: f32,
    pub recovery_ease: f32,
    pub partner_yell_delay_ms: u64,
    pub male_breath_ms: u64,
    pub female_breath_ms: u64,
    pub female_disgusted_chance: f32,
    pub woman_limp_ms: u64,
    pub man_limp_ms: u64,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            build_ms: 2_500,
            build_extra_speed: 0.6,
            shake_count: 3,
            shake_ms: 450,
            shake_pause_ms: 400,
            climax_speed: 0.35,
            recovery_ms: 5_800,
            crawl_speed: 0.03,
            recovery_ease: 2.5,
            partner_yell_delay_ms: 350,
            male_breath_ms: 1_800,
            female_breath_ms: 3_600,
            female_disgusted_chance: 0.3,
            woman_limp_ms: 3_000,
            man_limp_ms: 0,
        }
    }
}

impl Tuning {
    pub fn shakes_total_ms(&self) -> u64 {
        u64::from(self.shake_count) * (self.shake_ms + self.shake_pause_ms)
    }

    pub fn finisher_total_ms(&self) -> u64 {
        self.build_ms + self.shakes_total_ms() + self.recovery_ms
    }
}

/// Which way the partner's climax response goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Happy,
    Disgusted,
}

impl Tone {
    pub fn pick(seed: u64, disgusted_chance: f32) -> Self {
        let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        let roll = (z >> 40) as f32 / (1u64 << 24) as f32;
        if roll < disgusted_chance {
            Self::Disgusted
        } else {
            Self::Happy
        }
    }
}

/// Playback state of the one-shot authored climax clip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipState {
    None,
    Wanted,
    Playing,
    Done(u64),
}

/// The authored climax clip plays at its own pace.
pub const CLIP_SPEED: f32 = 1.0;

#[derive(Clone, Copy, Debug)]
struct Run {
    started_ms: u64,
    base_speed: f32,
    actor0: usize,
    actor1: usize,
    tune: Tuning,
    tone: Tone,
    shakes_voiced: u32,
    male_yelled: bool,
    female_yelled: bool,
    female_toned: bool,
    male_breathed: bool,
    female_breathed: bool,
    clip: ClipState,
}

static RUN: Mutex<Option<Run>> = Mutex::new(None);
static RUNNING: AtomicBool = AtomicBool::new(false);
static CLIMAX_PACK: OnceLock<Mutex<Option<AnimPack>>> = OnceLock::new();

/// Loads `assets/climax/pack.json` lazily (the 153 authored one-shot finish clips).
fn climax_pack() -> &'static Mutex<Option<AnimPack>> {
    CLIMAX_PACK.get_or_init(|| {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/climax");
        let pack = super::pack::load_pack_dir(&dir)
            .map_err(|e| {
                tracing::warn!("intimacy[finisher]: climax library unavailable: {e}");
            })
            .ok();
        if let Some(p) = &pack {
            tracing::info!(
                "intimacy[finisher]: loaded {} authored climax clips",
                p.stages.len()
            );
        }
        Mutex::new(pack)
    })
}

/// Runs `f` with the loaded climax library, if available.
pub fn with_climax_pack<R>(f: impl FnOnce(&AnimPack) -> R) -> Option<R> {
    let guard = climax_pack().lock().ok()?;
    guard.as_ref().map(f)
}

/// Published finish clips target the two-person M/F rig at the original root offsets.
/// Keep new casts (trios / female pairs) on their own loop.
pub fn uses_paired_finish(stage: &Stage) -> bool {
    !stage.baked_alignment && stage.clip.actors.len() == 2
}

/// Legacy position-matched fallback when a stage has no exact `<pack>__<stage>` clip.
/// Mirrors upstream `climax::select_climax_clip_id`.
pub fn select_climax_clip_id(
    anchor_filter: Option<&str>,
    contact_mode: ContactMode,
    oral_role: OralRole,
    stage_id: &str,
    stage_label: &str,
) -> Option<&'static str> {
    if matches!(anchor_filter, Some("car_front") | Some("car_rear")) {
        return None;
    }
    let low = format!("{stage_id} {stage_label}").to_ascii_lowercase();
    let is_facefuck =
        low.contains("deepthroat") || low.contains("facefuck") || low.contains("face_fuck");
    let is_oral = oral_role.female_gives_oral()
        || (contact_mode == ContactMode::Oral && oral_role != OralRole::MaleToFemale)
        || low.contains("blowjob")
        || low.contains("oral");
    let is_boobjob = low.contains("boobjob") || low.contains("titjob") || low.contains("titty");
    let is_anal = contact_mode == ContactMode::Anal || low.contains("anal");
    let is_cowgirl = low.contains("cowgirl")
        || low.contains("ride")
        || low.contains("riding")
        || low.contains("lap")
        || low.contains("squat");
    let is_doggy = low.contains("doggy")
        || low.contains("behind")
        || low.contains("bent")
        || low.contains("rear")
        || low.contains("prone")
        || low.contains("kneel")
        || low.contains("wheelbarrow");
    let is_legup = low.contains("leg_up")
        || low.contains("leg up")
        || low.contains("legup")
        || low.contains("carry");
    let is_standing = low.contains("stand") || low.contains("wall");

    match anchor_filter {
        Some("wall") => Some(if is_facefuck {
            "wall_facefuck_climax"
        } else if is_oral {
            "wall_blowjob_climax"
        } else if is_anal {
            "wall_anal_climax"
        } else if is_legup {
            "wall_legup_climax"
        } else if low.contains("kneel") {
            "wall_kneeling_climax"
        } else {
            "wall_behind_climax"
        }),
        Some("table") => Some(if is_facefuck {
            "table_facefuck_climax"
        } else if is_oral {
            "table_blowjob_climax"
        } else if is_anal {
            "table_anal_climax"
        } else if is_legup {
            "table_legup_climax"
        } else if is_doggy {
            "table_behind_climax"
        } else {
            "table_missionary_climax"
        }),
        Some("chair") | Some("couch") => Some(if is_facefuck {
            "chair_facefuck_climax"
        } else if is_oral {
            "chair_blowjob_climax"
        } else if is_anal {
            "chair_anal_climax"
        } else if is_cowgirl {
            "chair_cowgirl_climax"
        } else if is_doggy {
            "chair_doggy_climax"
        } else {
            "chair_missionary_climax"
        }),
        _ => Some(if is_boobjob {
            if is_standing || low.contains("kneel") {
                "bed_stand_boobjob_climax"
            } else {
                "bed_boobjob_climax"
            }
        } else if is_facefuck {
            "bed_facefuck_climax"
        } else if is_oral {
            "bed_blowjob_climax"
        } else if is_anal {
            "bed_anal_climax"
        } else if is_doggy {
            if is_standing {
                "bed_behind_climax"
            } else {
                "bed_doggy_climax"
            }
        } else {
            "bed_missionary_climax"
        }),
    }
}

fn peak_speed(t: &Tuning, base: f32) -> f32 {
    (base.max(1.0) + t.build_extra_speed).max(base)
}

fn climax_at(t: &Tuning) -> u64 {
    t.build_ms + t.shakes_total_ms()
}

fn speed_at(t: &Tuning, elapsed_ms: u64, base: f32) -> f32 {
    if elapsed_ms < t.build_ms {
        let x = elapsed_ms as f32 / t.build_ms as f32;
        return base + (peak_speed(t, base) - base) * x * x;
    }
    let climax = climax_at(t);
    if elapsed_ms < climax {
        return t.climax_speed;
    }
    if t.recovery_ms == 0 {
        return t.crawl_speed;
    }
    let x = ((elapsed_ms - climax) as f32 / t.recovery_ms as f32).min(1.0);
    t.crawl_speed + (t.climax_speed - t.crawl_speed) * (1.0 - x).powf(t.recovery_ease)
}

fn speed_with_clip(t: &Tuning, elapsed_ms: u64, base: f32, clip: ClipState, now_ms: u64) -> f32 {
    match clip {
        ClipState::Playing => CLIP_SPEED,
        ClipState::Done(at) => speed_at(t, climax_at(t) + now_ms.saturating_sub(at), base),
        ClipState::None | ClipState::Wanted => speed_at(t, elapsed_ms, base),
    }
}

fn finished(t: &Tuning, elapsed_ms: u64, clip: ClipState, now_ms: u64) -> bool {
    match clip {
        ClipState::Playing => false,
        ClipState::Done(at) => now_ms.saturating_sub(at) >= t.recovery_ms,
        ClipState::None | ClipState::Wanted => elapsed_ms >= t.finisher_total_ms(),
    }
}

/// Starts the finisher for the running scene; returns `false` when disabled or already running.
pub fn begin(now_ms: u64, actor0: usize, actor1: usize, base_speed: f32) -> bool {
    begin_with(now_ms, actor0, actor1, base_speed, Tuning::default())
}

fn begin_with(now_ms: u64, actor0: usize, actor1: usize, base_speed: f32, tune: Tuning) -> bool {
    if !enabled() || actor0 == 0 || actor1 == 0 {
        return false;
    }
    let Ok(mut run) = RUN.lock() else {
        return false;
    };
    if run.is_some() {
        return false;
    }
    let tone = Tone::pick(
        now_ms ^ (actor0 as u64).rotate_left(21) ^ actor1 as u64,
        tune.female_disgusted_chance,
    );
    *run = Some(Run {
        started_ms: now_ms,
        base_speed,
        actor0,
        actor1,
        tune,
        tone,
        shakes_voiced: 0,
        male_yelled: false,
        female_yelled: false,
        female_toned: false,
        male_breathed: false,
        female_breathed: false,
        clip: ClipState::None,
    });
    RUNNING.store(true, Ordering::Release);
    tracing::info!(
        "intimacy[finisher]: started (base speed {base_speed:.2}x, {} shakes, {} ms, tone {:?})",
        tune.shake_count,
        tune.finisher_total_ms(),
        tone
    );
    true
}

pub fn is_running() -> bool {
    RUNNING.load(Ordering::Acquire)
}

pub fn cancel() {
    if let Ok(mut run) = RUN.lock() {
        *run = None;
    }
    RUNNING.store(false, Ordering::Release);
}

pub fn speed_override(now_ms: u64) -> Option<f32> {
    if !is_running() {
        return None;
    }
    let run = (*RUN.lock().ok()?)?;
    Some(speed_with_clip(
        &run.tune,
        now_ms.saturating_sub(run.started_ms),
        run.base_speed,
        run.clip,
        now_ms,
    ))
}

pub fn clip_state() -> ClipState {
    RUN.lock()
        .ok()
        .and_then(|g| g.map(|r| r.clip))
        .unwrap_or(ClipState::None)
}

pub fn take_clip_request() -> bool {
    let Ok(mut g) = RUN.lock() else {
        return false;
    };
    match g.as_mut() {
        Some(r) if r.clip == ClipState::Wanted => {
            r.clip = ClipState::None;
            true
        }
        _ => false,
    }
}

pub fn clip_started() {
    if let Ok(mut g) = RUN.lock()
        && let Some(r) = g.as_mut()
    {
        r.clip = ClipState::Playing;
        tracing::info!("intimacy[finisher]: climax clip playing");
    }
}

pub fn clip_done(now_ms: u64) {
    if let Ok(mut g) = RUN.lock()
        && let Some(r) = g.as_mut()
        && r.clip == ClipState::Playing
    {
        r.clip = ClipState::Done(now_ms);
        tracing::info!(
            "intimacy[finisher]: climax clip done, recovery {} ms",
            r.tune.recovery_ms
        );
    }
}

fn say(ped: usize, contexts: &'static [u32]) {
    audio::request_ambient_speech(ped, contexts);
}

const SHAKE_GRUNT: &[u32] = &[audio::CTX_PAIN_LOW, audio::CTX_SIGH_LOW];
const FINISH_YELL: &[u32] = &[audio::CTX_SCREAM_PANIC, audio::CTX_PAIN_MEDIUM];
const ANSWER_HAPPY: &[u32] = &[audio::CTX_LAUGH_INTIMATE, audio::CTX_SIGH_HIGH];
const ANSWER_HAPPY_FOLLOW: &[u32] = &[audio::CTX_SIGH_LOW, audio::CTX_LAUGH_INTIMATE];
const ANSWER_DISGUSTED: &[u32] = &[audio::CTX_GENERIC_CURSE_HIGH, audio::CTX_GET_LOST];
const ANSWER_DISGUSTED_FOLLOW: &[u32] = &[audio::CTX_GENERIC_CURSE_HIGH];
const BREATH: &[u32] = &[audio::CTX_SIGH_LOW, audio::CTX_SIGH_HIGH];

/// Advances the finisher: fires shake grunts, climax yells and recovery breaths, and returns
/// `true` once it has finished (the caller then ends the scene). `skip` jumps straight to the end.
pub fn tick(now_ms: u64, skip: bool) -> bool {
    if !is_running() {
        return false;
    }
    let Ok(mut guard) = RUN.lock() else {
        return false;
    };
    let Some(run) = guard.as_mut() else {
        return false;
    };
    let t = run.tune;
    let total = t.finisher_total_ms();
    let elapsed = if skip {
        total
    } else {
        now_ms.saturating_sub(run.started_ms)
    };
    let climax = climax_at(&t);

    if !skip {
        let cycle = (t.shake_ms + t.shake_pause_ms).max(1);
        while run.shakes_voiced < t.shake_count
            && elapsed >= t.build_ms + u64::from(run.shakes_voiced) * cycle
        {
            run.shakes_voiced += 1;
            say(run.actor0, SHAKE_GRUNT);
        }
    }
    if !run.male_yelled && elapsed >= climax {
        run.male_yelled = true;
        say(run.actor0, FINISH_YELL);
        if !skip {
            run.clip = ClipState::Wanted;
        }
        tracing::info!(
            "intimacy[finisher]: climax (actor0={:#x}, tone {:?})",
            run.actor0,
            run.tone
        );
    }
    let partner_yell = match run.tone {
        Tone::Happy => ANSWER_HAPPY,
        Tone::Disgusted => ANSWER_DISGUSTED,
    };
    let partner_follow = match run.tone {
        Tone::Happy => ANSWER_HAPPY_FOLLOW,
        Tone::Disgusted => ANSWER_DISGUSTED_FOLLOW,
    };
    if !run.female_yelled && elapsed >= climax + t.partner_yell_delay_ms {
        run.female_yelled = true;
        say(run.actor1, partner_yell);
    }
    if !skip && !run.female_toned && elapsed >= climax + t.partner_yell_delay_ms + 900 {
        run.female_toned = true;
        say(run.actor1, partner_follow);
    }
    if !skip && !run.male_breathed && elapsed >= climax + t.male_breath_ms {
        run.male_breathed = true;
        say(run.actor0, BREATH);
    }
    if !skip && !run.female_breathed && elapsed >= climax + t.female_breath_ms {
        run.female_breathed = true;
        say(run.actor1, BREATH);
    }
    if skip || finished(&t, elapsed, run.clip, now_ms) {
        *guard = None;
        RUNNING.store(false, Ordering::Release);
        tracing::info!(
            "intimacy[finisher]: done{}",
            if skip { " (skipped)" } else { "" }
        );
        return true;
    }
    false
}

// ---------------------------------------------------------------------------------------------
// After-scene limp (`TASK_KNOCKED_OUT`), replacing the old get-up clip.

/// `(wrapper RVA, offset of embedded native ID, ID)` from BBCVIHook's `index.inc` (1.0.2.1).
type Native = (usize, usize, u64);
const TASK_KNOCKED_OUT: Native = (0x044C_7010, 81, 0xF5B6_A5D7_06FB_D80F);
const KNOCKED_OUT_SET_DURATION: Native = (0x044C_6FB0, 73, 0x1E90_8484_004A_DF5C);
const SET_PED_CAN_RAGDOLL: Native = (0x04BD_83B0, 103, 0xA95A_B1D5_4ED7_C88F);
const REMOVE_KNOCKED_OUT_STATE: Native = (0x04BD_3F60, 70, 0x604D_19A4_CFF2_2B27);
const IS_PED_RAGDOLL: Native = (0x04BD_1410, 80, 0xA7E3_A4AA_B81B_1688);
const ALL: [(&str, Native); 5] = [
    ("TASK_KNOCKED_OUT", TASK_KNOCKED_OUT),
    ("_TASK_KNOCKED_OUT_SET_DURATION", KNOCKED_OUT_SET_DURATION),
    ("SET_PED_CAN_RAGDOLL", SET_PED_CAN_RAGDOLL),
    ("_REMOVE_KNOCKED_OUT_STATE", REMOVE_KNOCKED_OUT_STATE),
    ("IS_PED_RAGDOLL", IS_PED_RAGDOLL),
];

const START_DELAY_MS: u64 = 450;
const STAND_UP_MS: u64 = 2_500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LimpStep {
    Start,
    End,
    Check,
}

#[derive(Clone, Copy, Debug)]
struct LimpReq {
    ped: usize,
    who: &'static str,
    length_ms: u64,
    at_ms: u64,
    step: LimpStep,
}

static LIMP_QUEUE: Mutex<Vec<LimpReq>> = Mutex::new(Vec::new());
static LIMP_PENDING: AtomicBool = AtomicBool::new(false);
/// 0 = unchecked, 1 = verified, 2 = another game build.
static LIMP_CHECKED: AtomicU8 = AtomicU8::new(0);

#[repr(C, align(32))]
struct Slots([u64; 64]);

#[repr(C, align(32))]
struct Context {
    args: *mut u64,
    result: *mut u64,
    count: i32,
    reserved: [u32; 59],
}

/// Calls a verified native wrapper (64-bit slots). `u64::MAX` = result not written.
///
/// # Safety
/// Script thread with `RVA_NATIVES_LOCK` held and `n` checked by `verify_limp_natives`.
unsafe fn call(n: Native, args: &[u64]) -> u64 {
    let mut a = Slots([0; 64]);
    a.0[..args.len()].copy_from_slice(args);
    let mut r = Slots([0; 64]);
    r.0[0] = u64::MAX;
    let mut ctx = Context {
        args: a.0.as_mut_ptr(),
        result: r.0.as_mut_ptr(),
        count: args.len() as i32,
        reserved: [0; 59],
    };
    let f: unsafe extern "system" fn(*mut Context) =
        unsafe { std::mem::transmute(rva::base() + n.0) };
    unsafe { f(&mut ctx) };
    r.0[0]
}

unsafe fn is_ragdoll(id: EntityRef16) -> Option<bool> {
    let w = unsafe { call(IS_PED_RAGDOLL, &[id.0[0], id.0[1]]) };
    (w != u64::MAX).then_some(w & 0xFF != 0)
}

fn verify_limp_natives() -> bool {
    let b = rva::base();
    b != 0
        && ALL.iter().all(|(name, (at, off, id))| {
            let got = unsafe { rva::rd::<u64>(b + at + off) };
            let ok = got == Some(*id);
            if !ok {
                tracing::warn!(
                    "intimacy[finisher]: {name} not found at {at:#x}+{off} (read {got:?}): another game build, nobody goes limp"
                );
            }
            ok
        })
}

unsafe fn ref_of(ped: usize) -> Option<EntityRef16> {
    let convert: unsafe extern "system" fn(usize, *mut EntityRef16, u32) =
        unsafe { std::mem::transmute(rva::base() + rva::RVA_ENTITY_TO_REF16) };
    let mut id = EntityRef16::default();
    unsafe { convert(ped, &mut id, 0) };
    (id.0[0] != 0 || id.0[1] != 0).then_some(id)
}

/// `0` when `ped` is Jason or Lucia (the player characters never go limp), else `length_ms`.
fn skip_limp_for_protagonist(ped: usize, who: &str, length_ms: u64) -> u64 {
    resolve_limp_length(ped, who, length_ms, |p| {
        rva::is_jason_ped(p) || rva::is_lucia_ped(p)
    })
}

fn resolve_limp_length(
    ped: usize,
    who: &str,
    length_ms: u64,
    is_protagonist: impl Fn(usize) -> bool,
) -> u64 {
    if length_ms == 0 || ped == 0 {
        return length_ms;
    }
    if is_protagonist(ped) {
        tracing::info!("intimacy[finisher]: {who} {ped:#x} limp skipped (player character)");
        return 0;
    }
    length_ms
}

/// Queues the after-scene limp for both actors (`limp_allowed` false in car seat/hood scenes).
/// Jason and Lucia never go limp, in either slot (matches Kino141/VISF `35b6257`).
pub fn queue_after_scene_anims(now_ms: u64, actor0: usize, actor1: usize, limp_allowed: bool) {
    let tune = Tuning::default();
    let (her, his) = if limp_allowed {
        (tune.woman_limp_ms, tune.man_limp_ms)
    } else {
        (0, 0)
    };
    let Ok(mut q) = LIMP_QUEUE.lock() else {
        return;
    };
    q.retain(|r| r.ped != actor0 && r.ped != actor1);
    for (ped, who, base_ms) in [(actor1, "female", her), (actor0, "male", his)] {
        let length_ms = skip_limp_for_protagonist(ped, who, base_ms);
        if ped == 0 || length_ms == 0 {
            continue;
        }
        q.push(LimpReq {
            ped,
            who,
            length_ms,
            at_ms: now_ms + START_DELAY_MS,
            step: LimpStep::Start,
        });
        tracing::info!("intimacy[finisher]: {who} {ped:#x} limp queued for {length_ms} ms");
    }
    LIMP_PENDING.store(!q.is_empty(), Ordering::Release);
}

/// True while an after-scene limp queue needs the `tid == 0` native lock.
pub fn has_limp_work() -> bool {
    LIMP_PENDING.load(Ordering::Acquire)
}

/// Runs queued limp steps.
///
/// # Safety
/// Script thread, under `RVA_NATIVES_LOCK`.
pub unsafe fn pump_limp_locked(now_ms: u64) {
    if !LIMP_PENDING.load(Ordering::Acquire) {
        return;
    }
    let Ok(mut q) = LIMP_QUEUE.lock() else {
        return;
    };
    if LIMP_CHECKED.load(Ordering::Acquire) == 0 {
        LIMP_CHECKED.store(if verify_limp_natives() { 1 } else { 2 }, Ordering::Release);
    }
    let ok = LIMP_CHECKED.load(Ordering::Acquire) == 1;
    if !ok {
        q.clear();
        LIMP_PENDING.store(false, Ordering::Release);
        return;
    }
    q.retain_mut(|r| {
        if now_ms < r.at_ms {
            return true;
        }
        if !rva::is_ped_live(r.ped)
            || rva::is_ped_dead_or_dying(r.ped)
            || (r.step == LimpStep::Start && rva::ped_current_vehicle(r.ped).is_some())
        {
            tracing::info!(
                "intimacy[finisher]: {} {:#x} limp skipped (gone, dead or in a vehicle)",
                r.who,
                r.ped
            );
            return false;
        }
        let Some(id) = (unsafe { ref_of(r.ped) }) else {
            tracing::warn!(
                "intimacy[finisher]: limp skipped for {:#x} (no entity ref)",
                r.ped
            );
            return false;
        };
        let args = id.0;
        match r.step {
            LimpStep::Start => {
                unsafe { call(SET_PED_CAN_RAGDOLL, &[args[0], args[1], 1]) };
                unsafe { call(TASK_KNOCKED_OUT, &[args[0], args[1], 0, 0]) };
                unsafe { call(KNOCKED_OUT_SET_DURATION, &[args[0], args[1], r.length_ms]) };
                tracing::info!(
                    "intimacy[finisher]: {} {:#x} knocked out ({} ms)",
                    r.who,
                    r.ped,
                    r.length_ms
                );
                r.step = LimpStep::End;
                r.at_ms = now_ms + r.length_ms;
                true
            }
            LimpStep::End => {
                unsafe { call(REMOVE_KNOCKED_OUT_STATE, &args) };
                tracing::info!(
                    "intimacy[finisher]: {} {:#x} knock-out removed (ragdoll={:?})",
                    r.who,
                    r.ped,
                    unsafe { is_ragdoll(id) }
                );
                r.step = LimpStep::Check;
                r.at_ms = now_ms + STAND_UP_MS;
                true
            }
            LimpStep::Check => {
                if unsafe { is_ragdoll(id) == Some(true) } {
                    let reset = unsafe { rva::clear_ped_tasks_immediately_real_locked(r.ped, true) };
                    tracing::info!(
                        "intimacy[finisher]: {} {:#x} still down after {STAND_UP_MS} ms -> tasks reset ({reset})",
                        r.who,
                        r.ped
                    );
                } else {
                    tracing::info!(
                        "intimacy[finisher]: {} {:#x} up (ragdoll={:?})",
                        r.who,
                        r.ped,
                        unsafe { is_ragdoll(id) }
                    );
                }
                false
            }
        }
    });
    LIMP_PENDING.store(!q.is_empty(), Ordering::Release);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tone_pick_respects_disgust_chance() {
        assert_eq!(Tone::pick(1, 0.0), Tone::Happy);
        assert_eq!(Tone::pick(1, 1.0), Tone::Disgusted);
    }

    #[test]
    fn finisher_timeline_matches_upstream_defaults() {
        let t = Tuning::default();
        assert_eq!(t.shakes_total_ms(), 3 * (450 + 400));
        assert_eq!(t.finisher_total_ms(), 2_500 + 2_550 + 5_800);
        assert_eq!(speed_at(&t, 0, 1.0), 1.0);
        assert!(speed_at(&t, 2_500, 1.0) <= 0.36);
        assert!(speed_at(&t, 6_000, 1.0) <= 0.36);
    }

    #[test]
    fn finisher_waits_for_playing_clip_then_recovers() {
        let t = Tuning::default();
        assert!(!finished(&t, 99_999, ClipState::Playing, 99_999));
        assert!(!finished(&t, 100, ClipState::Done(10_000), 10_000));
        assert!(finished(
            &t,
            100,
            ClipState::Done(10_000),
            10_000 + t.recovery_ms
        ));
    }

    #[test]
    fn legacy_climax_clip_selection_covers_anchors() {
        assert_eq!(
            select_climax_clip_id(
                None,
                ContactMode::None,
                OralRole::None,
                "01_doggy",
                "Doggy Style"
            ),
            Some("bed_doggy_climax")
        );
        assert_eq!(
            select_climax_clip_id(
                Some("wall"),
                ContactMode::Anal,
                OralRole::None,
                "wall_x",
                "Anal"
            ),
            Some("wall_anal_climax")
        );
        assert_eq!(
            select_climax_clip_id(
                Some("car_front"),
                ContactMode::None,
                OralRole::None,
                "x",
                "y"
            ),
            None
        );
    }

    #[test]
    fn bundled_climax_library_loads_all_authored_clips() {
        let pack = with_climax_pack(|p| (p.id.clone(), p.stages.len()))
            .expect("assets/climax/pack.json must load");
        assert_eq!(pack.0, "_visf_climax_library");
        assert_eq!(pack.1, 153);
    }

    #[test]
    fn protagonist_never_goes_limp_in_either_slot() {
        let is_protagonist = |p| p == 0x1000 || p == 0x2000;
        assert_eq!(
            resolve_limp_length(0x1000, "female", 5_000, &is_protagonist),
            0
        );
        assert_eq!(
            resolve_limp_length(0x2000, "male", 8_000, &is_protagonist),
            0
        );
        assert_eq!(
            resolve_limp_length(0x3000, "female", 5_000, &is_protagonist),
            5_000
        );
        assert_eq!(
            resolve_limp_length(0x4000, "male", 8_000, &is_protagonist),
            8_000
        );
        assert_eq!(
            resolve_limp_length(0, "female", 5_000, &is_protagonist),
            5_000
        );
        assert_eq!(resolve_limp_length(0x3000, "male", 0, &is_protagonist), 0);
    }

    #[test]
    fn finisher_start_tick_skip_lifecycle() {
        cancel();
        assert!(begin_with(1_000, 0x1000, 0x2000, 1.0, Tuning::default()));
        assert!(is_running());
        assert!(!tick(1_000, false));
        assert!(take_clip_request() || !tick(1_000 + 6_000, false));
        assert!(tick(1_000 + 60_000, true));
        assert!(!is_running());
    }
}
