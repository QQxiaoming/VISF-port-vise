//! Ambient NPC scenes (`npc_sex.rs`): two NPCs play a stage while the player keeps playing.
//!
//! Ported from Kino141 `mods/intimacy/src/ambient_scene.rs` onto the VISE host architecture.
//! Unlike `crate::start_scene`, an ambient scene leaves the camera, controls, prompts, rumble,
//! toasts, `[sounds]` and rewards alone; only the skeleton, voice/face/audio, lock/strip queues
//! and a private scene session are used. The player's own scenes always take priority and stop
//! any ambient scene before binding.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

use crate::animation::{audio, face, finisher, pack, skeleton, sounds, voice};
use crate::people::undress;
use crate::runtime::rva::{self, entity_world_pos, entity_yaw, is_ped_live};
use crate::util::math::Vec3;

use super::npc_sex;
use crate::ambient::npc_tuning;

/// An ambient NPC scene is bound (`SESSION.ambient_until_ms != 0`).
pub(crate) static AMBIENT_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Its two peds (male, female), readable from any thread (`undress::hook_destroy_ped`).
pub(crate) static AMBIENT_PEDS: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];

/// Last speed sent to the voices and face for an NPC pair (bits of an `f32`; 0 = none yet).
static AMBIENT_SENT_SPEED_BITS: AtomicU32 = AtomicU32::new(0);

/// An ambient NPC scene is playing (see `npc_sex.rs`).
pub(crate) fn is_ambient_scene_active() -> bool {
    AMBIENT_ACTIVE.load(Ordering::Acquire)
}

/// `ped` is one of the two peds in the ambient NPC scene.
pub(crate) fn is_ambient_actor(ped: usize) -> bool {
    ped != 0
        && AMBIENT_ACTIVE.load(Ordering::Acquire)
        && AMBIENT_PEDS
            .iter()
            .any(|p| p.load(Ordering::Acquire) == ped)
}

/// The game is deleting a ped of the ambient NPC scene (`undress::hook_destroy_ped`, game thread,
/// inside `CPed::Destroy`). Unbinds the skeleton at once (atomics only), so no pose hook touches
/// the freed ped; `tick_ambient` sees it gone on the next frame and stops the scene.
pub(crate) fn on_ambient_ped_destroyed(ped: usize) {
    if !AMBIENT_ACTIVE.load(Ordering::Acquire)
        || !AMBIENT_PEDS
            .iter()
            .any(|p| p.load(Ordering::Acquire) == ped)
    {
        return;
    }
    skeleton::clear();
    for p in &AMBIENT_PEDS {
        let _ = p.compare_exchange(ped, 0, Ordering::AcqRel, Ordering::Acquire);
    }
}

/// Packs usable for a free-standing ambient scene: general/bed packs, not first person and not
/// Lucia's own (`lucia_*`, posed for her body).
pub(crate) fn is_ambient_pack(p: &pack::AnimPack) -> bool {
    crate::is_ambient_pack(p)
}

