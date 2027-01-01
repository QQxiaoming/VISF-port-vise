//! Lucia's stage show while playing Jason.
//!
//! Ported from Kino141 `mods/intimacy/src/lucia_stage.rs` onto the VISE host architecture.
//! When both protagonists are in one of the three clubs, the generic "Spend Time With ..."
//! prompt stands down. Playing Lucia, `[F/Y] Clock In ...` starts her shift; playing Jason,
//! `[F/Y] Ask Lucia to Clock In` opens the same two-step clock-in flow:
//! - the outfit modal (`Clock In (Stage Lingerie)` / `Clock In (Keep Current Outfit)` / `Not Now`);
//! - the stage-mode modal (`With Colleagues` / `My Stage (Clear Stage)`), matching Lucia's own.
//!
//! Clocking in does **not** put Lucia on stage automatically. She waits on shift while Jason
//! picks the spot from his own perspective, exactly like Lucia's `OnShiftFloor`:
//! - near a stage pole / cage / sky stage (in solo-stage mode, or NINE1NINE's elevated platform),
//!   `[F/Y] Have Lucia ...` starts her show at that spot;
//! - holding LT/RMB on a female stage dancer shows `[Y] Have Lucia Join This Dancer`, opening a
//!   three-way choice: **Dance Together** (both perform a paired routine: Delights cage's real
//!   `dancer_a`/`dancer_b` poses, or synced twerk beside her on poles / elevated stages) or
//!   **Swap Shift** (stash that dancer and put Lucia in her exact spot/routine), plus Never Mind;
//! - `[B] Ask Lucia to Clock Out` clocks her out and restores her outfit.
//!
//! Once on stage, `[Y/E] Next Pole Move`, `[X/G] Strip / Restore Outfit` (clothed -> topless ->
//! nude) and `[B] Stop Dancing` follow the same script-thread show machinery as before. Stopping a
//! dance is a distinct phase from clocking out: Lucia stays on shift (ready for another stage or
//! dancer) with her outfit kept, while clocking out ends the shift from the on-shift floor.
//!
//! While Lucia is working, Jason's club flirt / generic dancer targeting stays suppressed so no
//! prompt competes for the same context key. The *Lucia Stage Show* switch turns all of it off.
//!
//! Up to *Watching Men* men walk to the stage edge, play make-it-rain clips and throw bills. Every
//! *Tip Every* she earns a stage tip into the wallet; the tip gets *Jason Hypes Her* extra while
//! Jason is within *Hype Range* of the pole. The show runs until Jason leaves the club. Then she
//! gets dressed, the men go back to what they were doing, the shift summary shows, and she runs
//! after him on foot and rejoins him.
//!
//! Runs on the script thread with the natives lock held (`undress` pumps), the same place upstream
//! drives the stage crowd. The pole placement, move list, crowd spots and tip formula are shared
//! with `escort.rs` and `strip_club.rs`.
//!
//! VISE adaptation: the Delights cage plays Kino141's real paired cage routine (two actors, each
//! in their own `dancer_a`/`dancer_b` dict, sharing one `pose_*_idle_v1_ped_00` clip hash); the
//! sky stage uses `escort::TWERK_MOVES`. Tips credit via `rewards`/`rva::add_player_cash_locked`.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

use crate::ambient::npc::{look_target, witness};
use crate::ambient::npc_tuning::{self, StageTuning};
use crate::animation::pack::StripLevel;
use crate::interaction::{escort, strip_club, target};
use crate::people::undress;
use crate::runtime::rva::{
    self, ANIM_FLAG_EXTRACT_INITIAL_OFFSET, ANIM_FLAG_LOOPING, ANIM_FLAG_NOT_INTERRUPTABLE,
    ANIM_FLAG_OVERRIDE_PHYSICS, ANIM_FLAG_USE_KINEMATIC_PHYSICS, TASK_ID_CONTROL_MOVEMENT,
    TASK_ID_SCRIPTED_ANIM, clear_ped_tasks_primary_locked,
};
use crate::ui::native_ui::{self, KitchenChoice};
use crate::ui::prompt;
use crate::util::math::{Vec3, joaat32};

const PED_HALF_HEIGHT: f32 = 0.965;
/// How far away Lucia may be for the prompt to show.
const LUCIA_NEAR_M: f32 = 15.0;
/// How often the idle check runs while Jason is not in a club with Lucia.
const IDLE_CHECK_MS: u64 = 600;
/// How often the pole scan runs while Jason stands near a stage (it casts ~100 rays).
const POLE_SCAN_MS: u64 = 500;
const MODAL_TIMEOUT_MS: u64 = 60_000;
const WALK_TIMEOUT_MS: u64 = 15_000;
const WALK_RETASK_MS: u64 = 3_000;
const DICT_TIMEOUT_MS: u64 = 5_000;
/// A move counts as ended once the scripted-anim task is gone this long after dispatch.
const MOVE_MIN_MS: u64 = 500;
/// A move longer than this is cut (looping poses play one cycle, but a clip that never reports
/// an end must not stall the show).
const MOVE_MAX_MS: u64 = 90_000;
/// Standalone entries in the club-stage bank loop until the player switches styles; during an
/// automatic shift-swap performance we hold each for this long so the whole bank rotates.
const CLUB_STAGE_STANDALONE_HOLD_MS: u64 = 6_000;
/// Safety cap for authored non-looping routine transitions (their native task normally ends it).
const CLUB_STAGE_TRANSITION_CAP_MS: u64 = 60_000;
/// Jason must be outside the club this long before the show ends (doorway flicker).
const LEFT_CLUB_MS: u64 = 1_500;
const RUN_SPEED: f32 = 3.0;
const RUN_RETASK_MS: u64 = 2_000;
/// She has caught up within this distance.
const CAUGHT_UP_M: f32 = 4.0;
const RUN_TIMEOUT_MS: u64 = 90_000;
const RECRUIT_EVERY_MS: u64 = 1_500;
const CROWD_ARRIVE_M: f32 = 1.55;
const CROWD_WALK_TIMEOUT_MS: u64 = 25_000;
const CROWD_CLIP_SWAP_MS: u64 = 7_500;
/// Upstream's hype steps per tip (`strip_club.rs`), doubled while Jason hypes her.
const HYPE_STEP: u32 = 6;
const HYPE_START: u32 = 25;
/// Upstream's tip formula tops out at this, at full hype, 4 men, nude.
const UPSTREAM_TOP_TIP: u32 = 75;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outfit {
    StageLingerie,
    KeepCurrent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Strip {
    Clothed,
    TopOff,
    Nude,
}

impl Strip {
    fn next(self) -> Self {
        match self {
            Strip::Clothed => Strip::TopOff,
            Strip::TopOff => Strip::Nude,
            Strip::Nude => Strip::Clothed,
        }
    }
    /// Upstream's `outfit_stage` for the tip formula.
    fn stage(self) -> u8 {
        match self {
            Strip::Clothed => 0,
            Strip::TopOff => 1,
            Strip::Nude => 2,
        }
    }
}

/// What she performs at.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spot {
    Pole,
    /// Delights Cabaret's cage, with the club's cage dancer nearby; she stands at `stand`.
    Cage {
        partner: usize,
        stand: Vec3,
        yaw: f32,
    },
    /// Delights Cabaret's cage without a paired dancer (shift swap / solo stage).
    CageSolo {
        stand: Vec3,
        yaw: f32,
    },
    /// A paired "Dance Together" routine with a locked dancer (cage poses or synced twerk).
    Duet {
        partner: usize,
        stand: Vec3,
        yaw: f32,
        spot: Vec3,
        floor_z: f32,
        kind: strip_club::duet::DuetKind,
    },
    /// NINE1NINE's sky stage: she is put at `stand` from its foot `base`.
    SkyStage {
        stand: Vec3,
        yaw: f32,
        base: Vec3,
    },
}

impl Spot {
    fn duet_layout(self) -> Option<strip_club::duet::DuetLayout> {
        match self {
            Spot::Cage { stand, yaw, .. } => Some(strip_club::duet::DuetLayout {
                kind: strip_club::duet::DuetKind::Cage,
                stand,
                yaw,
                spot: strip_club::DELIGHTS_CAGE_STAGE_POS,
                floor_z: strip_club::DELIGHTS_CAGE_STAGE_POS.z - PED_HALF_HEIGHT,
            }),
            Spot::Duet {
                stand,
                yaw,
                spot,
                floor_z,
                kind,
                ..
            } => Some(strip_club::duet::DuetLayout {
                kind,
                stand,
                yaw,
                spot,
                floor_z,
            }),
            _ => None,
        }
    }

    fn moves(self) -> usize {
        match self {
            Spot::Pole => escort::POLE_MOVES.len(),
            Spot::Cage { .. } => strip_club::duet::DELIGHTS_CAGE_MOVE_CLIPS.len(),
            // A floor-dancer shift swap takes over the full club-stage bank (all standalone
            // twerk / fixed stage clips plus the continuous club dancer routines), matching
            // Lucia's own `StageFloor` shift instead of only the 4 street twerk clips.
            Spot::CageSolo { .. } => escort::club_stage_move_count(),
            Spot::Duet { .. } => self
                .duet_layout()
                .map(strip_club::duet::duet_moves)
                .unwrap_or(0),
            Spot::SkyStage { .. } => escort::TWERK_MOVES.len(),
        }
    }

    /// Lucia's `(dict, clip, label)` for move `idx` (first step of a routine).
    fn anim(self, idx: usize) -> (u32, u32, &'static str) {
        match self {
            Spot::Pole => {
                let mv = escort::POLE_MOVES[idx % escort::POLE_MOVES.len()];
                (mv.resolved_dict_hash(), joaat32(mv.clip), mv.label)
            }
            Spot::Cage { .. } => {
                let (clip, label) = strip_club::duet::DELIGHTS_CAGE_MOVE_CLIPS
                    [idx % strip_club::duet::DELIGHTS_CAGE_MOVE_CLIPS.len()];
                (strip_club::duet::CAGE_DICTS[0], clip, label)
            }
            Spot::Duet { .. } => {
                let layout = self.duet_layout().expect("duet has a layout");
                let (dict, _, clip, label, _) = strip_club::duet::duet_move(layout, idx);
                (dict, clip, label)
            }
            Spot::CageSolo { .. } => escort::club_stage_step(idx, 0)
                .map(|(dict, clip, label, _, _)| (dict, clip, label))
                .unwrap_or_else(|| {
                    let mv = escort::TWERK_MOVES[0];
                    (mv.resolved_dict_hash(), joaat32(mv.clip), mv.label)
                }),
            Spot::SkyStage { .. } => {
                let mv = escort::TWERK_MOVES[idx % escort::TWERK_MOVES.len()];
                (mv.resolved_dict_hash(), joaat32(mv.clip), mv.label)
            }
        }
    }

    /// Paired dancer ped and its dict for move `idx` (`dancer_b` for cage, shared dict otherwise).
    fn duet_partner(self, idx: usize) -> Option<(usize, u32)> {
        match self {
            Spot::Cage { partner, .. } => Some((partner, strip_club::duet::CAGE_DICTS[1])),
            Spot::Duet { partner, .. } => {
                let layout = self.duet_layout()?;
                let (_, dict_b, _, _, _) = strip_club::duet::duet_move(layout, idx);
                Some((partner, dict_b))
            }
            _ => None,
        }
    }

    /// Paired cage poses loop until Jason picks the next dance; synced stage twerk plays once.
    fn loops(self) -> bool {
        match self {
            Spot::Cage { .. } => true,
            Spot::Duet { kind, .. } => kind == strip_club::duet::DuetKind::Cage,
            _ => false,
        }
    }

    fn next_label(self) -> &'static str {
        match self {
            Spot::Pole => "Next Pole Move",
            Spot::Cage { .. } => "Next Cage Dance",
            Spot::Duet { kind, .. } if kind == strip_club::duet::DuetKind::Cage => {
                "Next Cage Dance"
            }
            Spot::CageSolo { .. } | Spot::Duet { .. } | Spot::SkyStage { .. } => "Next Dance",
        }
    }

    fn word(self) -> &'static str {
        match self {
            Spot::Pole => "pole",
            Spot::Cage { .. } | Spot::CageSolo { .. } => "cage",
            Spot::Duet { kind, .. } if kind == strip_club::duet::DuetKind::Cage => "cage duet",
            Spot::Duet { .. } => "stage duet",
            Spot::SkyStage { .. } => "sky stage",
        }
    }
}

