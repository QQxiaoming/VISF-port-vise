//! A crowd gathers and cheers at sex.
//!
//! While a scene plays (yours, or an NPC pair's from `npc_sex.rs`), people on foot who can see it
//! (in range, facing that way or right next to it, no wall in between; the same test as
//! `witness.rs`) stop what they were doing, come over, stand in a ring around the pair and cheer.
//! The cheer is the Jack of Hearts club patrons' "Make It Rain" stand-and-cheer clips that
//! `strip_club.rs` already plays (from `anim.rpf`), cycled every few seconds. They ignore the
//! world while they watch, and are let go (anim stopped, events back on) the moment the scene ends.
//!
//! Venue staff, companions, protagonists, the scene's own actors and anyone `npc_sex` is using
//! never join. Nothing happens during dances and club shifts.
//!
//! Switch: `intimacy.sex_crowd`. Numbers: `[sex_crowd]` in Mod Settings (`extra_switches.rs`).
//! Runs on the script thread under `RVA_NATIVES_LOCK` (`undress::hook_unlock`), twice a second.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use crate::ambient::npc_tuning::Tuning;
use crate::runtime::rva;
use crate::util::math::{Vec3, joaat32};

/// Time between two steps.
const STEP_EVERY_MS: u64 = 350;
/// A joiner this close to his spot has arrived.
const ARRIVED_M: f32 = 1.0;
/// He stops trying to get there after this long and cheers from where he is.
const WALK_MAX_MS: u64 = 12_000;
const WALK_TIMEOUT_MS: i32 = 20_000;
/// After arriving he turns to the pair for this long before cheering.
const TURN_MS: u64 = 900;
/// Each cheer clip plays this long before the next one.
const CLIP_MS: u64 = 7_000;
/// Two spots in the ring at least this far apart.
const SPOT_GAP_M: f32 = 0.85;
/// Within this distance a passerby joins regardless of which way he faces.
const CROWD_NEAR_M: f32 = 5.0;
/// Cosine of the crowd's notice half-angle (~101 deg either side, wider than `witness::FOV_COS`).
const CROWD_FOV_COS: f32 = -0.20;
/// Chest height above the ped origin, for the line of sight.
const CHEST_UP_M: f32 = 0.4;

/// Club patrons' stand-and-cheer clips (`strip_club.rs` `CROWD_RAIN_CLIPS`, verified in `anim.rpf`),
/// without the ones that throw cash.
const CHEER_CLIPS: &[(&str, &str)] = &[
    (
        "ambient@scenarios@lite@stand@joh@makeitrain@near@male_a@average@base",
        "base",
    ),
    (
        "ambient@scenarios@lite@stand@joh@makeitrain@near@male_a@average@idles@idle_med",
        "idle_e",
    ),
    (
        "ambient@scenarios@lite@stand@joh@makeitrain@near@male_b@average@base",
        "base",
    ),
];

static ENABLED: AtomicBool = AtomicBool::new(true);
static NEXT_STEP_MS: AtomicU64 = AtomicU64::new(0);
static NEXT_SCAN_DIAG_MS: AtomicU64 = AtomicU64::new(0);
/// Someone is in the crowd (cheap check for `is_in_crowd`).
static ANY: AtomicBool = AtomicBool::new(false);
static CROWD: Mutex<Vec<Watcher>> = Mutex::new(Vec::new());

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Walking {
        since_ms: u64,
    },
    Turning {
        since_ms: u64,
    },
    Cheering {
        clip: usize,
        requested: bool,
        playing: bool,
        next_ms: u64,
    },
}