/// Starts an ambient scene between two NPCs at `spot` (a clear place near `female`, standing
/// height): `male` is actor0, `female` actor1, playing stage `stage_idx` of pack `pack_idx` until
/// `until_ms`. Frame thread (same as `start_scene`).
pub(crate) fn start_ambient_scene(
    male: usize,
    female: usize,
    pack_idx: usize,
    stage_idx: usize,
    spot: Vec3,
    until_ms: u64,
) -> bool {
    if crate::is_scene_active() {
        tracing::info!("intimacy[npc_sex]: scene not started: a player scene is running");
        return false;
    }
    if is_ambient_scene_active() {
        tracing::info!("intimacy[npc_sex]: scene not started: another NPC scene is running");
        return false;
    }
    if !is_ped_live(male) || !is_ped_live(female) {
        tracing::info!("intimacy[npc_sex]: scene not started: one of them is gone");
        return false;
    }
    let picked = crate::with_packs(|packs| {
        let p = packs.get(pack_idx)?;
        let st = p.stages.get(stage_idx)?;
        Some((
            p.name.clone(),
            st.id.clone(),
            st.label.clone(),
            st.clip.fps,
            st.clip.frame_count,
            st.clip.looping,
            st.default_speed,
            st.penis_bend_deg,
            st.oral_mouth_open,
            st.oral_role,
            st.contact_mode,
            st.depth_limit_m,
            st.baked_alignment,
            st.clip.actors.clone(),
        ))
    })
    .flatten();
    let Some((
        pack_name,
        stage_id,
        label,
        fps,
        fc,
        looping,
        speed,
        bend,
        mouth,
        oral_role,
        contact,
        depth,
        baked,
        clips,
    )) = picked
    else {
        tracing::info!(
            "intimacy[npc_sex]: scene not started: stage {pack_idx}/{stage_idx} not loaded"
        );
        return false;
    };
    let Some(fpos) = entity_world_pos(female) else {
        tracing::info!("intimacy[npc_sex]: scene not started: her position is unreadable");
        return false;
    };
    AMBIENT_PEDS[0].store(male, Ordering::Release);
    AMBIENT_PEDS[1].store(female, Ordering::Release);
    let yaw = entity_yaw(female);
    // `spot` passed `npc_sex`'s area check (flat, nothing within the pose's reach); the usual
    // boundary pass only snaps it to the floor and nudges it from anything it still touches.
    let anchor = rva::adjust_anchor_for_boundaries(spot, yaw);
    let male_pre = (entity_world_pos(male).unwrap_or(anchor), entity_yaw(male));
    if clips.len() != 2
        || !skeleton::set_stage(
            &stage_id,
            anchor,
            yaw,
            &[male, female],
            fps,
            fc,
            looping,
            &clips,
            bend,
            mouth,
            oral_role,
            contact,
            depth,
            baked,
            None,
            false,
        )
    {
        tracing::warn!("intimacy[npc_sex]: could not bind {male:#x} + {female:#x}");
        AMBIENT_PEDS[0].store(0, Ordering::Release);
        AMBIENT_PEDS[1].store(0, Ordering::Release);
        return false;
    }
    let (_, pos0, yaw0) = skeleton::actor_world_transform(0).unwrap_or((male, anchor, yaw));
    let (_, pos1, yaw1) = skeleton::actor_world_transform(1).unwrap_or((female, anchor, yaw));
    // He steps back to where he stood when he asked; she stays where she was.
    undress::request_lock_actors(
        male,
        pos0,
        yaw0,
        female,
        pos1,
        yaw1,
        Some(male_pre),
        Some((fpos, yaw)),
        None,
        true,
    );
    undress::request_strip(male, pack::StripLevel::Full, false);
    undress::request_strip(female, pack::StripLevel::Full, true);
    let now = crate::now_ms();
    crate::set_ambient_session(
        male,
        female,
        anchor,
        yaw,
        pack_idx,
        stage_idx,
        speed,
        now,
        until_ms.max(1),
    );
    AMBIENT_ACTIVE.store(true, Ordering::Release);
    AMBIENT_SENT_SPEED_BITS.store(0, Ordering::Relaxed);
    let cast = voice::set_scene_cast(male, female);
    audio::start_scene_audio(
        male, female, &stage_id, &label, mouth, oral_role, speed, now,
    );
    sounds::preload_barks(&cast.voices);
    face::start_scene(&stage_id, &label, mouth, oral_role, speed, now);
    tracing::info!(
        "intimacy[npc_sex]: scene STARTED {male:#x} + {female:#x}, '{pack_name}' / '{label}', {} ms",
        until_ms.saturating_sub(now)
    );
    true
}

/// Playing Lucia, she accepted a man who asked her (`npc_sex.rs`): a normal VISF scene with full
/// controls where she stands, and he pays her when it is finished (`[npc_sex] lucia_pay_*`).
pub(crate) fn start_npc_asked_scene(male: usize) -> bool {
    let Some(player) = rva::local_player_ped() else {
        return false;
    };
    if !rva::is_lucia_ped(player) || !is_ped_live(male) {
        return false;
    }
    let Some(ppos) = entity_world_pos(player) else {
        return false;
    };
    let yaw = entity_yaw(player);
    let anchor = rva::adjust_anchor_for_boundaries(ppos, yaw);
    let roles = crate::resolve_scene_roles_for(player, male, true);
    let t = npc_tuning::get();
    if crate::start_asked_npc_scene(
        roles.actor0,
        roles.actor1,
        anchor,
        yaw,
        t.npc_sex_lucia_pay_min,
        t.npc_sex_lucia_pay_max,
    ) && crate::is_scene_active()
    {
        return true;
    }
    false
}

/// Stops an active ambient NPC scene before a player scene begins.
pub(crate) fn stop_if_active(reason: &str) {
    if !AMBIENT_ACTIVE.load(Ordering::Acquire) {
        return;
    }
    let male = AMBIENT_PEDS[0].load(Ordering::Acquire);
    let female = AMBIENT_PEDS[1].load(Ordering::Acquire);
    stop_ambient_scene(male, female, reason);
}

/// `stop_scene`'s ambient half: releases both NPCs without touching the player's camera or
/// controls, and pays nothing. Both get back what the scene took off.
pub(crate) fn stop_ambient_scene(male: usize, female: usize, reason: &str) {
    AMBIENT_ACTIVE.store(false, Ordering::Release);
    crate::clear_ambient_session();
    AMBIENT_PEDS[0].store(0, Ordering::Release);
    AMBIENT_PEDS[1].store(0, Ordering::Release);
    finisher::cancel();
    skeleton::clear();
    face::clear();
    audio::request_stop_scene_audio();
    voice::clear_scene_cast();
    undress::request_restore_all();
    undress::request_unlock_all();
    npc_sex::on_ambient_scene_ended(male, female, reason == "ambient done");
    tracing::info!("intimacy[npc_sex]: scene STOPPED ({reason})");
}