/// Where the show is: a stage pole, the cage or the sky stage.
#[derive(Clone, Copy, Debug)]
struct Pole {
    kind: Spot,
    pos: Vec3,
    floor_z: f32,
    /// Ped-centre height of the club's main floor (NaN = unknown: upstream's spots fall back to
    /// just below the stage).
    club_floor_z: f32,
    interior: i32,
    venue: usize,
    /// How close Jason must stand to see/use the stage controls (venue stage radius for cage /
    /// sky stage, tuning's hype range for poles).
    prompt_radius_m: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum MoveState {
    /// Streaming the move's dictionary.
    Loading {
        since_ms: u64,
    },
    Playing {
        since_ms: u64,
    },
    /// Standing after a move; the next starts at `until_ms`.
    Resting {
        until_ms: u64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Idle,
    /// The clock-in outfit modal is open.
    Modal {
        since_ms: u64,
    },
    /// The "With Colleagues" / "My Stage (Clear Stage)" choice after clock-in.
    StageModeModal {
        since_ms: u64,
    },
    /// Lucia is clocked in but waiting for Jason to pick a stage or a dancer to swap with.
    Ready {
        since_ms: u64,
    },
    /// Jason locked a female dancer and is choosing a duet or a shift swap.
    ShiftSwapModal {
        since_ms: u64,
    },
    /// She walks to the pole.
    Walking {
        since_ms: u64,
        tasked_ms: u64,
    },
    Dancing {
        move_idx: usize,
        state: MoveState,
    },
    /// Jason left the club: she runs after him.
    Running {
        since_ms: u64,
        tasked_ms: u64,
    },
}

#[derive(Clone, Copy, Debug)]
struct Man {
    ped: usize,
    slot: usize,
    since_ms: u64,
    arrived: bool,
    /// Turned to face her; the clip starts after.
    turned_ms: u64,
    clip: usize,
    clip_ms: u64,
}

/// A female club dancer Jason locked while Lucia was on shift, waiting for swap confirmation.
#[derive(Clone, Copy, Debug, PartialEq)]
struct SwapTarget {
    ped: usize,
    handle: u32,
    spot: Vec3,
    yaw: f32,
    dance: strip_club::ShiftSwapDance,
    /// Exact probed brass-pole centre when this colleague grips a physical pole.
    pole: Option<Vec3>,
    /// Catalog id when she is one of the 7 captured colleagues.
    captured_id: Option<u8>,
    /// True only for stage slots with an authored paired "Dance Together" routine.
    duet: bool,
}

/// A colleague temporarily stepped off stage so Lucia can take over her exact spot and routine.
#[derive(Clone, Debug)]
struct SwappedOut {
    ped: usize,
    handle: u32,
    spot: Vec3,
    yaw: f32,
    restore_anims: Vec<(u32, u32)>,
}

/// The locked dancer performing alongside Lucia in a "Dance Together" duet.
#[derive(Clone, Copy, Debug)]
struct DuetPartner {
    ped: usize,
    handle: u32,
    kind: strip_club::duet::DuetKind,
}

struct Show {
    phase: Phase,
    lucia: usize,
    pole: Option<Pole>,
    /// Club Jason and Lucia clocked in together, and its interior.
    venue: Option<usize>,
    interior: i32,
    /// "My Stage (Clear Stage)" vs "With Colleagues" (matches `strip_club`'s stage mode).
    clear_stage_dancers: bool,
    stage_mode_pending: bool,
    /// Entity handles of dancers dismissed in this Jason-driven solo stage sweep.
    dismissed: Vec<(u32, u64)>,
    /// Scenario-blocking AABBs keeping the captured colleagues from respawning.
    block_areas: Vec<(i32, Vec3, Vec3)>,
    swap_target: Option<SwapTarget>,
    swapped_out: Option<SwappedOut>,
    duet_partner: Option<DuetPartner>,
    outfit: Outfit,
    strip: Strip,
    hype: u32,
    tips_usd: u32,
    tips: u32,
    crowd: Vec<Man>,
    slots: [Vec3; strip_club::MAX_STAGE_CROWD],
    next_tip_ms: u64,
    next_recruit_ms: u64,
    left_club_ms: u64,
    /// Lucia was in Jason's group; she is put back when she catches up.
    regroup: bool,
    /// She was put up on the sky stage from here; she is put back when the show ends.
    ground_return: Option<Vec3>,
    /// Restore the stage lingerie after a restore-all (the undress restore runs first).
    reapply_lingerie_ms: u64,
    rain_variant: usize,
    last_scan_ms: u64,
    /// Cached nearest pole around Jason (refreshed every `POLE_SCAN_MS`).
    scanned: Option<Pole>,
    /// Stage poles found this session: `(venue, seed it was found from, the pole)`.
    poles: Vec<(usize, Vec3, Option<PoleSpot>)>,
    /// The last idle gate logged (only changes are logged).
    idle_reason: &'static str,
    /// The prompts last applied (primary, secondary, cancel).
    shown: (
        Option<&'static str>,
        Option<&'static str>,
        Option<&'static str>,
    ),
    /// Cooldown for re-asserting the stage spot against native companion/scenario follow AI.
    last_suppress_ms: u64,
    /// Current authored step inside a continuous club-stage routine (`0` for standalone clips).
    step_idx: usize,
    /// Entry step of Delights' native 6-step three-pole big-stage loop when Lucia is performing
    /// it in Jason's clock-in show (`None` = ordinary single-pole `POLE_MOVES` rotation).
    /// While `Some`, `Phase::Dancing.move_idx` indexes `DELIGHTS_BIG_STAGE_ROUTINE.steps`.
    big_stage: Option<usize>,
    /// Dict / clip hash actually dispatched for the current step (used by `stop_move`).
    active_anim: Option<(u32, u32)>,
}

impl Show {
    const fn new() -> Self {
        Self {
            phase: Phase::Idle,
            lucia: 0,
            pole: None,
            venue: None,
            interior: 0,
            clear_stage_dancers: false,
            stage_mode_pending: false,
            dismissed: Vec::new(),
            block_areas: Vec::new(),
            swap_target: None,
            swapped_out: None,
            duet_partner: None,
            outfit: Outfit::StageLingerie,
            strip: Strip::Clothed,
            hype: HYPE_START,
            tips_usd: 0,
            tips: 0,
            crowd: Vec::new(),
            slots: [Vec3::ZERO; strip_club::MAX_STAGE_CROWD],
            next_tip_ms: 0,
            next_recruit_ms: 0,
            left_club_ms: 0,
            regroup: false,
            ground_return: None,
            reapply_lingerie_ms: 0,
            rain_variant: 0,
            last_scan_ms: 0,
            scanned: None,
            poles: Vec::new(),
            idle_reason: "",
            shown: (None, None, None),
            last_suppress_ms: 0,
            step_idx: 0,
            big_stage: None,
            active_anim: None,
        }
    }
}

static SHOW: Mutex<Show> = Mutex::new(Show::new());
/// Jason is in a club with Lucia near, or the show runs: pump every frame.
static ARMED: AtomicBool = AtomicBool::new(false);
/// Our prompts are on screen: Jason's patron prompts stand down (`strip_club.rs`).
static OWNS_PROMPTS: AtomicBool = AtomicBool::new(false);
static NEXT_IDLE_CHECK_MS: AtomicU64 = AtomicU64::new(0);
/// Up to four men in the stage crowd (for `witness::can_be_tasked`).
static CROWD: [AtomicUsize; strip_club::MAX_STAGE_CROWD] =
    [const { AtomicUsize::new(0) }; strip_club::MAX_STAGE_CROWD];

/// The pump has work this frame.
pub(crate) fn has_script_work() -> bool {
    ARMED.load(Ordering::Acquire)
        || look_target::held()
        || crate::now_ms() >= NEXT_IDLE_CHECK_MS.load(Ordering::Acquire)
}

/// Our prompts are on screen: Jason's patron offers wait.
pub(crate) fn owns_prompts() -> bool {
    OWNS_PROMPTS.load(Ordering::Acquire)
}

/// True once Lucia has confirmed her clock-in outfit for Jason's club show (stage mode / ready /
/// walking / dancing / running). While she is working, Jason's club flirt targeting stays down.
pub(crate) fn is_show_active() -> bool {
    SHOW.lock()
        .is_ok_and(|st| !matches!(st.phase, Phase::Idle | Phase::Modal { .. }))
}

/// `ped` stands in the stage crowd.
pub(crate) fn is_in_crowd(ped: usize) -> bool {
    ped != 0 && CROWD.iter().any(|c| c.load(Ordering::Acquire) == ped)
}

/// The stage tip in dollars. Upstream's shift formula gives $15..$75 from hype, watchers and how
/// undressed she is; it is scaled so its top is `top_usd`. `hyped`: Jason is close, so the
/// tip gets `bonus` extra (0.5 = +50%).
pub(crate) fn stage_tip_usd(
    hype: u32,
    watching: usize,
    strip_stage: u8,
    top_usd: u32,
    hyped: bool,
    bonus: f32,
) -> u32 {
    let base = strip_club::compute_stage_tip_usd(hype, watching, strip_stage);
    let scaled = base as f32 * top_usd as f32 / UPSTREAM_TOP_TIP as f32;
    let tip = if hyped {
        scaled * (1.0 + bonus.max(0.0))
    } else {
        scaled
    };
    tip.round().max(0.0) as u32
}

/// Hype after one tip: upstream's step, doubled while Jason hypes her, capped at 100.
fn next_hype(hype: u32, hyped: bool) -> u32 {
    (hype + if hyped { HYPE_STEP * 2 } else { HYPE_STEP }).min(100)
}

/// The move after `idx` of `count`, wrapping.
fn next_move(idx: usize, count: usize) -> usize {
    (idx + 1) % count.max(1)
}

/// Jason has been out of the club long enough to end the show. `outside_since` is 0 while he is
/// inside.
fn left_club(outside_since: u64, now: u64) -> bool {
    outside_since != 0 && now.saturating_sub(outside_since) >= LEFT_CLUB_MS
}

fn toast(title: &str, body: &str) {
    undress::request_toast(title, body, 3.0);
}

fn set_crowd_registry(crowd: &[Man]) {
    for (i, c) in CROWD.iter().enumerate() {
        c.store(crowd.get(i).map_or(0, |m| m.ped), Ordering::Release);
    }
}

fn usable(ped: usize) -> bool {
    rva::is_ped_live(ped)
        && !rva::is_ped_dead_or_dying(ped)
        && rva::ped_current_vehicle(ped).is_none()
}

fn find_lucia(player: usize, ppos: Vec3) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    rva::for_each_live_ped(player, |ped, pos, _| {
        let d = pos.dist(ppos);
        if d <= LUCIA_NEAR_M
            && rva::is_lucia_ped(ped)
            && usable(ped)
            && best.is_none_or(|b| d < b.1)
        {
            best = Some((ped, d));
        }
    });
    best.map(|b| b.0)
}

/// Jason-only NINE1NINE dance-floor prompt square (centre + half-side on XY).
/// Lucia's own shift prompts keep the tight 1.95 m radius around the elevated stage, but Jason
/// watches from the lower floor / outside the railing: a 40 m square centred on the dance floor
/// covers the entire floor and its railing perimeter so he can both start the sky-stage show and
/// keep control of the three dance prompts (next move / strip / stop) from anywhere around it.
const NINE1NINE_JASON_PROMPT_CENTER: (f32, f32) = (-680.0, 491.0);
const NINE1NINE_JASON_PROMPT_HALF_SIDE_M: f32 = 20.0;

/// Pure helper: is Jason inside the NINE1NINE dance-floor prompt square?
fn jason_nine1nine_prompt_box(ppos: Vec3) -> bool {
    (ppos.x - NINE1NINE_JASON_PROMPT_CENTER.0).abs() <= NINE1NINE_JASON_PROMPT_HALF_SIDE_M
        && (ppos.y - NINE1NINE_JASON_PROMPT_CENTER.1).abs() <= NINE1NINE_JASON_PROMPT_HALF_SIDE_M
}

/// Jason-only reach check for a venue's stage-dance prompt. NINE1NINE uses the square covering
/// the whole dance floor; every other venue keeps Lucia's exact coordinate/radius check.
fn jason_near_stage_dance(
    ppos: Vec3,
    venue_id: &str,
    spec: &strip_club::ClubStageDanceSpec,
) -> bool {
    if venue_id == "nine1nine" {
        return jason_nine1nine_prompt_box(ppos);
    }
    strip_club::near_club_stage_dance(ppos, spec)
}

/// Jason-only reach check while Lucia is already dancing on stage. NINE1NINE's three dance
/// buttons stay controllable across the whole dance-floor square; other venues keep the existing
/// stage prompt radius.
fn jason_stage_control_reachable(ppos: Vec3, pole: &Pole, t: &StageTuning) -> bool {
    if strip_club::CLUB_VENUES
        .get(pole.venue)
        .is_some_and(|v| v.id == "nine1nine")
    {
        return jason_nine1nine_prompt_box(ppos);
    }
    ppos.dist_2d(pole.pos) <= pole.prompt_radius_m.max(t.hype_range_m)
}

/// How close Jason must stand to command a stage in `venue` (same radii as Lucia's own prompts).
fn stage_prompt_radius(venue: usize) -> f32 {
    let t = npc_tuning::stage();
    strip_club::CLUB_VENUES
        .get(venue)
        .and_then(strip_club::club_stage_dance_spec)
        .map_or(t.hype_range_m, |spec| {
            spec.prompt_radius_m.max(t.hype_range_m)
        })
}

/// A stage pole within `reach_m` of Jason in a supported club.
fn scan_pole(st: &mut Show, player: usize, ppos: Vec3, reach_m: f32) -> Option<Pole> {
    let venue = strip_club::detect_current_club_venue(ppos)?;
    let v = &strip_club::CLUB_VENUES[venue];
    let club_z = v.main_floor_ped_z.unwrap_or(ppos.z);
    let mut seeds: Vec<Vec3> = v.stage_poles.to_vec();
    rva::for_each_live_ped(player, |ped, pos, _| {
        if pos.dist_2d(ppos) <= reach_m + 2.5
            && !rva::is_lucia_ped(ped)
            && rva::is_ped_female_human(ped)
            && strip_club::is_stage_dancer_pos(v, pos, club_z, 0)
        {
            seeds.push(pos);
        }
    });
    let mut best: Option<(Vec3, f32, f32)> = None;
    for seed in seeds {
        if seed.dist_2d(ppos) > reach_m + 2.5 {
            continue;
        }
        let known = st.poles.iter().find(|(vi, s, p)| {
            *vi == venue && (s.dist_2d(seed) < 0.6 || p.is_some_and(|(c, _)| c.dist_2d(seed) < 0.9))
        });
        let found = match known {
            Some(&(_, _, p)) => p,
            None => {
                let p = probe_pole_near(seed);
                tracing::info!(
                    "intimacy[lucia_stage]: pole probe at seed ({:.2},{:.2},{:.2}) -> {p:?}",
                    seed.x,
                    seed.y,
                    seed.z
                );
                st.poles.push((venue, seed, p));
                p
            }
        };
        if let Some((c, floor)) = found {
            let d = c.dist_2d(ppos);
            if d <= reach_m && best.is_none_or(|b| d < b.2) {
                best = Some((c, floor, d));
            }
        }
    }
    let (pos, floor_z, _) = best?;
    let jason_below = ppos.z - PED_HALF_HEIGHT < floor_z - 0.25;
    let club_floor_z = strip_club::CLUB_VENUES[venue]
        .main_floor_ped_z
        .unwrap_or(if jason_below { ppos.z } else { f32::NAN });
    Some(Pole {
        kind: Spot::Pole,
        pos,
        floor_z,
        club_floor_z,
        interior: rva::get_interior_at_coords(ppos),
        venue,
        prompt_radius_m: stage_prompt_radius(venue),
    })
}

/// Stage spot Jason is standing next to, using the same venue-stage coordinates and radius as
/// Lucia's own `OnShiftFloor` prompts. The matching prompt label is returned for the HUD.
fn nearby_stage_spot(
    st: &mut Show,
    t: &StageTuning,
    player: usize,
    ppos: Vec3,
    venue: usize,
    now: u64,
) -> Option<(Pole, &'static str)> {
    let v = &strip_club::CLUB_VENUES[venue];
    let club_floor_z = v.main_floor_ped_z.unwrap_or(ppos.z);
    let interior = rva::get_interior_at_coords(ppos);
    let radius = stage_prompt_radius(venue);
    let spec = strip_club::club_stage_dance_spec(v);
    if let Some(spec) = spec
        && jason_near_stage_dance(ppos, v.id, spec)
        && strip_club::stage_dance_prompt_allowed(v.id, spec, st.clear_stage_dancers)
    {
        if spec.walk_in {
            let c = strip_club::DELIGHTS_CAGE_STAGE_POS;
            let kind = if let Some(partner) = cage_dancer(player, c)
                && let Some(partner_pos) = rva::entity_world_pos(partner)
            {
                Spot::Cage {
                    partner,
                    stand: cage_stand(c, partner_pos),
                    yaw: rva::entity_yaw(partner),
                }
            } else {
                Spot::CageSolo {
                    stand: c,
                    yaw: spec.fixed_yaw_rad,
                }
            };
            return Some((
                Pole {
                    kind,
                    pos: c,
                    floor_z: c.z - PED_HALF_HEIGHT,
                    club_floor_z,
                    interior,
                    venue,
                    prompt_radius_m: radius,
                },
                "Have Lucia Dance in Cage",
            ));
        }
        let c = strip_club::NINE1NINE_STAGE_DANCE_POS;
        return Some((
            Pole {
                kind: Spot::SkyStage {
                    stand: c,
                    yaw: strip_club::NINE1NINE_STAGE_DANCE_YAW_RAD,
                    base: Vec3::new(c.x, c.y, ppos.z),
                },
                pos: c,
                floor_z: c.z - PED_HALF_HEIGHT,
                club_floor_z,
                interior,
                venue,
                prompt_radius_m: radius,
            },
            "Have Lucia Dance on Stage",
        ));
    }
    if st.clear_stage_dancers {
        if now.saturating_sub(st.last_scan_ms) >= POLE_SCAN_MS {
            st.last_scan_ms = now;
            st.scanned = scan_pole(st, player, ppos, t.prompt_m);
        }
        if let Some(pole) = st.scanned
            && pole.venue == venue
            && pole.pos.dist_2d(ppos) <= t.prompt_m
        {
            return Some((pole, "Have Lucia Perform on Stage Pole"));
        }
    }
    None
}

/// The club's cage dancer: the woman nearest the cage centre, inside it (upstream's own test).
fn cage_dancer(player: usize, c: Vec3) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    rva::for_each_live_ped(player, |ped, pos, _| {
        let d = pos.dist_2d(c);
        if d <= strip_club::DELIGHTS_CAGE_STAGE_PROMPT_RADIUS_M
            && (pos.z - c.z).abs() <= 1.6
            && !rva::is_lucia_ped(ped)
            && rva::is_ped_female_human(ped)
            && usable(ped)
            && best.is_none_or(|b| d < b.1)
        {
            best = Some((ped, d));
        }
    });
    best.map(|b| b.0)
}