#[derive(Clone, Copy, Debug)]
struct Watcher {
    ped: usize,
    handle: u32,
    spot: Vec3,
    stage: Stage,
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

/// `ped` is watching a scene (other features leave them alone).
pub(crate) fn is_in_crowd(ped: usize) -> bool {
    ANY.load(Ordering::Acquire)
        && CROWD
            .try_lock()
            .map(|c| c.iter().any(|w| w.ped == ped))
            .unwrap_or(true)
}

/// One or two atomic loads: called on every natives unlock.
pub fn has_script_work() -> bool {
    (enabled() || ANY.load(Ordering::Relaxed))
        && crate::now_ms() >= NEXT_STEP_MS.load(Ordering::Acquire)
}

// ---------------------------------------------------------------------------------------------
// Pure decisions

/// Where a joiner standing at `from` watches a scene centred on `center`: on the ring `dist` out,
/// on his side of it, turned along the ring until it is `SPOT_GAP_M` from every `taken` spot.
/// `start_k` shifts the angular search so a failed navmesh route can retry a different spot.
fn ring_spot(center: Vec3, from: Vec3, dist: f32, taken: &[Vec3], start_k: usize) -> Vec3 {
    let base = (from.y - center.y).atan2(from.x - center.x);
    let base = if base.is_finite() { base } else { 0.0 };
    let step = (SPOT_GAP_M / dist.max(0.5)).min(1.0);
    let at = |a: f32| Vec3::new(center.x + a.cos() * dist, center.y + a.sin() * dist, from.z);
    for k in start_k..(start_k + 40) {
        // 0, +1, -1, +2, -2, ...
        let n = ((k + 1) / 2) as f32 * if k % 2 == 1 { 1.0 } else { -1.0 };
        let p = at(base + n * step);
        if taken
            .iter()
            .all(|t| (t.x - p.x).hypot(t.y - p.y) >= SPOT_GAP_M)
        {
            return p;
        }
    }
    at(base)
}

/// Can someone at `dist` see the scene? `facing` is the cosine between their forward and the
/// direction to it. The crowd is less shy than `witness`: passersby within `CROWD_NEAR_M` join
/// from any angle, and beyond that a wide ~200-degree forward arc is enough.
fn sees(dist: f32, facing: f32, radius: f32) -> bool {
    dist <= radius && (dist <= CROWD_NEAR_M || facing >= CROWD_FOV_COS)
}

// ---------------------------------------------------------------------------------------------
// Script thread

/// The scene's centre and its two actors, if one is playing that should draw a crowd.
fn scene(t: &Tuning) -> Option<(Vec3, [usize; 2])> {
    let ambient = crate::ambient::npc::scene::is_ambient_scene_active();
    let wanted = if ambient {
        t.crowd_npc_scenes
    } else {
        crate::is_scene_active() && t.crowd_player_scenes
    };
    if !wanted {
        return None;
    }
    let (a0, p0, _) = crate::animation::skeleton::actor_world_transform(0)?;
    let (a1, p1, _) = crate::animation::skeleton::actor_world_transform(1)?;
    let c = Vec3::new(
        (p0.x + p1.x) * 0.5,
        (p0.y + p1.y) * 0.5,
        (p0.z + p1.z) * 0.5,
    );
    (c.x.is_finite() && c.y.is_finite() && c.z.is_finite()).then_some((c, [a0, a1]))
}

fn busy() -> bool {
    crate::interaction::escort::is_active_dance_or_solicit_fast()
        || crate::interaction::strip_club::is_lap_dancing_fast()
        || crate::interaction::strip_club::is_on_shift()
}

/// # Safety
/// Script thread, under `RVA_NATIVES_LOCK` (`undress::hook_unlock`).
pub unsafe fn pump_script_thread_locked(now_ms: u64) {
    NEXT_STEP_MS.store(now_ms + STEP_EVERY_MS, Ordering::Release);
    let t = crate::ambient::npc_tuning::get();
    let mut crowd = CROWD.lock().unwrap_or_else(|e| e.into_inner());
    let live = |w: &Watcher| rva::is_ped_live(w.ped) && rva::entity_handle(w.ped) == Some(w.handle);
    crowd.retain(live);
    let scene = if enabled() && crate::is_enabled() && t.crowd_max > 0 && !busy() {
        scene(&t)
    } else {
        None
    };
    let Some((center, actors)) = scene else {
        if !crowd.is_empty() {
            let n = crowd.len();
            for w in crowd.drain(..) {
                // SAFETY: live ped (checked above), script thread, lock held.
                unsafe { let_go_locked(&w) };
            }
            tracing::info!("intimacy[crowd]: scene over, {n} watcher(s) let go");
        }
        ANY.store(false, Ordering::Release);
        return;
    };
    // SAFETY: same thread and lock as this function requires.
    unsafe {
        step_crowd_locked(&mut crowd, now_ms, actors[1]);
        join_locked(&mut crowd, now_ms, &t, center, actors);
    }
    ANY.store(!crowd.is_empty(), Ordering::Release);
}

/// # Safety
/// Script thread, under `RVA_NATIVES_LOCK`; `w.ped` live.
unsafe fn let_go_locked(w: &Watcher) {
    unsafe {
        if let Stage::Cheering {
            clip,
            playing: true,
            ..
        } = w.stage
        {
            let (d, c) = CHEER_CLIPS[clip % CHEER_CLIPS.len()];
            let _ = rva::stop_anim_task_locked(w.ped, joaat32(d), joaat32(c), -4.0);
        }
        let _ = rva::set_ped_blocking_non_temp_events_locked(w.ped, false);
        let _ = rva::clear_ped_tasks_real_locked(w.ped);
    }
}

/// Walking -> turning to her -> cheering (clips cycled).
///
/// # Safety
/// Script thread, under `RVA_NATIVES_LOCK`; every watcher live.
unsafe fn step_crowd_locked(crowd: &mut [Watcher], now_ms: u64, her: usize) {
    let has_handler = unsafe { rva::has_current_script_handler_locked() };
    for w in crowd.iter_mut() {
        match w.stage {
            Stage::Walking { since_ms } => {
                let near = rva::entity_world_pos(w.ped)
                    .is_some_and(|p| (p.x - w.spot.x).hypot(p.y - w.spot.y) <= ARRIVED_M);
                if near || now_ms > since_ms + WALK_MAX_MS {
                    // SAFETY: live ped, script thread, lock held.
                    unsafe {
                        rva::task_turn_ped_to_face_entity_locked(w.ped, her, (TURN_MS + 600) as i32)
                    };
                    w.stage = Stage::Turning { since_ms: now_ms };
                }
            }
            Stage::Turning { since_ms } => {
                if now_ms >= since_ms + TURN_MS {
                    w.stage = Stage::Cheering {
                        clip: (w.handle as usize) % CHEER_CLIPS.len(),
                        requested: false,
                        playing: false,
                        next_ms: 0,
                    };
                }
            }
            Stage::Cheering {
                mut clip,
                mut requested,
                mut playing,
                mut next_ms,
            } => {
                if !has_handler {
                    continue;
                }
                if playing && now_ms >= next_ms {
                    let (d, c) = CHEER_CLIPS[clip % CHEER_CLIPS.len()];
                    // SAFETY: live ped, script thread, lock held.
                    unsafe {
                        let _ = rva::stop_anim_task_locked(w.ped, joaat32(d), joaat32(c), -4.0);
                    }
                    clip = (clip + 1) % CHEER_CLIPS.len();
                    (requested, playing) = (false, false);
                }
                if !playing {
                    let (d, c) = CHEER_CLIPS[clip % CHEER_CLIPS.len()];
                    let (dh, ch) = (joaat32(d), joaat32(c));
                    // SAFETY: script handler checked above; live ped; lock held.
                    unsafe {
                        if !requested {
                            if rva::does_anim_dict_exist_locked(dh) {
                                rva::request_anim_dict_locked(dh);
                                requested = true;
                            } else {
                                clip = (clip + 1) % CHEER_CLIPS.len();
                            }
                        } else if rva::has_anim_dict_loaded_locked(dh) {
                            if rva::get_anim_clip_locked(dh, ch) != 0
                                && rva::task_scripted_anim_locked(
                                    w.ped, dh, ch, -1, 1, 0, 0.3, 0.35,
                                )
                                .is_some()
                            {
                                playing = true;
                                next_ms = now_ms + CLIP_MS;
                            } else {
                                clip = (clip + 1) % CHEER_CLIPS.len();
                                requested = false;
                            }
                        }
                    }
                }
                w.stage = Stage::Cheering {
                    clip,
                    requested,
                    playing,
                    next_ms,
                };
            }
        }
    }
}

/// Can a passerby join the crowd without disturbing an outfit/wardrobe in progress?
fn can_join(ped: usize) -> bool {
    crate::ambient::npc::witness::can_be_tasked_any_outfit(ped)
        && !crate::ambient::npc::lucia_stage::is_in_crowd(ped)
}

fn log_scan_diag(
    now_ms: u64,
    t: &Tuning,
    near: usize,
    task: usize,
    sight: usize,
    route: usize,
    joined: usize,
    total: usize,
) {
    if !crate::util::logging::verbose() || now_ms < NEXT_SCAN_DIAG_MS.load(Ordering::Acquire) {
        return;
    }
    NEXT_SCAN_DIAG_MS.store(now_ms + 2_000, Ordering::Release);
    tracing::debug!(
        "intimacy[crowd]: scan radius={:.0}m near={near} reject(task={task},sight={sight},route={route}) joined={joined} crowd={total}/{}",
        t.crowd_radius_m,
        t.crowd_max
    );
}

/// Up to `crowd_per_second` new people who can see the scene come over, capped by `crowd_max`.
///
/// # Safety
/// Script thread, under `RVA_NATIVES_LOCK`.
unsafe fn join_locked(
    crowd: &mut Vec<Watcher>,
    now_ms: u64,
    t: &Tuning,
    center: Vec3,
    actors: [usize; 2],
) {
    let room = (t.crowd_max as usize).saturating_sub(crowd.len());
    if room == 0 {
        return;
    }
    // VISE 1.0.0 `_POOL_COUNT_IN_RADIUS`: skip the full pool walk when nobody is nearby.
    // A missing built-in (`None`) falls through to the normal scan.
    if crate::vise::builtins::pool_count_in_radius(
        crate::vise::builtins::PoolKind::Ped,
        center,
        t.crowd_radius_m,
    ) == Some(0)
    {
        log_scan_diag(now_ms, t, 0, 0, 0, 0, 0, crowd.len());
        return;
    }
    let per_step = ((t.crowd_per_second as u64 * STEP_EVERY_MS + 999) / 1_000)
        .max(1)
        .min(room as u64) as usize;
    let player = rva::local_player_ped();
    let mut near: Vec<(usize, Vec3)> = Vec::new();
    rva::for_each_live_ped(0, |ped, pos, _| {
        if pos.dist(center) <= t.crowd_radius_m
            && !actors.contains(&ped)
            && player != Some(ped)
            && !crowd.iter().any(|w| w.ped == ped)
            && !crate::people::undress::is_ped_nude(ped)
        {
            near.push((ped, pos));
        }
    });
    near.sort_by(|a, b| a.1.dist(center).total_cmp(&b.1.dist(center)));
    let chest = |p: Vec3| Vec3::new(p.x, p.y, p.z + CHEST_UP_M);
    let mut joined = 0usize;
    let mut reject_task = 0usize;
    let mut reject_sight = 0usize;
    let mut reject_route = 0usize;
    for &(ped, pos) in &near {
        if joined >= per_step {
            break;
        }
        if !can_join(ped) {
            reject_task += 1;
            continue;
        }
        let Some(handle) = rva::entity_handle(ped) else {
            reject_task += 1;
            continue;
        };
        let Some((_, fwd, _, _)) = rva::entity_basis_and_pos(ped) else {
            reject_task += 1;
            continue;
        };
        if !sees(
            pos.dist(center),
            crate::ambient::npc::witness::facing_cos(pos, fwd, center),
            t.crowd_radius_m,
        ) || rva::probe_world_ray(chest(pos), chest(center), rva::WORLD_PROBE_FLAGS_MAP)
            .is_some()
        {
            reject_sight += 1;
            continue;
        }
        let taken: Vec<Vec3> = crowd.iter().map(|w| w.spot).collect();
        let mut tasked_spot = None;
        for attempt in 0..3 {
            let spot = ring_spot(center, pos, t.crowd_watch_m, &taken, attempt * 3);
            // SAFETY: live ped read in this same locked call.
            let ok = unsafe {
                rva::clear_ped_tasks_immediately_real_locked(ped, false);
                rva::set_ped_blocking_non_temp_events_locked(ped, true);
                rva::task_follow_nav_mesh_to_coord_locked(
                    ped,
                    spot,
                    t.crowd_speed,
                    WALK_TIMEOUT_MS,
                    0.5,
                    rva::DEFAULT_NAVMESH_FINAL_HEADING,
                )
            };
            if ok {
                tasked_spot = Some(spot);
                break;
            }
            // SAFETY: as above.
            unsafe { rva::set_ped_blocking_non_temp_events_locked(ped, false) };
        }
        let Some(spot) = tasked_spot else {
            reject_route += 1;
            continue;
        };
        crowd.push(Watcher {
            ped,
            handle,
            spot,
            stage: Stage::Walking { since_ms: now_ms },
        });
        joined += 1;
    }
    log_scan_diag(
        now_ms,
        t,
        near.len(),
        reject_task,
        reject_sight,
        reject_route,
        joined,
        crowd.len(),
    );
    if joined > 0 {
        tracing::info!(
            "intimacy[crowd]: {joined} more came over to watch ({} in the crowd)",
            crowd.len()
        );
    }
}
