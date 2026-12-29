//! Kino141 NPC-environment interaction suite (ported from `mods/intimacy/src/`):
//! - `witness.rs`: bystanders notice nudity.
//! - `cheer.rs`: a crowd gathers and cheers at a sex scene.
//! - `npc_sex.rs`: ambient NPC pairs proposition each other and start scenes.
//! - `scene.rs`: driver for free-standing ambient NPC scenes.
//! - `look_target.rs`: "hold LT and look at it" camera-ray gesture.
//! - `lucia_stage.rs`: Lucia's stage show while playing Jason.

pub(crate) mod cheer;
pub(crate) mod look_target;
pub(crate) mod lucia_stage;
pub(crate) mod npc_sex;
pub(crate) mod scene;
pub(crate) mod witness;

/// Whether the player is in the Lucia stage-show crowd (used by `witness` to avoid double-tasking).
pub(crate) mod stub {
    pub(crate) fn is_in_crowd(ped: usize) -> bool {
        crate::ambient::npc::lucia_stage::is_in_crowd(ped)
    }
}

/// The game is deleting `ped`; unbind any ambient NPC scene holding it.
pub(crate) fn on_ped_destroyed(ped: usize) {
    scene::on_ambient_ped_destroyed(ped);
}

/// Called once per frame from `tick_frame` (frame thread: prompts / scene start decisions).
pub(crate) fn tick_frame(now: u64) {
    npc_sex::tick_frame(now);
}

/// Called from the script-thread pumps under `RVA_NATIVES_LOCK`.
pub(crate) unsafe fn pump_script_thread_locked(now: u64) {
    if witness::has_script_work() {
        unsafe { witness::pump_script_thread_locked(now) };
    }
    if cheer::has_script_work() {
        unsafe { cheer::pump_script_thread_locked(now) };
    }
    if npc_sex::has_script_work() {
        unsafe { npc_sex::pump_script_thread_locked(now) };
    }
    if lucia_stage::has_script_work() {
        unsafe { lucia_stage::pump_script_thread_locked(now) };
    }
}

/// True when any NPC-environment pump has script-thread work pending.
pub(crate) fn has_script_work() -> bool {
    witness::has_script_work()
        || cheer::has_script_work()
        || npc_sex::has_script_work()
        || lucia_stage::has_script_work()
}