/// Where Lucia stands in the cage: opposite the club's dancer across the centre, at most 1.5 m out.
pub(crate) fn cage_stand(centre: Vec3, partner: Vec3) -> Vec3 {
    let (dx, dy) = (centre.x - partner.x, centre.y - partner.y);
    let len = (dx * dx + dy * dy).sqrt();
    let (ox, oy) = if len < 0.2 {
        (0.8, 0.0)
    } else {
        let k = len.min(1.5) / len;
        (dx * k, dy * k)
    };
    Vec3::new(centre.x + ox, centre.y + oy, centre.z)
}

/// A pinned-down stage pole: `(centre, deck_z)`.
type PoleSpot = (Vec3, f32);

/// The brass pole near `seed` (a ped-centre spot on the stage): `(centre, deck_z)`.
fn probe_pole_near(seed: Vec3) -> Option<PoleSpot> {
    let deck = escort::probe_stage_deck_floor_z(seed.x, seed.y, seed.z)
        .unwrap_or(seed.z - PED_HALF_HEIGHT);
    for (ox, oy) in [
        (0.0f32, 0.0f32),
        (0.85, 0.0),
        (-0.85, 0.0),
        (0.0, 0.85),
        (0.0, -0.85),
    ] {
        let origin = Vec3::new(seed.x + ox, seed.y + oy, deck + PED_HALF_HEIGHT);
        if let Some((c, floor, _, _)) = escort::probe_physical_stage_brass_pole(origin, deck, None)
            && c.dist_2d(seed) <= 1.6
        {
            return Some((Vec3::new(c.x, c.y, floor + 1.4), floor));
        }
    }
    None
}

/// Shows the wanted prompts (only on a change: the native prompt is rebuilt on each call).
fn apply_prompts(
    st: &mut Show,
    want: (
        Option<&'static str>,
        Option<&'static str>,
        Option<&'static str>,
    ),
) {
    // `set_managed_prompt` is a no-op when its desired label is unchanged, so calling this every
    // frame is cheap and lets the prompt recover if another subsystem cleared EscortPrimary.
    // It also clears only the trigger bit of the specific prompt whose label actually changed;
    // do NOT call `reset_escort_latches()` here. That would wipe a freshly latched key press from
    // the VISE UI pump on every prompt transition (notably `Ask Lucia to Clock Out` in `ready()`).
    if !prompt::set_escort_prompts(want.0, want.1, want.2) {
        return;
    }
    if st.shown != want {
        st.shown = want;
        OWNS_PROMPTS.store(want != (None, None, None), Ordering::Release);
    }
}

/// Runs the show for one frame.
///
/// # Safety
/// Script thread, with the natives lock held.
pub(crate) unsafe fn pump_script_thread_locked(now: u64) {
    let Ok(mut st) = SHOW.lock() else { return };
    let t = npc_tuning::stage();
    let player =
        rva::local_player_ped().filter(|&p| rva::is_jason_ped(p) && !rva::is_ped_dead_or_dying(p));
    let Some((player, ppos)) = player.and_then(|p| rva::entity_world_pos(p).map(|pos| (p, pos)))
    else {
        if st.phase != Phase::Idle {
            unsafe { end_show(&mut st, now, "Jason is not the player", false) };
        }
        // Ending the show above already released our prompts once. Never clear the shared
        // Escort* managed prompts every frame while Lucia is the player: strip_club owns
        // her club clock-in prompt on that same channel and a per-frame clear from this
        // script-thread pump overwrote it before the VISE UI pump could show it.
        if st.shown != (None, None, None) {
            apply_prompts(&mut st, (None, None, None));
        }
        disarm(now);
        return;
    };
    if !t.enabled {
        // Switched off: end any show and hand her back where she stands.
        match st.phase {
            Phase::Idle => {}
            Phase::Running { .. } => unsafe { hand_back(&mut st) },
            _ => unsafe { end_show(&mut st, now, "Lucia Stage Show switched off", false) },
        }
        if st.shown != (None, None, None) {
            apply_prompts(&mut st, (None, None, None));
        }
        disarm(now);
        return;
    }
    match st.phase {
        Phase::Idle => unsafe { idle(&mut st, player, ppos, now) },
        Phase::Modal { since_ms } => unsafe { modal(&mut st, player, ppos, since_ms, now) },
        Phase::StageModeModal { since_ms } => unsafe {
            stage_mode_modal(&mut st, player, ppos, since_ms, now)
        },
        Phase::Ready { .. } => unsafe { ready(&mut st, &t, player, ppos, now) },
        Phase::ShiftSwapModal { since_ms } => unsafe {
            shift_swap_modal(&mut st, ppos, since_ms, now)
        },
        Phase::Running {
            since_ms,
            tasked_ms,
        } => unsafe { running(&mut st, player, ppos, since_ms, tasked_ms, now) },
        Phase::Walking { .. } | Phase::Dancing { .. } => unsafe {
            on_stage(&mut st, &t, player, ppos, now)
        },
    }
}

/// Logs why the pole prompt is (not) showing, once per change.
fn log_idle(st: &mut Show, reason: &'static str) {
    if st.idle_reason != reason {
        st.idle_reason = reason;
        tracing::info!("intimacy[lucia_stage]: in a club as Jason: {reason}");
    }
}

fn disarm(now: u64) {
    ARMED.store(false, Ordering::Release);
    NEXT_IDLE_CHECK_MS.store(now + IDLE_CHECK_MS, Ordering::Release);
}

unsafe fn idle(st: &mut Show, player: usize, ppos: Vec3, now: u64) {
    let venue = strip_club::detect_current_club_venue(ppos);
    let lucia = find_lucia(player, ppos);
    let reason = if rva::ped_current_vehicle(player).is_some() {
        "Jason is in a vehicle"
    } else if crate::is_scene_active() {
        "a scene is running"
    } else if native_ui::is_modal_open() {
        "a modal is open"
    } else if venue.is_none() {
        "not in a supported club"
    } else if lucia.is_none() {
        "Lucia is not within 15 m"
    } else {
        ""
    };
    let lucia = lucia.filter(|_| reason.is_empty());
    let Some((lucia, v)) = lucia.zip(venue) else {
        if venue.is_some() {
            log_idle(st, reason);
        }
        apply_prompts(st, (None, None, None));
        disarm(now);
        return;
    };
    ARMED.store(true, Ordering::Release);
    log_idle(st, "prompt shown");
    apply_prompts(st, (Some("Ask Lucia to Clock In"), None, None));
    if prompt::poll_escort_triggered().0 {
        unsafe { open_clock_in(st, lucia, v, ppos, now) };
    }
}

unsafe fn open_clock_in(st: &mut Show, lucia: usize, venue: usize, ppos: Vec3, now: u64) {
    st.lucia = lucia;
    st.venue = Some(venue);
    st.interior = rva::get_interior_at_coords(ppos);
    st.pole = None;
    apply_prompts(st, (None, None, None));
    native_ui::open_club_clockin_modal(strip_club::CLUB_VENUES[venue].name);
    st.phase = Phase::Modal { since_ms: now };
    tracing::info!(
        "intimacy[lucia_stage]: clock-in modal at {} lucia={lucia:#x}",
        strip_club::CLUB_VENUES[venue].name
    );
}

unsafe fn modal(st: &mut Show, player: usize, ppos: Vec3, since_ms: u64, now: u64) {
    let choice = native_ui::take_club_clockin_choice();
    let outfit = match choice {
        Some(KitchenChoice::Bikini) => Outfit::StageLingerie,
        Some(KitchenChoice::Nude) => Outfit::KeepCurrent,
        Some(KitchenChoice::Decline) => {
            reset_shift(st);
            return;
        }
        None => {
            let age = now.saturating_sub(since_ms);
            if age > MODAL_TIMEOUT_MS || (age > 3_000 && !native_ui::is_modal_open()) {
                reset_shift(st);
            }
            return;
        }
    };
    let Some(venue) = st.venue else {
        reset_shift(st);
        return;
    };
    let lucia = st.lucia;
    if !usable(lucia) {
        toast("STAGE SHOW", "Lucia is not here");
        reset_shift(st);
        return;
    }
    st.outfit = outfit;
    st.strip = Strip::Clothed;
    st.hype = HYPE_START;
    st.tips_usd = 0;
    st.tips = 0;
    st.crowd.clear();
    set_crowd_registry(&st.crowd);
    st.ground_return = None;
    st.next_tip_ms = 0;
    st.next_recruit_ms = now;
    st.left_club_ms = 0;
    st.reapply_lingerie_ms = 0;
    st.swap_target = None;
    st.swapped_out = None;
    st.dismissed.clear();
    unsafe {
        st.regroup = rva::get_ped_group_index_locked(player)
            .is_some_and(|g| rva::is_ped_in_group_of_locked(lucia, &g, false));
        if st.regroup {
            // Clear `NeverLeavesGroup` before detaching: otherwise the native companion follow AI
            // re-engages as soon as Jason moves away and walks Lucia off the stage.
            if let Some(g) = rva::get_ped_group_index_locked(player) {
                rva::set_ped_never_leaves_group_locked(lucia, &g, false);
            }
            rva::remove_ped_from_group_locked(lucia);
        }
        // CLEAR_PED_SECONDARY_TASK (0x044F_75D0) does NOT touch the primary task tree where the
        // game's companion "follow Jason" locomotion lives; clear both trees when taking Lucia
        // off the companion AI for the stage show.
        clear_ped_tasks_primary_locked(lucia, true, true, true, true);
        rva::set_ped_blocking_non_temp_events_locked(lucia, true);
        rva::request_named_ptfx_asset_locked(strip_club::PTFX_ASSET_ANM_PAPER);
        for c in strip_club::CROWD_RAIN_CLIPS {
            let dh = joaat32(c.dict);
            if rva::does_anim_dict_exist_locked(dh) {
                rva::request_anim_dict_locked(dh);
            }
        }
    }
    if outfit == Outfit::StageLingerie {
        undress::request_strip(lucia, StripLevel::StageLingerie, true);
    }
    // Same two-step clock-in as Lucia's own shift: outfit -> stage mode -> on-shift floor.
    // Nothing walks Lucia to a stage until Jason explicitly picks a spot or a dancer.
    match strip_club::venue_stage_mode(strip_club::CLUB_VENUES[venue].id) {
        strip_club::VenueStageMode::AskPlayer => {
            st.clear_stage_dancers = false;
            st.stage_mode_pending = true;
            native_ui::open_club_stage_mode_modal(false);
            st.phase = Phase::StageModeModal { since_ms: now };
        }
        strip_club::VenueStageMode::AlwaysWithColleagues => {
            st.clear_stage_dancers = false;
            st.phase = Phase::Ready { since_ms: now };
        }
        strip_club::VenueStageMode::AlwaysSolo => {
            st.clear_stage_dancers = true;
            unsafe { sweep_stage_dancers(st, player, ppos, venue, now) };
            st.phase = Phase::Ready { since_ms: now };
        }
    }
    ARMED.store(true, Ordering::Release);
    tracing::info!(
        "intimacy[lucia_stage]: clocked in ({outfit:?}, mode={}) at {}, Jason at ({:.1},{:.1},{:.1}), regroup={}",
        if st.clear_stage_dancers {
            "my stage"
        } else {
            "with colleagues"
        },
        strip_club::CLUB_VENUES[venue].name,
        ppos.x,
        ppos.y,
        ppos.z,
        st.regroup
    );
}

/// The `With Colleagues` / `My Stage (Clear Stage)` choice after Jason's clock-in; identical to
/// `strip_club::handle_club_stage_mode_prompt`, but Lucia stays on shift instead of on stage.
unsafe fn stage_mode_modal(st: &mut Show, player: usize, ppos: Vec3, since_ms: u64, now: u64) {
    apply_prompts(st, (None, None, None));
    if st.stage_mode_pending && !native_ui::is_modal_open() {
        native_ui::open_club_stage_mode_modal(false);
    }
    let Some(choice) = native_ui::take_club_stage_mode_choice() else {
        if now.saturating_sub(since_ms) > MODAL_TIMEOUT_MS {
            st.stage_mode_pending = false;
            st.clear_stage_dancers = false;
            st.phase = Phase::Ready { since_ms: now };
        }
        return;
    };
    st.stage_mode_pending = false;
    match choice {
        KitchenChoice::Bikini => {
            st.clear_stage_dancers = true;
            if let Some(venue) = st.venue {
                unsafe { sweep_stage_dancers(st, player, ppos, venue, now) };
            }
            tracing::info!("intimacy[lucia_stage]: stage mode = my stage (clear stage)");
        }
        KitchenChoice::Decline => {
            st.clear_stage_dancers = false;
            tracing::info!("intimacy[lucia_stage]: stage mode = with colleagues");
        }
        KitchenChoice::Nude => {}
    }
    st.phase = Phase::Ready { since_ms: now };
}

