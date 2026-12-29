//! Mission-entity claim/release and police-engaged checks for ambient NPC scenes.
//! (Ported from Kino141/main `mods/intimacy/src/rva/{mission_entity,police}.rs`.)

use super::*;

pub const RVA_SET_ENTITY_AS_MISSION_ENTITY: usize = 0x0185_2B70;
pub const ENTRY_SET_ENTITY_AS_MISSION_ENTITY: &[u8] = &[
    0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30, 0x44, 0x89, 0xC3, 0x89, 0xD6, 0x48, 0x89, 0xCF,
];
pub const RVA_SET_ENTITY_AS_NO_LONGER_NEEDED: usize = 0x0155_6AB0;
pub const ENTRY_SET_ENTITY_AS_NO_LONGER_NEEDED: &[u8] = &[
    0x56, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x89, 0xCE, 0x48, 0x8B, 0x01, 0x48, 0x8B, 0x49, 0x08,
];
pub const RVA_IS_ENTITY_A_MISSION_ENTITY: usize = 0x0208_43F0;
pub const ENTRY_IS_ENTITY_A_MISSION_ENTITY: &[u8] = &[
    0x48, 0x83, 0xEC, 0x38, 0x48, 0x8B, 0x01, 0x48, 0x8B, 0x49, 0x08, 0x48, 0x89, 0x44, 0x24, 0x28,
];

pub const RVA_IS_PED_A_COP: usize = 0x05DC_3680;
pub const ENTRY_IS_PED_A_COP: &[u8] = &[
    0x48, 0x83, 0xEC, 0x28, 0x48, 0x85, 0xC9, 0x74, 0x19, 0x8B, 0x89, 0x9C, 0x00, 0x00, 0x00,
];
pub const RVA_IS_PED_IN_COMBAT: usize = 0x0208_DB90;
pub const ENTRY_IS_PED_IN_COMBAT: &[u8] = &[
    0x56, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x8B, 0x02, 0x48, 0x8B, 0x52, 0x08,
];
pub const RVA_IS_PED_ARRESTING: usize = 0x044F_41F0;
pub const ENTRY_IS_PED_ARRESTING: &[u8] = &[
    0x48, 0x83, 0xEC, 0x28, 0x48, 0x85, 0xC9, 0x74, 0x2B, 0x8B, 0x89, 0x9C, 0x00, 0x00, 0x00,
];

/// Verified extra native bodies used only by ambient NPC scenes (checked on demand when a scene
/// claims a ped, not in the startup required-hook table).
pub const EXTRA_NATIVE_ENTRIES: &[(&str, usize, &[u8])] = &[
    (
        "SET_ENTITY_AS_MISSION_ENTITY",
        RVA_SET_ENTITY_AS_MISSION_ENTITY,
        ENTRY_SET_ENTITY_AS_MISSION_ENTITY,
    ),
    (
        "SET_ENTITY_AS_NO_LONGER_NEEDED",
        RVA_SET_ENTITY_AS_NO_LONGER_NEEDED,
        ENTRY_SET_ENTITY_AS_NO_LONGER_NEEDED,
    ),
    (
        "IS_ENTITY_A_MISSION_ENTITY",
        RVA_IS_ENTITY_A_MISSION_ENTITY,
        ENTRY_IS_ENTITY_A_MISSION_ENTITY,
    ),
    ("IS_PED_A_COP", RVA_IS_PED_A_COP, ENTRY_IS_PED_A_COP),
    (
        "IS_PED_IN_COMBAT",
        RVA_IS_PED_IN_COMBAT,
        ENTRY_IS_PED_IN_COMBAT,
    ),
    (
        "IS_PED_ARRESTING",
        RVA_IS_PED_ARRESTING,
        ENTRY_IS_PED_ARRESTING,
    ),
];

/// Checks the prologue of one extra native body before calling it (cached per base).
pub(super) fn extra_native_ok(name: &str) -> bool {
    let b = base();
    if b == 0 {
        return false;
    }
    let Some(&(_, rva, entry)) = EXTRA_NATIVE_ENTRIES.iter().find(|(n, _, _)| *n == name) else {
        return false;
    };
    check_bytes(b + rva, entry)
}

/// Keeps an ambient ped from the game's population cleanup: makes it a mission entity of the
/// current script. `true` only when this call took it.
///
/// # Safety
/// Script thread, under `RVA_NATIVES_LOCK`.
pub unsafe fn claim_as_mission_entity_locked(ped: usize) -> bool {
    let b = base();
    if b == 0
        || local_player_ped() == Some(ped)
        || !extra_native_ok("SET_ENTITY_AS_MISSION_ENTITY")
        || !extra_native_ok("IS_ENTITY_A_MISSION_ENTITY")
        || !unsafe { has_current_script_handler_locked() }
    {
        return false;
    }
    let Some(r) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return false;
    };
    unsafe {
        let is_mission: unsafe extern "win64" fn(*const EntityRef16) -> u8 =
            std::mem::transmute(b + RVA_IS_ENTITY_A_MISSION_ENTITY);
        if is_mission(&r) != 0 {
            return false;
        }
        let set: unsafe extern "win64" fn(*const EntityRef16, u8, u8) =
            std::mem::transmute(b + RVA_SET_ENTITY_AS_MISSION_ENTITY);
        set(&r, 1, 1);
        is_mission(&r) != 0
    }
}

/// Hands a ped taken by [`claim_as_mission_entity_locked`] back to the game's population.
///
/// # Safety
/// Script thread, under `RVA_NATIVES_LOCK`.
pub unsafe fn release_mission_entity_locked(ped: usize) {
    let b = base();
    if b == 0
        || local_player_ped() == Some(ped)
        || !extra_native_ok("SET_ENTITY_AS_NO_LONGER_NEEDED")
    {
        return;
    }
    let Some(mut r) = (unsafe { entity_to_ref16_locked(ped) }) else {
        return;
    };
    unsafe {
        let release: unsafe extern "win64" fn(*mut EntityRef16) =
            std::mem::transmute(b + RVA_SET_ENTITY_AS_NO_LONGER_NEEDED);
        release(&mut r);
    }
}

/// A police officer busy with a suspect: fighting anyone, or arresting someone.
///
/// # Safety
/// Script thread, under `RVA_NATIVES_LOCK`.
pub unsafe fn is_cop_engaged_locked(ped: usize) -> bool {
    let b = base();
    if b == 0
        || !is_ped_live(ped)
        || !extra_native_ok("IS_PED_A_COP")
        || !extra_native_ok("IS_PED_IN_COMBAT")
        || !extra_native_ok("IS_PED_ARRESTING")
    {
        return false;
    }
    unsafe {
        let cop: unsafe extern "win64" fn(usize) -> u8 = std::mem::transmute(b + RVA_IS_PED_A_COP);
        if cop(ped) == 0 {
            return false;
        }
        let any_target = [0u64; 2];
        let combat: unsafe extern "win64" fn(usize, *const [u64; 2]) -> u8 =
            std::mem::transmute(b + RVA_IS_PED_IN_COMBAT);
        let arresting: unsafe extern "win64" fn(usize) -> u8 =
            std::mem::transmute(b + RVA_IS_PED_ARRESTING);
        combat(ped, &any_target) != 0 || arresting(ped) != 0
    }
}