/// NPC pair speed `elapsed_ms` into the scene: `start_speed`, eased (smoothstep) up to
/// `high_speed` over `ramp_seconds`, then held.
pub(crate) fn npc_sex_speed(elapsed_ms: u64, t: &npc_tuning::Tuning) -> f32 {
    let ramp_ms = (t.npc_sex_ramp_secs * 1_000.0).max(1.0);
    let x = (elapsed_ms as f32 / ramp_ms).clamp(0.0, 1.0);
    let e = x * x * (3.0 - 2.0 * x);
    t.npc_sex_start_speed + (t.npc_sex_high_speed - t.npc_sex_start_speed) * e
}

/// One frame of an ambient NPC scene. Returns `true` when the scene was stopped this frame.
fn tick_ambient(
    now: u64,
    dt: f32,
    speed: f32,
    actor0: usize,
    actor1: usize,
    ambient_until: u64,
) -> bool {
    // A deleted actor's slot can be reused within a frame, so `is_ped_live` alone is not enough.
    let deleted = AMBIENT_PEDS[0].load(Ordering::Acquire) != actor0
        || AMBIENT_PEDS[1].load(Ordering::Acquire) != actor1;
    if deleted || !is_ped_live(actor0) || !is_ped_live(actor1) {
        stop_ambient_scene(actor0, actor1, "actor despawned");
        return true;
    }
    if finisher::is_running() {
        if finisher::tick(now, false) {
            finisher::queue_after_scene_anims(now, actor0, actor1, crate::ambient_limp_allowed());
            stop_ambient_scene(actor0, actor1, "ambient done");
            return true;
        }
    } else if now >= ambient_until && !crate::ambient_begin_quiet(now, actor0, actor1, speed) {
        // Finishers switched off: the scene just ends, as the player's does.
        finisher::queue_after_scene_anims(now, actor0, actor1, false);
        stop_ambient_scene(actor0, actor1, "ambient done");
        return true;
    }
    let speed = match finisher::speed_override(now) {
        Some(fs) => {
            audio::update_speed(fs);
            face::update_speed(fs);
            fs
        }
        None => {
            // The ramp: voices and face follow in 0.05 steps, not every frame.
            let sent = f32::from_bits(AMBIENT_SENT_SPEED_BITS.load(Ordering::Relaxed));
            if (speed - sent).abs() >= 0.05 {
                AMBIENT_SENT_SPEED_BITS.store(speed.to_bits(), Ordering::Relaxed);
                audio::update_speed(speed);
                face::update_speed(speed);
            }
            speed
        }
    };
    skeleton::advance_clock(dt, speed);
    if skeleton::take_cabin_auto_dirty() {
        for i in 0..2 {
            if let Some((ped, pos, yaw)) = skeleton::actor_world_transform(i) {
                undress::update_locked_target(ped, pos, yaw);
            }
        }
    }
    if now.saturating_sub(crate::last_refresh_ms()) >= 1_000 {
        crate::set_last_refresh_ms(now);
        skeleton::refresh_attached_bones();
    }
    false
}

/// `lib.rs::tick_frame` step for an ambient NPC scene. Returns `false` when the scene stopped
/// this frame (caller should return), `true` otherwise.
pub(crate) fn frame(
    now: u64,
    dt: f32,
    actor0: usize,
    actor1: usize,
    ambient_until: u64,
    started_ms: u64,
) -> bool {
    if ambient_until == 0 {
        return true;
    }
    let speed = npc_sex_speed(now.saturating_sub(started_ms), &npc_tuning::get());
    !tick_ambient(now, dt, speed, actor0, actor1, ambient_until)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn npc_pace_starts_slow_builds_to_high_and_holds() {
        let t = npc_tuning::get();
        assert!((npc_sex_speed(0, &t) - t.npc_sex_start_speed).abs() < 1e-4);
        let ramp = (t.npc_sex_ramp_secs * 1_000.0) as u64;
        let mid = npc_sex_speed(ramp / 2, &t);
        assert!(mid > t.npc_sex_start_speed && mid < t.npc_sex_high_speed);
        assert!((npc_sex_speed(ramp, &t) - t.npc_sex_high_speed).abs() < 1e-4);
        assert!((npc_sex_speed(ramp * 10, &t) - t.npc_sex_high_speed).abs() < 1e-4);
        let mut prev = 0.0;
        for ms in (0..=ramp).step_by(100) {
            let s = npc_sex_speed(ms, &t);
            assert!(s >= prev - 1e-5, "never slows while building");
            prev = s;
        }
    }
}