/// Lucia is clocked in and waiting. Jason picks a stage spot (near a pole / cage / sky stage) or
/// target-locks a female dancer to swap shifts with her; pressing B clocks her out.
unsafe fn ready(st: &mut Show, t: &StageTuning, player: usize, ppos: Vec3, now: u64) {
    let Some(venue) = st.venue else {
        reset_shift(st);
        return;
    };
    if !usable(st.lucia) {
        toast("STAGE SHOW", "Lucia is not here");
        unsafe { end_show(st, now, "Lucia is gone", false) };
        return;
    }
    let inside = rva::get_interior_at_coords(ppos) == st.interior
        && strip_club::detect_current_club_venue(ppos) == Some(venue);
    if !inside {
        if st.left_club_ms == 0 {
            st.left_club_ms = now;
        }
        if left_club(st.left_club_ms, now) {
            unsafe { end_show(st, now, "Jason left the club", false) };
            return;
        }
    } else {
        st.left_club_ms = 0;
    }
    ARMED.store(true, Ordering::Release);
    static LAST_CLOCKOUT_DIAG_MS: AtomicU64 = AtomicU64::new(0);
    if now.saturating_sub(LAST_CLOCKOUT_DIAG_MS.load(Ordering::Relaxed)) >= 2_500 {
        LAST_CLOCKOUT_DIAG_MS.store(now, Ordering::Relaxed);
        let (desired, label, id, action, allow_lock, triggered) =
            crate::ui::vise_bridge::diagnostic_managed_prompt(
                crate::ui::vise_bridge::ManagedPrompt::EscortCancel,
            );
        tracing::debug!(
            "intimacy[clockout-diag]: desired={desired:?} label={label:?} id={id} action={action:#010x} allow_lock={allow_lock} triggered={triggered} lock_blocked={} scene={}",
            crate::followup_lock_blocked(),
            crate::is_scene_active()
        );
    }
    // Never clear the prompts unconditionally at the top of `ready()`: every branch below sets
    // the exact prompt tuple it wants, and a transient `(None, None, None)` here would clear the
    // trigger latches the VISE UI pump captured between frames, swallowing Jason's clock-out key.
    if crate::is_scene_active() || native_ui::is_modal_open() {
        apply_prompts(st, (None, None, None));
        target::release_entry(target::TargetedOwner::LuciaStage);
        return;
    }
    // Locked female dancer -> "Have Lucia Join This Dancer" (same targeted channel as Lucia's own
    // "Dance with Her or Swap Shift", but owned by LuciaStage so Jason's perspective stays distinct).
    let swap = if inside {
        unsafe { ready_swap_target(st, ppos, now) }
    } else {
        None
    };
    if let Some(swap) = swap {
        // B ("Ask Lucia to Clock Out") is shown while a dancer is target-locked too. Consume it
        // on this early-return path as well, otherwise pressing B with a dancer under the reticle
        // leaves the trigger latched and Jason's clock-out request does nothing.
        let (_, _, p_cancel) = prompt::poll_escort_triggered();
        if p_cancel {
            unsafe { end_show(st, now, "clocked out by Jason", false) };
            return;
        }
        if st.swap_target != Some(swap) {
            // A new dancer under the reticle: drop any stale trigger from StreetFlirt / a prior
            // target before showing the Y dancer-interaction entry.
            crate::ui::vise_bridge::clear_targeted_prompt_triggered();
        }
        st.swap_target = Some(swap);
        apply_prompts(st, (None, None, Some("Ask Lucia to Clock Out")));
        let label = if swap.duet {
            "Have Lucia Join This Dancer"
        } else {
            "Have Lucia Swap Shift with Her"
        };
        target::show_entry(target::TargetedOwner::LuciaStage, Some(label));
        if target::consume_entry(target::TargetedOwner::LuciaStage) {
            target::release_entry(target::TargetedOwner::LuciaStage);
            if swap.duet {
                // Only authored paired routines need the "Dance Together / Swap Shift" choice.
                native_ui::open_club_shift_swap_modal();
                st.phase = Phase::ShiftSwapModal { since_ms: now };
                tracing::info!(
                    "intimacy[lucia_stage]: dancer choice modal for dancer={:#x} dance={:?} duet=true",
                    swap.ped,
                    swap.dance
                );
            } else {
                // No paired routine at this spot: Y already means "Swap Shift with Her", so take
                // over her stage spot directly without a secondary menu.
                let (ped, dance, slot) = (swap.ped, swap.dance, swap.captured_id);
                tracing::info!(
                    "intimacy[lucia_stage]: direct shift swap for dancer={ped:#x} dance={dance:?} slot={slot:?}"
                );
                unsafe { begin_shift_swap_show(st, ppos, swap, now) };
            }
            return;
        }
        // Y belongs to the targeted dancer prompt; hold back the stage-performance primary.
        apply_prompts(st, (None, None, Some("Ask Lucia to Clock Out")));
        return;
    }
    st.swap_target = None;
    target::release_entry(target::TargetedOwner::LuciaStage);

    let near_stage = if inside {
        nearby_stage_spot(st, t, player, ppos, venue, now)
    } else {
        None
    };
    apply_prompts(
        st,
        (
            near_stage.as_ref().map(|(_, label)| *label),
            None,
            Some("Ask Lucia to Clock Out"),
        ),
    );
    let (p_primary, _, p_cancel) = prompt::poll_escort_triggered();
    // With no stage spot to pick, the Y/F context key has no other job while Lucia is waiting
    // on shift. Accept it as clock-out as well so the visible key always ends the shift.
    if p_cancel || (p_primary && near_stage.is_none()) {
        unsafe { end_show(st, now, "clocked out by Jason", false) };
        return;
    }
    if p_primary && let Some((pole, label)) = near_stage {
        unsafe { begin_stage_show(st, pole, label, now) };
    }
}

/// Resolve a female stage dancer under Jason's target lock for a Lucia shift swap.
unsafe fn ready_swap_target(st: &Show, ppos: Vec3, now: u64) -> Option<SwapTarget> {
    if st.clear_stage_dancers {
        return None;
    }
    let venue = st.venue?;
    let target = unsafe { target::resolve_native_target_locked() }?;
    let ped = target.ped;
    if ped == st.lucia
        || !usable(ped)
        || !rva::is_ped_female_human(ped)
        || rva::entity_handle(ped) != Some(target.handle)
        || rva::entity_handle(ped)
            .is_some_and(|h| st.dismissed.iter().any(|&(p, until)| p == h && now < until))
        || st.swapped_out.as_ref().is_some_and(|d| d.ped == ped)
    {
        return None;
    }
    let tpos = rva::entity_world_pos(ped)?;
    let dist = ppos.dist_2d(tpos);
    if !(0.35..=strip_club::PATRON_OFFER_RANGE_M).contains(&dist) || (ppos.z - tpos.z).abs() > 1.8 {
        return None;
    }
    let v = &strip_club::CLUB_VENUES[venue];
    let club_floor_z = v.main_floor_ped_z.unwrap_or(ppos.z);
    let mut anchors = strip_club::CAPTURED_STAGE_POLES
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();
    anchors.extend_from_slice(v.stage_poles);
    let cz = rva::ped_cz_staff_roster_hash_native(ped).unwrap_or(0);
    if !strip_club::is_swap_stage_dancer_ped(v, ped, tpos, cz, club_floor_z, &anchors) {
        return None;
    }
    let captured = strip_club::captured_dancers::identify_live(v.id, ped, tpos);
    tracing::debug!(
        "intimacy[lucia_stage]: swap candidate ped={ped:#x} pos=({:.2},{:.2},{:.2}) slot={:?} dance={:?}",
        tpos.x,
        tpos.y,
        tpos.z,
        captured.map(|d| d.id),
        captured.map(|d| d.dance())
    );
    let spot = captured.map_or(tpos, |d| d.stage_stand);
    Some(SwapTarget {
        ped,
        handle: target.handle,
        spot,
        yaw: captured.map_or_else(|| rva::entity_yaw(ped), |d| d.stage_yaw),
        dance: captured.map_or_else(
            || strip_club::shift_swap_dance_for(v.id, tpos),
            |d| d.dance(),
        ),
        pole: captured.and_then(|d| d.pole),
        captured_id: captured.map(|d| d.id),
        duet: strip_club::duet::has_duet_routine(v.id, spot),
    })
}

/// Confirm/cancel Jason's "Dance Together" / "Swap Shift" dialog for a locked dancer.
unsafe fn shift_swap_modal(st: &mut Show, ppos: Vec3, since_ms: u64, now: u64) {
    apply_prompts(st, (None, None, None));
    if !native_ui::is_modal_open() {
        let duet = st.swap_target.as_ref().is_some_and(|s| s.duet);
        if duet {
            native_ui::open_club_shift_swap_modal();
        } else if let Some(swap) = st.swap_target.take() {
            unsafe { begin_shift_swap_show(st, ppos, swap, now) };
            return;
        }
    }
    let choice = native_ui::take_club_shift_swap_choice();
    match choice {
        Some(KitchenChoice::Bikini) => {
            if let Some(swap) = st.swap_target.take() {
                unsafe { begin_shift_swap_show(st, ppos, swap, now) };
                return;
            }
            st.phase = Phase::Ready { since_ms: now };
        }
        Some(KitchenChoice::Nude) => {
            if let Some(swap) = st.swap_target.take()
                && swap.duet
            {
                unsafe { begin_duet_show(st, ppos, swap, now) };
                return;
            }
            st.phase = Phase::Ready { since_ms: now };
        }
        Some(KitchenChoice::Decline) => {
            st.swap_target = None;
            st.phase = Phase::Ready { since_ms: now };
        }
        None => {
            if now.saturating_sub(since_ms) > MODAL_TIMEOUT_MS {
                st.swap_target = None;
                st.phase = Phase::Ready { since_ms: now };
            }
        }
    }
}

/// Starts a paired "Dance Together" routine with the locked dancer: she stays on stage, Lucia is
/// placed opposite/beside her, and both play the same paired cages or synced twerk moves.
unsafe fn begin_duet_show(st: &mut Show, ppos: Vec3, swap: SwapTarget, now: u64) {
    if !usable(swap.ped) || rva::entity_handle(swap.ped) != Some(swap.handle) {
        toast("STAGE SHOW", "She is not here");
        st.phase = Phase::Ready { since_ms: now };
        return;
    }
    let Some(venue) = st.venue else {
        st.phase = Phase::Ready { since_ms: now };
        return;
    };
    let v = &strip_club::CLUB_VENUES[venue];
    let layout = strip_club::duet::duet_layout(v.id, swap.spot, swap.yaw);
    let club_floor_z = v.main_floor_ped_z.unwrap_or(ppos.z);
    let interior = rva::get_interior_at_coords(swap.spot);
    let ground_return = rva::entity_world_pos(st.lucia);
    unsafe {
        rva::set_entity_coords_locked(swap.ped, swap.spot, swap.yaw);
        rva::set_ped_blocking_non_temp_events_locked(swap.ped, true);
        if layout.kind == strip_club::duet::DuetKind::Stage {
            // Our synced twerk task replaces her native scenario animation.
            clear_ped_tasks_primary_locked(swap.ped, true, true, true, true);
        }
        clear_ped_tasks_primary_locked(st.lucia, true, true, true, true);
        rva::set_entity_coords_locked(st.lucia, layout.stand, layout.yaw);
    }
    st.duet_partner = Some(DuetPartner {
        ped: swap.ped,
        handle: swap.handle,
        kind: layout.kind,
    });
    st.ground_return = ground_return;
    let pole = Pole {
        kind: Spot::Duet {
            partner: swap.ped,
            stand: layout.stand,
            yaw: layout.yaw,
            spot: layout.spot,
            floor_z: layout.floor_z,
            kind: layout.kind,
        },
        pos: layout.spot,
        floor_z: layout.floor_z,
        club_floor_z,
        interior,
        venue,
        prompt_radius_m: stage_prompt_radius(venue),
    };
    st.pole = Some(pole);
    st.slots = strip_club::compute_crowd_watch_slots(pole.pos, pole.floor_z, pole.club_floor_z);
    st.hype = HYPE_START;
    st.tips_usd = 0;
    st.tips = 0;
    st.crowd.clear();
    set_crowd_registry(&st.crowd);
    st.next_tip_ms = 0;
    st.next_recruit_ms = now;
    st.left_club_ms = 0;
    st.reapply_lingerie_ms = 0;
    st.step_idx = 0;
    st.big_stage = None;
    st.active_anim = None;
    st.phase = Phase::Dancing {
        move_idx: 0,
        state: MoveState::Loading { since_ms: now },
    };
    ARMED.store(true, Ordering::Release);
    tracing::info!(
        "intimacy[lucia_stage]: dance together at {} {:?} ({:.2},{:.2},{:.2}) dancer={:#x} kind={:?} Jason=({:.1},{:.1},{:.1})",
        v.name,
        pole.kind.word(),
        layout.stand.x,
        layout.stand.y,
        layout.stand.z,
        swap.ped,
        layout.kind,
        ppos.x,
        ppos.y,
        ppos.z
    );
}

/// Starts Lucia's show at the spot Jason chose (walking there first).
unsafe fn begin_stage_show(st: &mut Show, pole: Pole, label: &'static str, now: u64) {
    let venue = pole.venue;
    // Delights' big stage has three physical brass poles sharing one native 6-step `.zas` loop;
    // entering from any of them starts the corresponding flourish instead of a single-pole clip.
    let big_stage = escort::delights_big_stage_start_step(pole.pos);
    st.big_stage = big_stage;
    st.pole = Some(pole);
    st.ground_return = None;
    st.next_tip_ms = 0;
    st.next_recruit_ms = now;
    st.left_club_ms = 0;
    st.reapply_lingerie_ms = 0;
    st.slots = strip_club::compute_crowd_watch_slots(pole.pos, pole.floor_z, pole.club_floor_z);
    // The club's own dancer on this pole steps off (Lucia's shift clears the stage the same way).
    let mut dancers = Vec::new();
    rva::for_each_live_ped(rva::local_player_ped().unwrap_or(0), |ped, pos, _| {
        if pole.kind == Spot::Pole
            && ped != st.lucia
            && !rva::is_lucia_ped(ped)
            && rva::is_ped_female_human(ped)
            && pos.dist_2d(pole.pos) <= 1.2
            && (pos.z - PED_HALF_HEIGHT - pole.floor_z).abs() <= 0.6
        {
            dancers.push(ped);
        }
    });
    for ped in dancers {
        let ok = rva::dismiss_ambient_ped_native(ped);
        tracing::info!("intimacy[lucia_stage]: club dancer {ped:#x} leaves the pole ok={ok}");
    }
    if let Spot::Cage { partner, .. } = pole.kind {
        unsafe { rva::set_ped_blocking_non_temp_events_locked(partner, true) };
    }
    unsafe { walk_to_spot(st.big_stage, st, pole) };
    st.phase = Phase::Walking {
        since_ms: now,
        tasked_ms: now,
    };
    tracing::info!(
        "intimacy[lucia_stage]: '{label}' at {} {} ({:.2},{:.2},{:.2}) big_stage={big_stage:?}",
        strip_club::CLUB_VENUES[venue].name,
        pole.kind.word(),
        pole.pos.x,
        pole.pos.y,
        pole.pos.z
    );
}

/// Stashes the swapped-out colleague, puts Lucia in her exact spot, and starts that spot's
/// routine without walking (same transition as `strip_club`'s shift swap, from Jason's view).
unsafe fn begin_shift_swap_show(st: &mut Show, ppos: Vec3, swap: SwapTarget, now: u64) {
    if !usable(swap.ped) || rva::entity_handle(swap.ped) != Some(swap.handle) {
        toast("STAGE SHOW", "She is not here");
        st.phase = Phase::Ready { since_ms: now };
        return;
    }
    let Some(venue) = st.venue else {
        st.phase = Phase::Ready { since_ms: now };
        return;
    };
    let v = &strip_club::CLUB_VENUES[venue];
    let club_floor_z = v.main_floor_ped_z.unwrap_or(ppos.z);
    let interior = rva::get_interior_at_coords(swap.spot);
    let ground_return = rva::entity_world_pos(st.lucia);
    // A swapped-out dancer's ped-centre coordinate sits ~0.4 m off the physical brass pole.
    // Resolve the real pole with the same probe as our empty-stage spot so Lucia's hands grip it.
    let (pole_pos, floor_z) = if swap.dance == strip_club::ShiftSwapDance::Pole {
        if let Some(p) = swap.pole {
            (p, p.z - PED_HALF_HEIGHT)
        } else {
            let cached = st.poles.iter().find(|(vi, s, p)| {
                *vi == venue
                    && (s.dist_2d(swap.spot) < 0.6
                        || p.is_some_and(|(c, _)| c.dist_2d(swap.spot) < 0.9))
            });
            match cached {
                Some(&(_, _, Some(p))) => p,
                _ => {
                    probe_pole_near(swap.spot).unwrap_or((swap.spot, swap.spot.z - PED_HALF_HEIGHT))
                }
            }
        }
    } else {
        (swap.spot, swap.spot.z - PED_HALF_HEIGHT)
    };
    let mut restore_anims = Vec::new();
    unsafe {
        if let Some(anims) = rva::active_scripted_anim_hashes_locked(swap.ped) {
            restore_anims.extend(anims);
        }
        if let Some(pair) = rva::current_anim_play_hashes_locked(swap.ped)
            && !restore_anims.contains(&pair)
        {
            restore_anims.push(pair);
        }
        let stash_pos = strip_club::shift_swap_stash_pos(swap.spot, swap.yaw);
        clear_ped_tasks_primary_locked(swap.ped, true, true, true, true);
        rva::set_entity_coords_locked(swap.ped, stash_pos, swap.yaw);
        rva::set_entity_collision_locked(swap.ped, false);
        rva::set_ped_visible_locked(swap.ped, false);
        rva::freeze_entity_locked(swap.ped, true);
        clear_ped_tasks_primary_locked(st.lucia, true, true, true, true);
        // A captured brass-pole dancer's probed cylinder is authoritative for Lucia's grip.
        let lucia_spot = if swap.dance == strip_club::ShiftSwapDance::Pole {
            pole_pos
        } else {
            swap.spot
        };
        rva::set_entity_coords_locked(st.lucia, lucia_spot, swap.yaw);
    }
    st.swapped_out = Some(SwappedOut {
        ped: swap.ped,
        handle: swap.handle,
        spot: swap.spot,
        yaw: swap.yaw,
        restore_anims,
    });
    st.ground_return = ground_return;
    let kind = match swap.dance {
        strip_club::ShiftSwapDance::Pole => Spot::Pole,
        // CageStage and StageFloor both use the solo twerk move bank at the calibrated spot.
        strip_club::ShiftSwapDance::CageStage | strip_club::ShiftSwapDance::StageFloor => {
            Spot::CageSolo {
                stand: swap.spot,
                yaw: swap.yaw,
            }
        }
        strip_club::ShiftSwapDance::Nine1NineStage => Spot::SkyStage {
            stand: swap.spot,
            yaw: swap.yaw,
            base: Vec3::new(swap.spot.x, swap.spot.y, club_floor_z + PED_HALF_HEIGHT),
        },
    };
    let pole = Pole {
        kind,
        pos: pole_pos,
        floor_z,
        club_floor_z,
        interior,
        venue,
        prompt_radius_m: stage_prompt_radius(venue),
    };
    st.pole = Some(pole);
    st.slots = strip_club::compute_crowd_watch_slots(pole.pos, pole.floor_z, pole.club_floor_z);
    st.hype = HYPE_START;
    st.next_tip_ms = 0;
    st.next_recruit_ms = now;
    st.left_club_ms = 0;
    st.reapply_lingerie_ms = 0;
    st.step_idx = 0;
    // A shift-swap target on any of Delights' three big-stage poles starts the native 6-step
    // three-pole loop from that pole's flourish step, matching Lucia's own shift-swap path.
    let big_stage = if swap.dance == strip_club::ShiftSwapDance::Pole {
        escort::delights_big_stage_start_step(pole_pos)
    } else {
        None
    };
    st.big_stage = big_stage;
    st.active_anim = None;
    st.phase = Phase::Dancing {
        move_idx: big_stage.unwrap_or(0),
        state: MoveState::Loading { since_ms: now },
    };
    ARMED.store(true, Ordering::Release);
    tracing::info!(
        "intimacy[lucia_stage]: shift swap at {} {} ({:.2},{:.2},{:.2}) pole=({:.2},{:.2},{:.2}) floor_z={:.2} big_stage={big_stage:?} dancer={:#x} dance={:?} Jason=({:.1},{:.1},{:.1})",
        v.name,
        pole.kind.word(),
        swap.spot.x,
        swap.spot.y,
        swap.spot.z,
        pole.pos.x,
        pole.pos.y,
        pole.pos.z,
        floor_z,
        swap.ped,
        swap.dance,
        ppos.x,
        ppos.y,
        ppos.z
    );
}

/// Release the scenario-blocking AABBs registered for Jason's exclusive stage.
unsafe fn release_block_areas(st: &mut Show) {
    for (h, _, _) in std::mem::take(&mut st.block_areas) {
        if h >= 0 {
            rva::remove_scenario_blocking_area_native(h);
        }
    }
}

/// Jason's "My Stage (Clear Stage)" sweep: delete **exactly** whoever currently occupies one of
/// the 4 Delights / 3 Jack of Hearts captured stage slots (original colleagues or their rotation-
/// shift replacements, identified by outfit signature or calibrated raised-stage slot), then block
/// their exact scenario respawn clusters so the stage stays clear. Dedup is keyed by entity handle
/// because the game reuses ped pointers.
unsafe fn sweep_stage_dancers(st: &mut Show, player: usize, ppos: Vec3, venue: usize, now: u64) {
    let club_int = rva::get_interior_at_coords(ppos);
    if club_int == 0 {
        return;
    }
    let v = &strip_club::CLUB_VENUES[venue];
    let club_floor_z = v.main_floor_ped_z.unwrap_or(ppos.z);
    st.dismissed.retain(|&(_, until)| now < until);
    if strip_club::captured_dancers::for_venue(v.id).count() == 0 {
        return;
    }
    let mut found: Vec<(u8, usize, u32, Vec3, u32)> = Vec::new();
    rva::for_each_live_ped(player, |ped, pos, _| {
        if let Some(d) = strip_club::captured_dancers::identify_live(v.id, ped, pos)
            && let Some(handle) = rva::entity_handle(ped)
            && !st.dismissed.iter().any(|&(h, _)| h == handle)
            && st.swapped_out.as_ref().is_none_or(|s| s.ped != ped)
        {
            let cz = rva::ped_cz_staff_roster_hash_native(ped).unwrap_or(0);
            found.push((d.id, ped, handle, pos, cz));
        }
    });
    found.sort_by_key(|&(id, ..)| id);
    for (id, ped, handle, pos, cz) in found {
        if cz != 0 {
            rva::clear_cz_group_alert_native(cz);
        }
        st.dismissed.push((handle, now.saturating_add(20_000)));
        let ok = rva::dismiss_ambient_ped_native(ped);
        tracing::info!(
            "intimacy[lucia_stage]: cleared captured stage dancer #{id} ped={ped:#x} handle={handle:#x} at ({:.2},{:.2},{:.2}) cz={cz:#x} ok={ok}",
            pos.x,
            pos.y,
            pos.z
        );
    }
    for (bmin, bmax) in strip_club::captured_dancers::respawn_block_boxes(v.id, club_floor_z) {
        if st.block_areas.len() >= 4
            || st
                .block_areas
                .iter()
                .any(|&(_, lo, hi)| lo == bmin && hi == bmax)
        {
            continue;
        }
        let h = rva::add_scenario_blocking_area_native(bmin, bmax);
        if h >= 0 {
            st.block_areas.push((h, bmin, bmax));
            tracing::info!(
                "intimacy[lucia_stage]: registered captured-dancer respawn blocker handle={h} min=({:.2},{:.2},{:.2}) max=({:.2},{:.2},{:.2})",
                bmin.x,
                bmin.y,
                bmin.z,
                bmax.x,
                bmax.y,
                bmax.z
            );
        }
    }
}

/// Restore a colleague stashed for a shift swap (mirrors `strip_club::restore_swapped_dancer`).
unsafe fn restore_swapped_out(st: &mut Show) {
    let Some(swapped) = st.swapped_out.take() else {
        return;
    };
    if !rva::is_ped_live(swapped.ped) || rva::entity_handle(swapped.ped) != Some(swapped.handle) {
        return;
    }
    unsafe {
        clear_ped_tasks_primary_locked(swapped.ped, true, true, true, true);
        for (dict, clip) in &swapped.restore_anims {
            if rva::does_anim_dict_exist_locked(*dict) {
                rva::request_anim_dict_locked(*dict);
                if rva::has_anim_dict_loaded_locked(*dict)
                    && rva::get_anim_clip_locked(*dict, *clip) != 0
                {
                    let _ = rva::task_scripted_anim_locked(
                        swapped.ped,
                        *dict,
                        *clip,
                        -1,
                        1,
                        0,
                        0.28,
                        0.35,
                    );
                }
            }
        }
        rva::freeze_entity_locked(swapped.ped, false);
        rva::set_ped_visible_locked(swapped.ped, true);
        rva::set_entity_collision_locked(swapped.ped, true);
        rva::set_entity_coords_locked(swapped.ped, swapped.spot, swapped.yaw);
    }
    tracing::info!(
        "intimacy[lucia_stage]: restored swapped-out dancer {:#x} at ({:.2},{:.2},{:.2})",
        swapped.ped,
        swapped.spot.x,
        swapped.spot.y,
        swapped.spot.z
    );
}

fn reset_shift(st: &mut Show) {
    unsafe { release_block_areas(st) };
    st.phase = Phase::Idle;
    st.step_idx = 0;
    st.big_stage = None;
    st.active_anim = None;
    st.pole = None;
    st.scanned = None;
    st.venue = None;
    st.clear_stage_dancers = false;
    st.stage_mode_pending = false;
    st.swap_target = None;
    st.scanned = None;
    if let Some(duet) = st.duet_partner.take() {
        strip_club::duet::release_partner(duet.ped, duet.handle, duet.kind);
    }
    target::release_entry(target::TargetedOwner::LuciaStage);
}

/// Where she stands for move `idx`.
fn stand_for(pole: Pole, lucia_pos: Vec3, mv: escort::NativeDanceMove) -> (Vec3, f32) {
    let (stand, yaw, _, _) =
        escort::compute_pole_transforms_live(pole.pos, pole.floor_z, lucia_pos, mv);
    (
        Vec3::new(stand.x, stand.y, pole.floor_z + PED_HALF_HEIGHT),
        yaw,
    )
}

/// Where she walks to, its heading, and how close counts as there.
fn walk_target(big_stage: Option<usize>, pole: Pole, lucia_pos: Vec3) -> (Vec3, f32, f32) {
    match pole.kind {
        Spot::Pole => {
            if let Some(step) = big_stage {
                // Big-stage clips use `EXTRACT_INITIAL_OFFSET` under the fixed native `.zas`
                // transform, so walk to the entry flourish's authored mover position.
                let mover = escort::big_stage_step_mover_world(step, 0.0);
                (
                    Vec3::new(mover.x, mover.y, pole.floor_z + PED_HALF_HEIGHT),
                    escort::DELIGHTS_BIG_STAGE_NATIVE_YAW,
                    0.6,
                )
            } else {
                let (stand, yaw) = stand_for(pole, lucia_pos, escort::POLE_MOVES[0]);
                (stand, yaw, 0.6)
            }
        }
        Spot::Cage { stand, yaw, .. } | Spot::CageSolo { stand, yaw } => (stand, yaw, 0.6),
        Spot::Duet { stand, yaw, .. } => (stand, yaw, 0.6),
        // The platform cannot be walked to: its foot, as near as the navmesh gets.
        Spot::SkyStage { yaw, base, .. } => (base, yaw, 3.0),
    }
}

unsafe fn walk_to_spot(big_stage: Option<usize>, st: &mut Show, pole: Pole) {
    let Some(lpos) = rva::entity_world_pos(st.lucia) else {
        return;
    };
    let (to, yaw, near) = walk_target(big_stage, pole, lpos);
    let ok = unsafe {
        rva::task_follow_nav_mesh_to_coord_locked(st.lucia, to, 1.4, -1, near * 0.5, yaw)
    };
    tracing::info!(
        "intimacy[lucia_stage]: Lucia walks to the {} ({:.1} m) tasked={ok}",
        pole.kind.word(),
        lpos.dist(to)
    );
}

/// She is there: the cage puts her exactly on her spot, the sky stage puts her up on it.
unsafe fn arrive(st: &mut Show, pole: Pole) {
    let lucia = st.lucia;
    match pole.kind {
        Spot::Pole => {}
        Spot::Cage { stand, yaw, .. }
        | Spot::CageSolo { stand, yaw }
        | Spot::Duet { stand, yaw, .. } => unsafe {
            clear_ped_tasks_primary_locked(lucia, true, true, true, true);
            rva::set_entity_coords_locked(lucia, stand, yaw);
        },
        Spot::SkyStage { stand, yaw, .. } => unsafe {
            st.ground_return = rva::entity_world_pos(lucia);
            clear_ped_tasks_primary_locked(lucia, true, true, true, true);
            rva::set_entity_coords_locked(lucia, stand, yaw);
            tracing::info!(
                "intimacy[lucia_stage]: Lucia put up on the sky stage from {:?}",
                st.ground_return
            );
        },
    }
}

/// Stops move `idx` on her (and on the cage partner, for paired cage poses).
unsafe fn stop_move(st: &mut Show, pole: Pole, idx: usize) {
    let (dict, clip) = st.active_anim.take().unwrap_or_else(|| {
        let (dict, clip, _) = pole.kind.anim(idx);
        (dict, clip)
    });
    unsafe {
        if usable(st.lucia) {
            rva::stop_anim_task_locked(st.lucia, dict, clip, 0.35);
        }
        if let Some((partner, pdict)) = pole.kind.duet_partner(idx)
            && usable(partner)
        {
            rva::stop_anim_task_locked(partner, pdict, clip, 0.35);
        }
    }
}

/// Jason's "Next Pole Move" bank: the ordinary `POLE_MOVES` plus Delights' exclusive
/// 6-step three-pole loop as the final slot (mirrors `escort`'s F-cycle exclusivity).
fn pole_next_bank_len() -> usize {
    escort::POLE_MOVES.len() + 1
}

fn advance_pole_next(st: &mut Show, pole: Pole, move_idx: usize, lpos: Vec3) -> usize {
    if st.big_stage.is_some() {
        // Leave the dedicated loop, re-anchoring onto the nearest of its three real poles.
        let nearest = escort::delights_big_stage_nearest_pole(lpos);
        let anchor = escort::DELIGHTS_BIG_STAGE_POLES[nearest];
        if let Some(p) = &mut st.pole {
            p.pos = anchor;
            p.floor_z = escort::DELIGHTS_BIG_STAGE_NATIVE_ORIGIN.z;
        }
        st.big_stage = None;
        tracing::info!("intimacy[lucia_stage]: big stage next -> pole[{nearest}] ordinary move 0");
        return 0;
    }
    let next = (move_idx + 1) % pole_next_bank_len();
    if next == escort::POLE_MOVES.len() {
        if let Some(start) = escort::delights_big_stage_start_step(pole.pos) {
            st.big_stage = Some(start);
            tracing::info!(
                "intimacy[lucia_stage]: next -> big stage native loop start_step={start}"
            );
            return start;
        }
        return 0;
    }
    next
}

unsafe fn on_stage(st: &mut Show, t: &StageTuning, player: usize, ppos: Vec3, now: u64) {
    let Some(mut pole) = st.pole else {
        st.phase = Phase::Idle;
        return;
    };
    let lucia = st.lucia;
    if !usable(lucia) {
        unsafe { end_show(st, now, "Lucia is gone", false) };
        return;
    }
    // The story companion script can re-add Lucia to Jason's CPedGroup while he moves around the
    // club. Keep her detached every frame so its "follow leader" primary task cannot interrupt
    // her dance mid-clip.
    unsafe { detach_companion_follow_locked(st, player) };
    // Jason left the club: the only way the show ends on its own.
    let inside = rva::get_interior_at_coords(ppos) == pole.interior;
    if inside {
        st.left_club_ms = 0;
    } else if st.left_club_ms == 0 {
        st.left_club_ms = now;
    }
    if left_club(st.left_club_ms, now) {
        unsafe { end_show(st, now, "Jason left the club", true) };
        return;
    }
    // `near` gates only the three dance control prompts (next move / strip / stop) so Jason can
    // command them from outside the 919 railing. Keep the original tighter `hyped` radius for tip
    // bonuses so the economy is unchanged.
    let near = inside && jason_stage_control_reachable(ppos, &pole, t);
    let hyped = inside && ppos.dist_2d(pole.pos) <= pole.prompt_radius_m.max(t.hype_range_m);
    let dancing = matches!(st.phase, Phase::Dancing { .. });
    let primary = if dancing {
        Some(pole.kind.next_label())
    } else {
        None
    };
    // While on stage, B stops the dance only; clocking out is a separate on-shift-floor action.
    let want = if near {
        (
            primary,
            Some("Strip / Restore Outfit"),
            Some("Stop Dancing"),
        )
    } else {
        (None, None, None)
    };
    apply_prompts(st, want);
    let (p_next, p_strip, p_stop) = if near {
        prompt::poll_escort_triggered()
    } else {
        (false, false, false)
    };
    if p_stop {
        unsafe { stop_dancing(st, now) };
        return;
    }
    if p_strip {
        cycle_outfit(st, now);
    }
    if st.reapply_lingerie_ms != 0 && now >= st.reapply_lingerie_ms {
        st.reapply_lingerie_ms = 0;
        undress::request_strip(lucia, StripLevel::StageLingerie, true);
    }
    match st.phase {
        Phase::Walking {
            since_ms,
            tasked_ms,
        } => {
            let lpos = rva::entity_world_pos(lucia).unwrap_or(pole.pos);
            let (to, _, near_m) = walk_target(st.big_stage, pole, lpos);
            if lpos.dist_2d(to) <= near_m || now.saturating_sub(since_ms) >= WALK_TIMEOUT_MS {
                unsafe { arrive(st, pole) };
                st.step_idx = 0;
                st.active_anim = None;
                st.phase = Phase::Dancing {
                    move_idx: st.big_stage.unwrap_or(0),
                    state: MoveState::Loading { since_ms: now },
                };
            } else if now.saturating_sub(tasked_ms) >= WALK_RETASK_MS
                && !rva::is_ped_task_active(lucia, TASK_ID_CONTROL_MOVEMENT)
            {
                unsafe { walk_to_spot(st.big_stage, st, pole) };
                st.phase = Phase::Walking {
                    since_ms,
                    tasked_ms: now,
                };
            }
        }
        Phase::Dancing { move_idx, state } => {
            let state = if p_next {
                unsafe { stop_move(st, pole, move_idx) };
                let dpos = rva::entity_world_pos(lucia).unwrap_or(pole.pos);
                let next = advance_pole_next(st, pole, move_idx, dpos);
                pole = st.pole.unwrap_or(pole);
                st.phase = Phase::Dancing {
                    move_idx: next,
                    state: MoveState::Loading { since_ms: now },
                };
                None
            } else {
                Some(state)
            };
            let state = if let Some(state) = state {
                if unsafe { keep_on_stage(st, pole, move_idx, now) } {
                    // Native follow/scenario AI tried to pull her off stage: re-dispatch the SAME
                    // move so the routine does not visibly restart from move 0.
                    Some(MoveState::Loading { since_ms: now })
                } else {
                    Some(state)
                }
            } else {
                None
            };
            if let Some(state) = state {
                unsafe { step_move(st, t, pole, move_idx, state, now) };
            }
            unsafe { crowd_and_tips(st, t, player, pole, hyped, now) };
        }
        _ => {}
    }
}

/// The story companion script can re-add Lucia to Jason's `CPedGroup` (and re-arm
/// `NeverLeavesGroup`) while he walks around the club. Re-remove her every frame during a show;
/// `hand_back` restores the group when the shift ends.
unsafe fn detach_companion_follow_locked(st: &Show, player: usize) {
    if !st.regroup {
        return;
    }
    let Some(g) = (unsafe { rva::get_ped_group_index_locked(player) }) else {
        return;
    };
    unsafe { rva::set_ped_never_leaves_group_locked(st.lucia, &g, false) };
    if unsafe { rva::is_ped_in_group_of_locked(st.lucia, &g, false) } {
        let ok = unsafe { rva::remove_ped_from_group_locked(st.lucia) };
        tracing::debug!(
            "intimacy[lucia_stage]: re-detached Lucia from Jason's companion group ok={ok}"
        );
    }
}

/// Suppresses native companion / club-scenario AI that walks Lucia off the stage as soon as Jason
/// moves away. Re-asserts her stage spot and clears the intruding primary locomotion task so her
/// dance keeps running until Jason explicitly stops it.
unsafe fn keep_on_stage(st: &mut Show, pole: Pole, move_idx: usize, now: u64) -> bool {
    let lucia = st.lucia;
    let Some(lpos) = rva::entity_world_pos(lucia) else {
        return false;
    };
    // The native 6-step big-stage loop reaches across all three brass poles (~4.06 m span), so
    // the ordinary single-pole 1.9 m leash would falsely pull her off stage mid-transition.
    let off_stage = if st.big_stage.is_some() {
        !escort::delights_big_stage_contains(lpos)
    } else {
        // Low pole poses dip ~0.85 m below the standing ped Z (observed 3.20 m on a 3.09 m
        // deck), so -0.75 m treated a perfectly on-pole crouch as "off stage".
        lpos.dist_2d(pole.pos) > 1.9 || (lpos.z - PED_HALF_HEIGHT) < pole.floor_z - 1.15
    };
    let since_suppress = now.saturating_sub(st.last_suppress_ms);
    // The companion "follow Jason" task lives in the primary task tree (slots 0..6); checking only
    // slot 3 and only the secondary task tree left it running right through the dance animation.
    let native_follow = rva::is_ped_task_active_in_primary_tree(lucia, TASK_ID_CONTROL_MOVEMENT);
    if !off_stage && !native_follow {
        return false;
    }
    // Rate-limit re-assertion so an unreachable spot cannot spin clear/re-task every frame.
    if since_suppress < 350 {
        return false;
    }
    let stand = match pole.kind {
        Spot::Pole if st.big_stage.is_some() => {
            let mover = escort::big_stage_step_mover_world(move_idx, 0.5);
            Vec3::new(mover.x, mover.y, pole.floor_z + PED_HALF_HEIGHT)
        }
        Spot::Pole => stand_for(pole, lpos, escort::POLE_MOVES[0]).0,
        Spot::Cage { stand, .. }
        | Spot::CageSolo { stand, .. }
        | Spot::Duet { stand, .. }
        | Spot::SkyStage { stand, .. } => stand,
    };
    unsafe {
        // `clear_ped_tasks_real_locked` is CLEAR_PED_SECONDARY_TASK only; clear the primary tree
        // too (graceful MakeAbortable) while preserving non-temp events and motion state.
        clear_ped_tasks_primary_locked(lucia, false, true, true, false);
        if off_stage {
            rva::set_entity_coords_locked(lucia, stand, rva::entity_yaw(lucia));
        }
    }
    st.last_suppress_ms = now;
    tracing::info!(
        "intimacy[lucia_stage]: suppressed native stage-leave (off_stage={off_stage}, follow={native_follow}, pos=({:.2},{:.2},{:.2}), pole=({:.2},{:.2}))",
        lpos.x,
        lpos.y,
        lpos.z,
        pole.pos.x,
        pole.pos.y
    );
    true
}

/// Ends only the current performance (not the shift): Lucia keeps her stage outfit, stays clocked
/// in and ready for another stage or dancer, while the crowd, swapped colleague and duet partner
/// are released.
unsafe fn stop_dancing(st: &mut Show, now: u64) {
    let lucia = st.lucia;
    if let (Phase::Dancing { move_idx, .. }, Some(pole)) = (st.phase, st.pole) {
        unsafe { stop_move(st, pole, move_idx) };
    }
    st.big_stage = None;
    if let Some(duet) = st.duet_partner.take() {
        strip_club::duet::release_partner(duet.ped, duet.handle, duet.kind);
    }
    for m in std::mem::take(&mut st.crowd) {
        unsafe { release(m) };
    }
    set_crowd_registry(&st.crowd);
    apply_prompts(st, (None, None, None));
    target::release_entry(target::TargetedOwner::LuciaStage);
    unsafe { restore_swapped_out(st) };
    if usable(lucia) {
        unsafe { clear_ped_tasks_primary_locked(lucia, true, true, true, true) };
        if let Some(back) = st.ground_return.take() {
            unsafe { rva::set_entity_coords_locked(lucia, back, rva::entity_yaw(lucia)) };
        }
    }
    st.pole = None;
    st.swap_target = None;
    st.left_club_ms = 0;
    st.reapply_lingerie_ms = 0;
    st.next_tip_ms = 0;
    tracing::info!(
        "intimacy[lucia_stage]: dancing stopped by Jason (still on shift): ${} from {} tips",
        st.tips_usd,
        st.tips
    );
    st.phase = Phase::Ready { since_ms: now };
    ARMED.store(true, Ordering::Release);
}

fn cycle_outfit(st: &mut Show, now: u64) {
    st.strip = st.strip.next();
    let lucia = st.lucia;
    match st.strip {
        Strip::Clothed => {
            undress::request_restore_ped(lucia);
            if st.outfit == Outfit::StageLingerie {
                st.reapply_lingerie_ms = now + 500;
                toast("OUTFIT", "Stage outfit restored");
            } else {
                toast("OUTFIT", "Outfit restored");
            }
        }
        Strip::TopOff => {
            undress::request_strip(lucia, StripLevel::Top, true);
            toast("OUTFIT", "Top removed");
        }
        Strip::Nude => {
            undress::request_strip(lucia, StripLevel::Full, true);
            toast("OUTFIT", "Full nude");
        }
    }
}

/// Advance one authored step of a continuous club-stage routine, or wrap to the next bank entry.
fn advance_club_stage_step(st: &mut Show, idx: usize, count: usize, step_count: usize, now: u64) {
    if st.step_idx + 1 < step_count {
        st.step_idx += 1;
        st.phase = Phase::Dancing {
            move_idx: idx,
            state: MoveState::Loading { since_ms: now },
        };
    } else {
        st.step_idx = 0;
        st.phase = Phase::Dancing {
            move_idx: next_move(idx, count),
            state: MoveState::Loading { since_ms: now },
        };
    }
}

/// Drives the full club-stage bank (all standalone twerk / fixed stage clips plus the continuous
/// club-dancer routines) for a floor-dancer shift swap. Mirrors `escort::DanceMode::StreetTwerk`
/// step-by-step so Lucia gets the complete choreography rather than only the 4 street twerk clips.
unsafe fn step_club_stage_move(
    st: &mut Show,
    t: &StageTuning,
    pole: Pole,
    idx: usize,
    state: MoveState,
    now: u64,
) {
    let lucia = st.lucia;
    let count = pole.kind.moves();
    let move_idx = idx % count;
    let step_count = escort::club_stage_step_count(move_idx);
    if st.step_idx >= step_count {
        st.step_idx = 0;
    }
    let Some((dict, clip, label, looping, hold_ms)) =
        escort::club_stage_step(move_idx, st.step_idx)
    else {
        advance_club_stage_step(st, idx, count, step_count, now);
        return;
    };
    let standalone = step_count <= 1;
    let flags = if looping { ANIM_FLAG_LOOPING } else { 0 };
    let limit_ms = if standalone {
        CLUB_STAGE_STANDALONE_HOLD_MS
    } else if looping {
        hold_ms.max(1_000)
    } else {
        CLUB_STAGE_TRANSITION_CAP_MS
    };
    match state {
        MoveState::Loading { since_ms } => unsafe {
            if !rva::has_current_script_handler_locked() {
                return;
            }
            if !rva::does_anim_dict_exist_locked(dict) {
                tracing::warn!(
                    "intimacy[lucia_stage]: club stage move '{label}' skipped: dictionary missing"
                );
                advance_club_stage_step(st, idx, count, step_count, now);
                return;
            }
            rva::request_anim_dict_locked(dict);
            if !rva::has_anim_dict_loaded_locked(dict) {
                if now.saturating_sub(since_ms) > DICT_TIMEOUT_MS {
                    tracing::warn!(
                        "intimacy[lucia_stage]: club stage move '{label}' skipped: dictionary did not load"
                    );
                    advance_club_stage_step(st, idx, count, step_count, now);
                }
                return;
            }
            if rva::get_anim_clip_locked(dict, clip) == 0 {
                tracing::warn!(
                    "intimacy[lucia_stage]: club stage move '{label}' skipped: clip missing"
                );
                advance_club_stage_step(st, idx, count, step_count, now);
                return;
            }
            if rva::task_scripted_anim_locked(lucia, dict, clip, -1, flags, 0, 0.28, 0.35).is_some()
            {
                st.active_anim = Some((dict, clip));
                tracing::info!(
                    "intimacy[lucia_stage]: club stage move {idx} step {}/{} '{label}' (loop={looping} limit={limit_ms}ms)",
                    st.step_idx + 1,
                    step_count
                );
                st.phase = Phase::Dancing {
                    move_idx: idx,
                    state: MoveState::Playing { since_ms: now },
                };
            } else {
                tracing::warn!(
                    "intimacy[lucia_stage]: club stage move '{label}' skipped: TASK_SCRIPTED_ANIMATION refused"
                );
                advance_club_stage_step(st, idx, count, step_count, now);
            }
        },
        MoveState::Playing { since_ms } => {
            let age = now.saturating_sub(since_ms);
            let ended = if looping {
                age >= limit_ms
            } else {
                (age >= MOVE_MIN_MS
                    && !unsafe { rva::is_script_task_active_locked(lucia, TASK_ID_SCRIPTED_ANIM) })
                    || age >= limit_ms
            };
            if ended {
                unsafe { stop_move(st, pole, idx) };
                tracing::info!(
                    "intimacy[lucia_stage]: club stage move '{label}' ended after {age} ms; next in {} ms",
                    t.pause_ms
                );
                st.phase = Phase::Dancing {
                    move_idx: idx,
                    state: MoveState::Resting {
                        until_ms: now + t.pause_ms,
                    },
                };
            }
        }
        MoveState::Resting { until_ms } => {
            if now >= until_ms {
                advance_club_stage_step(st, idx, count, step_count, now);
            }
        }
    }
}

/// Drives Delights' native 6-step three-pole closed loop in Jason's clock-in show, using the
/// exact fixed `.zas` scene transform and step durations as `escort::DanceMode::Pole::big_stage`.
unsafe fn step_big_stage_move(
    st: &mut Show,
    t: &StageTuning,
    pole: Pole,
    idx: usize,
    state: MoveState,
    now: u64,
) {
    let lucia = st.lucia;
    let steps = escort::DELIGHTS_BIG_STAGE_ROUTINE.steps.len();
    let step = idx % steps;
    let (dict, clip, label, clip_name, looping, hold_ms) =
        escort::delights_big_stage_step_clip(step);
    let scene = escort::delights_big_stage_scene(escort::DELIGHTS_BIG_STAGE_MOVE_IDX);
    let flags = ANIM_FLAG_OVERRIDE_PHYSICS
        | ANIM_FLAG_USE_KINEMATIC_PHYSICS
        | ANIM_FLAG_NOT_INTERRUPTABLE
        | ANIM_FLAG_EXTRACT_INITIAL_OFFSET
        | if looping { ANIM_FLAG_LOOPING } else { 0 };
    let limit_ms = if looping {
        hold_ms
    } else {
        CLUB_STAGE_TRANSITION_CAP_MS
    };
    let skip = |st: &mut Show| {
        tracing::warn!("intimacy[lucia_stage]: big stage move '{clip_name}' skipped");
        st.big_stage = None;
        st.phase = Phase::Dancing {
            move_idx: 0,
            state: MoveState::Loading { since_ms: now },
        };
    };
    match state {
        MoveState::Loading { since_ms } => unsafe {
            if !rva::has_current_script_handler_locked() {
                return;
            }
            if !rva::does_anim_dict_exist_locked(dict) {
                return skip(st);
            }
            rva::request_anim_dict_locked(dict);
            if !rva::has_anim_dict_loaded_locked(dict) {
                if now.saturating_sub(since_ms) > DICT_TIMEOUT_MS {
                    return skip(st);
                }
                return;
            }
            if rva::get_anim_clip_locked(dict, clip) == 0 {
                return skip(st);
            }
            if rva::task_scripted_anim_at_origin_locked(
                lucia,
                dict,
                clip,
                -1,
                flags,
                0,
                0.30,
                0.35,
                scene.origin,
                scene.scene_yaw,
            )
            .is_some()
            {
                st.active_anim = Some((dict, clip));
                tracing::info!(
                    "intimacy[lucia_stage]: big stage native step {step}/{steps} '{clip_name}' ({label}) origin=({:.3},{:.3},{:.3}) yaw={:.1}deg",
                    scene.origin.x,
                    scene.origin.y,
                    scene.origin.z,
                    scene.scene_yaw.to_degrees()
                );
                st.phase = Phase::Dancing {
                    move_idx: step,
                    state: MoveState::Playing { since_ms: now },
                };
            } else {
                skip(st);
            }
        },
        MoveState::Playing { since_ms } => {
            let age = now.saturating_sub(since_ms);
            let ended = if looping {
                age >= limit_ms
            } else {
                (age >= MOVE_MIN_MS
                    && !unsafe { rva::is_script_task_active_locked(lucia, TASK_ID_SCRIPTED_ANIM) })
                    || age >= limit_ms
            };
            if ended {
                unsafe { stop_move(st, pole, step) };
                tracing::info!(
                    "intimacy[lucia_stage]: big stage step {step} '{clip_name}' ended after {age} ms; next in {} ms",
                    t.pause_ms
                );
                // The native `.zas` steps chain with zero gap; start the next authored clip
                // immediately instead of inserting a resting pause.
                st.phase = Phase::Dancing {
                    move_idx: (step + 1) % steps,
                    state: MoveState::Loading { since_ms: now },
                };
            }
        }
        MoveState::Resting { .. } => {
            st.phase = Phase::Dancing {
                move_idx: (step + 1) % steps,
                state: MoveState::Loading { since_ms: now },
            };
        }
    }
}

unsafe fn step_move(
    st: &mut Show,
    t: &StageTuning,
    pole: Pole,
    idx: usize,
    state: MoveState,
    now: u64,
) {
    if st.big_stage.is_some() {
        unsafe { step_big_stage_move(st, t, pole, idx, state, now) };
        return;
    }
    if matches!(pole.kind, Spot::CageSolo { .. }) {
        unsafe { step_club_stage_move(st, t, pole, idx, state, now) };
        return;
    }
    let lucia = st.lucia;
    let count = pole.kind.moves();
    let (dict, clip, label) = pole.kind.anim(idx);
    let skip = |st: &mut Show, why: &str| {
        tracing::warn!("intimacy[lucia_stage]: move '{label}' skipped: {why}");
        st.phase = Phase::Dancing {
            move_idx: next_move(idx, count),
            state: MoveState::Loading { since_ms: now },
        };
    };
    match state {
        MoveState::Loading { since_ms } => unsafe {
            if !rva::has_current_script_handler_locked() {
                return;
            }
            if !rva::does_anim_dict_exist_locked(dict) {
                return skip(st, "dictionary missing");
            }
            rva::request_anim_dict_locked(dict);
            if !rva::has_anim_dict_loaded_locked(dict) {
                if now.saturating_sub(since_ms) > DICT_TIMEOUT_MS {
                    skip(st, "dictionary did not load");
                }
                return;
            }
            let clip_ptr = rva::get_anim_clip_locked(dict, clip);
            if clip_ptr == 0 {
                return skip(st, "clip missing");
            }
            if pole.kind != Spot::Pole {
                // Cage, duet and sky stage: in place, where they were put.
                if let Some((partner, pdict)) = pole.kind.duet_partner(idx) {
                    // Paired routine: both actors share one clip hash, each in its own dict
                    // (`dancer_a`/`dancer_b` at the cage, shared dict for synced twerk),
                    // streamed and dispatched together.
                    if !usable(partner) {
                        end_show(st, now, "duet partner gone", false);
                        return;
                    }
                    let actors = [(lucia, dict), (partner, pdict)];
                    if !actors
                        .iter()
                        .all(|&(_, d)| rva::does_anim_dict_exist_locked(d))
                    {
                        return skip(st, "duet dictionary missing");
                    }
                    for &(_, d) in &actors {
                        rva::request_anim_dict_locked(d);
                    }
                    if !actors
                        .iter()
                        .all(|&(_, d)| rva::has_anim_dict_loaded_locked(d))
                    {
                        if now.saturating_sub(since_ms) > DICT_TIMEOUT_MS {
                            skip(st, "duet dictionaries did not load");
                        }
                        return;
                    }
                    if !actors
                        .iter()
                        .all(|&(_, d)| rva::get_anim_clip_locked(d, clip) != 0)
                    {
                        return skip(st, "duet clip missing");
                    }
                    let mut started = Vec::new();
                    let flags = if pole.kind.loops() { 1 } else { 0 };
                    for (ped, d) in actors {
                        // Cage poses loop until the next dance; synced twerk plays once.
                        if rva::task_scripted_anim_locked(ped, d, clip, -1, flags, 0, 0.28, 0.35)
                            .is_some()
                        {
                            started.push((ped, d));
                        }
                    }
                    if started.len() == 2 {
                        tracing::info!(
                            "intimacy[lucia_stage]: paired {} move {idx} '{label}' (Lucia + {partner:#x})",
                            pole.kind.word()
                        );
                        st.phase = Phase::Dancing {
                            move_idx: idx,
                            state: MoveState::Playing { since_ms: now },
                        };
                    } else {
                        for (ped, d) in started {
                            rva::stop_anim_task_locked(ped, d, clip, 0.35);
                        }
                        skip(st, "paired TASK_SCRIPTED_ANIMATION refused");
                    }
                    return;
                }
                // Sky stage: plays once, in place, where she was put.
                let ok = rva::task_scripted_anim_locked(lucia, dict, clip, -1, 0, 0, 0.28, 0.35)
                    .is_some();
                if ok {
                    tracing::info!(
                        "intimacy[lucia_stage]: {} move {idx} '{label}'",
                        pole.kind.word()
                    );
                    st.phase = Phase::Dancing {
                        move_idx: idx,
                        state: MoveState::Playing { since_ms: now },
                    };
                } else {
                    skip(st, "TASK_SCRIPTED_ANIMATION refused");
                }
                return;
            }
            let mv = escort::POLE_MOVES[idx % escort::POLE_MOVES.len()];
            let lpos = rva::entity_world_pos(lucia).unwrap_or(pole.pos);
            let (_, stand_yaw) = stand_for(pole, lpos, mv);
            let mover = rva::clip_initial_mover_pos_locked(clip_ptr);
            let (origin, yaw, extract) = escort::compute_native_pole_origin(
                pole.pos,
                pole.floor_z,
                stand_yaw,
                Vec3::ZERO,
                mover,
                mv,
            );
            // Never LOOPING: each move plays once and its end is seen when the task goes.
            let flags = ANIM_FLAG_OVERRIDE_PHYSICS
                | ANIM_FLAG_USE_KINEMATIC_PHYSICS
                | ANIM_FLAG_NOT_INTERRUPTABLE
                | if extract {
                    ANIM_FLAG_EXTRACT_INITIAL_OFFSET
                } else {
                    0
                };
            // Bind the grounded D flourish's pose-time skeletal lift only while it is active.
            let d_dispatch = escort::big_stage_d_needs_direct_root(mv.clip);
            crate::animation::skeleton::BIG_STAGE_D_BONE_LIFT_BITS
                .store(escort::BIG_STAGE_D_BONE_LIFT.to_bits(), Ordering::Release);
            crate::animation::skeleton::BIG_STAGE_D_LIFT_PED
                .store(if d_dispatch { lucia } else { 0 }, Ordering::Release);
            if rva::task_scripted_anim_at_origin_locked(
                lucia, dict, clip, -1, flags, 0, 0.30, 0.35, origin, yaw,
            )
            .is_some()
            {
                tracing::info!(
                    "intimacy[lucia_stage]: move {} '{}' ({} / {}) extract={extract} origin=({:.2},{:.2},{:.2})",
                    idx,
                    mv.label,
                    mv.dict,
                    mv.clip,
                    origin.x,
                    origin.y,
                    origin.z
                );
                st.phase = Phase::Dancing {
                    move_idx: idx,
                    state: MoveState::Playing { since_ms: now },
                };
            } else {
                skip(st, "TASK_SCRIPTED_ANIMATION refused");
            }
        },
        MoveState::Playing { since_ms } => {
            let age = now.saturating_sub(since_ms);
            let ended = !pole.kind.loops()
                && age >= MOVE_MIN_MS
                && !unsafe { rva::is_script_task_active_locked(lucia, TASK_ID_SCRIPTED_ANIM) };
            if ended || age >= MOVE_MAX_MS {
                if !ended {
                    unsafe { stop_move(st, pole, idx) };
                }
                tracing::info!(
                    "intimacy[lucia_stage]: move '{label}' ended after {age} ms; next in {} ms",
                    t.pause_ms
                );
                st.phase = Phase::Dancing {
                    move_idx: idx,
                    state: MoveState::Resting {
                        until_ms: now + t.pause_ms,
                    },
                };
            }
        }
        MoveState::Resting { until_ms } => {
            if now >= until_ms {
                st.phase = Phase::Dancing {
                    move_idx: next_move(idx, count),
                    state: MoveState::Loading { since_ms: now },
                };
            }
        }
    }
}

unsafe fn crowd_and_tips(
    st: &mut Show,
    t: &StageTuning,
    player: usize,
    pole: Pole,
    hyped: bool,
    now: u64,
) {
    let lucia = st.lucia;
    let before = st.crowd.len();
    st.crowd.retain(|m| usable(m.ped));
    let want = (t.men as usize).min(strip_club::MAX_STAGE_CROWD);
    while st.crowd.len() > want {
        if let Some(m) = st.crowd.pop() {
            unsafe { release(m) };
        }
    }
    if st.crowd.len() < want && now >= st.next_recruit_ms {
        st.next_recruit_ms = now + RECRUIT_EVERY_MS;
        if let Some(slot) =
            (0..strip_club::MAX_STAGE_CROWD).find(|s| !st.crowd.iter().any(|m| m.slot == *s))
        {
            let mut best: Option<(usize, f32)> = None;
            rva::for_each_live_ped(player, |ped, pos, _| {
                let d = pos.dist(pole.pos);
                if d <= strip_club::STAGE_CROWD_SCAN_RADIUS_M
                    && ped != lucia
                    && rva::is_ped_male_human(ped)
                    && !is_in_crowd(ped)
                    && witness::can_be_tasked_any_outfit(ped)
                    && rva::get_interior_at_coords(pos) == pole.interior
                    && strip_club::is_patron_on_lower_floor(pos.z, pole.floor_z, pole.club_floor_z)
                    && best.is_none_or(|b| d < b.1)
                {
                    best = Some((ped, d));
                }
            });
            if let Some((ped, d)) = best {
                let spot = st.slots[slot];
                let face =
                    (pole.pos.y - spot.y).atan2(pole.pos.x - spot.x) - std::f32::consts::FRAC_PI_2;
                let ok = unsafe {
                    rva::clear_ped_tasks_real_locked(ped);
                    rva::set_ped_blocking_non_temp_events_locked(ped, true);
                    rva::task_follow_nav_mesh_to_coord_locked(ped, spot, 1.15, -1, 0.85, face)
                };
                if ok {
                    st.crowd.push(Man {
                        ped,
                        slot,
                        since_ms: now,
                        arrived: false,
                        turned_ms: 0,
                        clip: slot,
                        clip_ms: 0,
                    });
                    tracing::debug!(
                        "intimacy[lucia_stage]: man {ped:#x} walks to stage spot {slot} ({d:.1} m)"
                    );
                } else {
                    unsafe { rva::set_ped_blocking_non_temp_events_locked(ped, false) };
                }
            }
        }
    }
    if st.crowd.len() != before
        || st.crowd.len()
            != CROWD
                .iter()
                .filter(|c| c.load(Ordering::Acquire) != 0)
                .count()
    {
        set_crowd_registry(&st.crowd);
    }
    let mut dropped = Vec::new();
    for m in &mut st.crowd {
        let Some(pos) = rva::entity_world_pos(m.ped) else {
            continue;
        };
        if !m.arrived {
            if pos.dist(st.slots[m.slot]) <= CROWD_ARRIVE_M {
                m.arrived = true;
                m.turned_ms = now;
                unsafe { rva::task_turn_ped_to_face_entity_locked(m.ped, lucia, 4_000) };
            } else if now.saturating_sub(m.since_ms) > CROWD_WALK_TIMEOUT_MS {
                dropped.push(*m);
            }
            continue;
        }
        let first = m.clip_ms == 0 && now.saturating_sub(m.turned_ms) >= 1_200;
        if first || (m.clip_ms != 0 && now.saturating_sub(m.clip_ms) >= CROWD_CLIP_SWAP_MS) {
            let c = &strip_club::CROWD_RAIN_CLIPS[m.clip % strip_club::CROWD_RAIN_CLIPS.len()];
            let (dh, ch) = (joaat32(c.dict), joaat32(c.clip));
            if unsafe {
                rva::has_anim_dict_loaded_locked(dh)
                    && rva::get_anim_clip_locked(dh, ch) != 0
                    && rva::task_scripted_anim_locked(m.ped, dh, ch, -1, 1, 0, 0.28, 0.35).is_some()
            } {
                m.clip = m.clip.wrapping_add(1);
            } else {
                unsafe { rva::request_anim_dict_locked(dh) };
            }
            m.clip_ms = now;
        }
    }
    if !dropped.is_empty() {
        st.crowd.retain(|m| !dropped.iter().any(|d| d.ped == m.ped));
        for m in dropped {
            unsafe { release(m) };
        }
        set_crowd_registry(&st.crowd);
    }
    // Tips while at least one man watches.
    let watching = st.crowd.iter().filter(|m| m.arrived).count();
    if watching == 0 {
        st.next_tip_ms = 0;
        return;
    }
    if st.next_tip_ms == 0 {
        st.next_tip_ms = now + t.tip_every_ms;
        return;
    }
    if now < st.next_tip_ms {
        return;
    }
    st.next_tip_ms = now + t.tip_every_ms;
    st.hype = next_hype(st.hype, hyped);
    let tip = stage_tip_usd(
        st.hype,
        watching,
        st.strip.stage(),
        t.tip_usd,
        hyped,
        t.hype_bonus,
    );
    let title = if hyped {
        "STAGE TIP (JASON HYPED)"
    } else {
        "STAGE TIP"
    };
    // SAFETY: script thread, natives lock held (same guarantee as strip_club's cash credit).
    if unsafe { rva::add_player_cash_locked(tip) }.is_some() {
        st.tips_usd += tip;
        st.tips += 1;
        undress::request_toast(
            title,
            &format!("+${tip}  (hype {}%, {watching} watching)", st.hype),
            2.5,
        );
    }
    unsafe { throw_bills(st, pole) };
}

unsafe fn throw_bills(st: &mut Show, pole: Pole) {
    if !unsafe { rva::has_named_ptfx_asset_loaded_locked(strip_club::PTFX_ASSET_ANM_PAPER) } {
        unsafe { rva::request_named_ptfx_asset_locked(strip_club::PTFX_ASSET_ANM_PAPER) };
        return;
    }
    let top = Vec3::new(pole.pos.x, pole.pos.y, pole.floor_z + 1.55);
    let fx = strip_club::FX_CASH_RAIN_VARIANTS
        [st.rain_variant % strip_club::FX_CASH_RAIN_VARIANTS.len()];
    st.rain_variant = st.rain_variant.wrapping_add(1);
    let mut thrown = false;
    for m in st.crowd.iter().filter(|m| m.arrived).take(2) {
        if let Some(hand) = strip_club::patron_hand_throw_origin(m.ped, top) {
            let rot = strip_club::compute_cash_throw_rot_deg(hand, top);
            thrown |= unsafe {
                rva::spawn_ptfx_at_coord_locked(
                    strip_club::PTFX_ASSET_ANM_PAPER,
                    fx,
                    hand,
                    rot,
                    1.15,
                )
            };
        }
    }
    if thrown {
        let above = Vec3::new(pole.pos.x, pole.pos.y, pole.floor_z + 2.10);
        unsafe {
            rva::spawn_ptfx_at_coord_locked(
                strip_club::PTFX_ASSET_ANM_PAPER,
                strip_club::FX_CASH_FALLING,
                above,
                Vec3::ZERO,
                1.10,
            );
        }
    }
}

unsafe fn release(m: Man) {
    if rva::is_ped_live(m.ped) {
        unsafe {
            if m.clip_ms != 0 {
                let c = &strip_club::CROWD_RAIN_CLIPS
                    [m.clip.wrapping_sub(1) % strip_club::CROWD_RAIN_CLIPS.len()];
                rva::stop_anim_task_locked(m.ped, joaat32(c.dict), joaat32(c.clip), 0.35);
            }
            rva::clear_ped_tasks_real_locked(m.ped);
            rva::set_ped_blocking_non_temp_events_locked(m.ped, false);
        }
    }
}

/// Ends the show: she stops, gets dressed, the men leave, the summary shows. `run_after`: Jason
/// left, so she runs after him; otherwise she is handed back at once.
unsafe fn end_show(st: &mut Show, now: u64, why: &str, run_after: bool) {
    let lucia = st.lucia;
    if let (Phase::Dancing { move_idx, .. }, Some(pole)) = (st.phase, st.pole) {
        unsafe { stop_move(st, pole, move_idx) };
    }
    if let Some(Pole {
        kind: Spot::Cage { partner, .. },
        ..
    }) = st.pole
        && rva::is_ped_live(partner)
    {
        unsafe { rva::set_ped_blocking_non_temp_events_locked(partner, false) };
    }
    if let Some(duet) = st.duet_partner.take() {
        strip_club::duet::release_partner(duet.ped, duet.handle, duet.kind);
    }
    for m in std::mem::take(&mut st.crowd) {
        unsafe { release(m) };
    }
    set_crowd_registry(&st.crowd);
    apply_prompts(st, (None, None, None));
    target::release_entry(target::TargetedOwner::LuciaStage);
    unsafe { restore_swapped_out(st) };
    let was_on_stage = matches!(st.phase, Phase::Walking { .. } | Phase::Dancing { .. });
    let was_on_shift = !matches!(st.phase, Phase::Idle | Phase::Modal { .. });
    if was_on_shift && usable(lucia) {
        undress::request_restore_ped(lucia);
        unsafe { clear_ped_tasks_primary_locked(lucia, true, true, true, true) };
        // Down from the sky stage (or back to the floor after a shift swap), if she was put up.
        if was_on_stage && let Some(back) = st.ground_return.take() {
            unsafe { rva::set_entity_coords_locked(lucia, back, rva::entity_yaw(lucia)) };
        }
    }
    st.reapply_lingerie_ms = 0;
    st.big_stage = None;
    st.swap_target = None;
    st.clear_stage_dancers = false;
    st.stage_mode_pending = false;
    st.venue = None;
    st.dismissed.clear();
    unsafe { release_block_areas(st) };
    if was_on_stage {
        let body = if st.tips == 0 {
            "Lucia's stage show: no tips".to_owned()
        } else {
            format!("Lucia's stage show: ${} from {} tips", st.tips_usd, st.tips)
        };
        undress::request_toast("SHIFT SUMMARY", &body, 5.0);
    }
    tracing::info!(
        "intimacy[lucia_stage]: show ended ({why}): ${} from {} tips",
        st.tips_usd,
        st.tips
    );
    if run_after && usable(lucia) {
        st.phase = Phase::Running {
            since_ms: now,
            tasked_ms: 0,
        };
    } else {
        unsafe { hand_back(st) };
    }
}

/// She is Jason's companion again.
unsafe fn hand_back(st: &mut Show) {
    let lucia = st.lucia;
    if usable(lucia) {
        unsafe {
            rva::set_ped_blocking_non_temp_events_locked(lucia, false);
            if st.regroup
                && let Some(player) = rva::local_player_ped()
                && let Some(g) = rva::get_ped_group_index_locked(player)
            {
                rva::set_ped_as_group_member_locked(lucia, &g);
                rva::set_ped_never_leaves_group_locked(lucia, &g, true);
            }
        }
    }
    st.regroup = false;
    st.phase = Phase::Idle;
    st.pole = None;
    st.scanned = None;
    st.venue = None;
    st.swap_target = None;
    st.swapped_out = None;
    st.clear_stage_dancers = false;
    st.stage_mode_pending = false;
    st.dismissed.clear();
    unsafe { release_block_areas(st) };
    target::release_entry(target::TargetedOwner::LuciaStage);
}

unsafe fn running(
    st: &mut Show,
    _player: usize,
    ppos: Vec3,
    since_ms: u64,
    tasked_ms: u64,
    now: u64,
) {
    let lucia = st.lucia;
    let Some(lpos) = rva::entity_world_pos(lucia).filter(|_| usable(lucia)) else {
        unsafe { hand_back(st) };
        return;
    };
    if lpos.dist(ppos) <= CAUGHT_UP_M || now.saturating_sub(since_ms) >= RUN_TIMEOUT_MS {
        tracing::info!(
            "intimacy[lucia_stage]: Lucia caught up ({:.1} m) after {} ms",
            lpos.dist(ppos),
            now - since_ms
        );
        unsafe {
            clear_ped_tasks_primary_locked(lucia, true, true, true, true);
            hand_back(st);
        }
        return;
    }
    if tasked_ms == 0 || now.saturating_sub(tasked_ms) >= RUN_RETASK_MS {
        unsafe {
            rva::task_follow_nav_mesh_to_coord_locked(
                lucia,
                ppos,
                RUN_SPEED,
                -1,
                CAUGHT_UP_M * 0.6,
                rva::DEFAULT_NAVMESH_FINAL_HEADING,
            );
        }
        st.phase = Phase::Running {
            since_ms,
            tasked_ms: now,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pole_at(pos: Vec3) -> Pole {
        Pole {
            kind: Spot::Pole,
            pos,
            floor_z: pos.z - PED_HALF_HEIGHT,
            club_floor_z: pos.z - PED_HALF_HEIGHT,
            interior: 0,
            venue: 1,
            prompt_radius_m: 5.0,
        }
    }

    #[test]
    fn jason_big_stage_next_cycle_stays_exclusive_to_three_poles() {
        let big_pole = pole_at(escort::DELIGHTS_BIG_STAGE_POLES[1]);
        let mut st = Show::new();
        st.pole = Some(big_pole);
        st.big_stage = Some(0);
        // Leaving the loop re-anchors to a real pole and starts ordinary move 0.
        assert_eq!(advance_pole_next(&mut st, big_pole, 0, big_pole.pos), 0);
        assert!(st.big_stage.is_none());
        assert_eq!(st.pole.unwrap().pos, escort::DELIGHTS_BIG_STAGE_POLES[1]);
        // A full rotation re-enters the native loop on the exclusive final slot.
        let mut idx = 0;
        for _ in 1..=escort::POLE_MOVES.len() {
            idx = advance_pole_next(&mut st, big_pole, idx, big_pole.pos);
        }
        assert_eq!(st.big_stage, Some(0));
        assert_eq!(idx, 0);
        // Re-entering at another of the three poles uses that pole's flourish step.
        st.big_stage = None;
        st.pole = Some(pole_at(escort::DELIGHTS_BIG_STAGE_POLES[2]));
        assert_eq!(
            advance_pole_next(
                &mut st,
                pole_at(escort::DELIGHTS_BIG_STAGE_POLES[2]),
                escort::POLE_MOVES.len() - 1,
                escort::DELIGHTS_BIG_STAGE_POLES[2]
            ),
            2
        );
        assert_eq!(st.big_stage, Some(2));
        // Other club poles never enter the big-stage loop.
        let other = pole_at(Vec3::new(-684.5675, 1218.8293, 4.052));
        st.pole = Some(other);
        st.big_stage = None;
        for i in 0..escort::POLE_MOVES.len() + 2 {
            let expected = if i + 1 == escort::POLE_MOVES.len() {
                0
            } else {
                (i + 1) % pole_next_bank_len()
            };
            assert_eq!(advance_pole_next(&mut st, other, i, other.pos), expected);
            assert!(st.big_stage.is_none());
        }
    }

    #[test]
    fn jason_big_stage_tracks_native_scene_and_mover_span() {
        let dict = 0xDD9C7F84;
        assert_eq!(escort::DELIGHTS_BIG_STAGE_ROUTINE.steps.len(), 6);
        for step in 0..6 {
            assert_eq!(escort::delights_big_stage_step_clip(step).0, dict);
            for frac in [0.0, 0.5, 1.0] {
                let mover = escort::big_stage_step_mover_world(step, frac);
                assert!(escort::delights_big_stage_contains(mover));
            }
        }
        assert!(!escort::delights_big_stage_contains(Vec3::new(
            -684.5675, 1218.8293, 4.052
        )));
    }
}
