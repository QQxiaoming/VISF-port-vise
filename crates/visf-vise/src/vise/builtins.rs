//! Typed wrappers over VISE v1.0.0 `VISE::_*` built-in natives (Host ABI 1.11).
//!
//! Every wrapper delegates to [`super::call_vise_builtin`], which must be called on VISE's
//! script thread. Argument encoding follows `vise::NativeCall` in VISE's `sdk/include/vise.hpp`:
//! handles occupy two slots `[lo, hi]`, `i32`/`u32`/`bool` occupy one slot zero-extended, and
//! `f32` occupies one slot holding its IEEE-754 bit pattern in the low 32 bits.
//!
//! `EntityRef16` is layout-identical to `vise::NativeHandle`, so VISF's script handles can be
//! passed directly without conversion. A missing/refused built-in returns `None` so callers
//! degrade gracefully instead of relying on unverified game RVAs.
//!
//! The complete POOL / LAW / PED_BONE surface is typed here as the VISE 1.2.0 native SDK;
//! not every wrapper has a caller yet.

#![allow(dead_code)]

use crate::runtime::rva::EntityRef16;
use crate::util::math::Vec3;

use super::{BuiltinReturns, call_vise_builtin};

// ---- VISE::_POOL_* ("VISEPL..") ---------------------------------------------------------------
pub(crate) const POOL_GET_CAPACITY: u64 = 0x5649_5345_504C_4350;
pub(crate) const POOL_GET_COUNT: u64 = 0x5649_5345_504C_4354;
pub(crate) const POOL_SNAPSHOT: u64 = 0x5649_5345_504C_534E;
pub(crate) const POOL_SNAPSHOT_AT: u64 = 0x5649_5345_504C_5341;
pub(crate) const POOL_FIND_NEAREST: u64 = 0x5649_5345_504C_464E;
pub(crate) const POOL_COUNT_IN_RADIUS: u64 = 0x5649_5345_504C_4352;

/// `vise::pools::Kind` values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub(crate) enum PoolKind {
    Ped = 0,
    Vehicle = 1,
    Object = 2,
}

// ---- VISE::_LAW_* ("VISELAW.") ----------------------------------------------------------------
pub(crate) const LAW_GET_PED_STATE: u64 = 0x5649_5345_4C41_5753;
pub(crate) const LAW_GET_PED_FLAGS: u64 = 0x5649_5345_4C41_5746;
pub(crate) const LAW_SET_PED_FLAG: u64 = 0x5649_5345_4C41_5742;
pub(crate) const LAW_GET_MAX_WANTED: u64 = 0x5649_5345_4C41_574D;
pub(crate) const LAW_GET_THREAT_STATE: u64 = 0x5649_5345_4C41_5754;
pub(crate) const LAW_GET_PED_INCIDENT_ID: u64 = 0x5649_5345_4C41_5749;

/// `VISE::_LAW_GET_PED_STATE` result: `{ wanted_level, wanted_score, num_pursuers }`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct LawPedState {
    pub(crate) wanted_level: i32,
    pub(crate) wanted_score: i32,
    pub(crate) num_pursuers: i32,
}

// ---- VISE::_PED_BONE_* ("VISEPB..") -----------------------------------------------------------
pub(crate) const PED_BONE_SET_ROTATION: u64 = 0x5649_5345_5042_5352;
pub(crate) const PED_BONE_SET_OFFSET: u64 = 0x5649_5345_5042_534F;
pub(crate) const PED_BONE_SET_SCALE: u64 = 0x5649_5345_5042_5353;
pub(crate) const PED_BONE_CLEAR: u64 = 0x5649_5345_5042_434C;
pub(crate) const PED_BONE_CLEAR_ALL: u64 = 0x5649_5345_5042_4341;
pub(crate) const PED_BONE_OVERRIDE_COUNT: u64 = 0x5649_5345_5042_4F43;
pub(crate) const PED_BONE_COUNT: u64 = 0x5649_5345_5042_4354;

#[inline]
fn f32_arg(v: f32) -> u64 {
    u64::from(v.to_bits())
}

#[inline]
fn i32_arg(v: i32) -> u64 {
    u64::from(v as u32)
}

#[inline]
fn handle_args(h: EntityRef16) -> [u64; 2] {
    h.0
}

fn handle_return(ret: &BuiltinReturns) -> Option<EntityRef16> {
    let lo = ret.u64_at(0)?;
    let hi = ret.u64_at(1)?;
    let h = EntityRef16([lo, hi]);
    (lo != 0 || hi != 0).then_some(h)
}

/// True when the ped has an active law pursuit or an open law incident, i.e. police business
/// that an ambient NPC scene must not interrupt.
pub(crate) fn law_ped_engaged(ped: EntityRef16) -> bool {
    if let Some(state) = law_ped_state(ped)
        && (state.num_pursuers > 0 || state.wanted_level > 0 || state.wanted_score > 0)
    {
        return true;
    }
    law_ped_incident_id(ped).is_some_and(|id| id != 0)
}

// ---- POOL -------------------------------------------------------------------------------------

pub(crate) fn pool_get_capacity(kind: PoolKind) -> Option<i32> {
    call_vise_builtin(POOL_GET_CAPACITY, &[i32_arg(kind as i32)])
        .ok()?
        .i32_at(0)
}

pub(crate) fn pool_get_count(kind: PoolKind) -> Option<i32> {
    call_vise_builtin(POOL_GET_COUNT, &[i32_arg(kind as i32)])
        .ok()?
        .i32_at(0)
}

pub(crate) fn pool_snapshot(kind: PoolKind) -> Option<i32> {
    call_vise_builtin(POOL_SNAPSHOT, &[i32_arg(kind as i32)])
        .ok()?
        .i32_at(0)
}

pub(crate) fn pool_snapshot_at(kind: PoolKind, index: i32) -> Option<EntityRef16> {
    let ret = call_vise_builtin(POOL_SNAPSHOT_AT, &[i32_arg(kind as i32), i32_arg(index)]).ok()?;
    handle_return(&ret)
}

pub(crate) fn pool_find_nearest(
    kind: PoolKind,
    pos: Vec3,
    max_radius: f32,
    exclude: EntityRef16,
) -> Option<EntityRef16> {
    let args = [
        i32_arg(kind as i32),
        f32_arg(pos.x),
        f32_arg(pos.y),
        f32_arg(pos.z),
        f32_arg(max_radius),
        exclude.0[0],
        exclude.0[1],
    ];
    let ret = call_vise_builtin(POOL_FIND_NEAREST, &args).ok()?;
    handle_return(&ret)
}

pub(crate) fn pool_count_in_radius(kind: PoolKind, pos: Vec3, radius: f32) -> Option<i32> {
    let args = [
        i32_arg(kind as i32),
        f32_arg(pos.x),
        f32_arg(pos.y),
        f32_arg(pos.z),
        f32_arg(radius),
    ];
    call_vise_builtin(POOL_COUNT_IN_RADIUS, &args)
        .ok()?
        .i32_at(0)
}

// ---- LAW --------------------------------------------------------------------------------------

pub(crate) fn law_ped_state(ped: EntityRef16) -> Option<LawPedState> {
    let ret = call_vise_builtin(LAW_GET_PED_STATE, &handle_args(ped)).ok()?;
    if !ret.bool_at(0)? {
        return None;
    }
    Some(LawPedState {
        wanted_level: ret.i32_at(1)?,
        wanted_score: ret.i32_at(2)?,
        num_pursuers: ret.i32_at(3)?,
    })
}

pub(crate) fn law_ped_flags(ped: EntityRef16) -> Option<u32> {
    let ret = call_vise_builtin(LAW_GET_PED_FLAGS, &handle_args(ped)).ok()?;
    if !ret.bool_at(0)? {
        return None;
    }
    ret.u64_at(1).map(|v| v as u32)
}

pub(crate) fn law_set_ped_flag(ped: EntityRef16, bit: i32, enabled: bool) -> Option<bool> {
    let args = [
        ped.0[0],
        ped.0[1],
        i32_arg(bit),
        u64::from(u8::from(enabled)),
    ];
    call_vise_builtin(LAW_SET_PED_FLAG, &args).ok()?.bool_at(0)
}

pub(crate) fn law_max_wanted() -> Option<i32> {
    call_vise_builtin(LAW_GET_MAX_WANTED, &[]).ok()?.i32_at(0)
}

pub(crate) fn law_threat_state(ped: EntityRef16) -> Option<i32> {
    call_vise_builtin(LAW_GET_THREAT_STATE, &handle_args(ped))
        .ok()?
        .i32_at(0)
}

pub(crate) fn law_ped_incident_id(ped: EntityRef16) -> Option<i32> {
    call_vise_builtin(LAW_GET_PED_INCIDENT_ID, &handle_args(ped))
        .ok()?
        .i32_at(0)
}

// ---- PED_BONE ---------------------------------------------------------------------------------

pub(crate) fn ped_bone_set_rotation(
    ped: EntityRef16,
    bone: i32,
    rx_deg: f32,
    ry_deg: f32,
    rz_deg: f32,
    blend: f32,
) -> Option<bool> {
    let args = [
        ped.0[0],
        ped.0[1],
        i32_arg(bone),
        f32_arg(rx_deg),
        f32_arg(ry_deg),
        f32_arg(rz_deg),
        f32_arg(blend),
    ];
    call_vise_builtin(PED_BONE_SET_ROTATION, &args)
        .ok()?
        .bool_at(0)
}

pub(crate) fn ped_bone_set_offset(
    ped: EntityRef16,
    bone: i32,
    ox: f32,
    oy: f32,
    oz: f32,
    blend: f32,
) -> Option<bool> {
    let args = [
        ped.0[0],
        ped.0[1],
        i32_arg(bone),
        f32_arg(ox),
        f32_arg(oy),
        f32_arg(oz),
        f32_arg(blend),
    ];
    call_vise_builtin(PED_BONE_SET_OFFSET, &args)
        .ok()?
        .bool_at(0)
}

pub(crate) fn ped_bone_set_scale(
    ped: EntityRef16,
    bone: i32,
    sx: f32,
    sy: f32,
    sz: f32,
    blend: f32,
) -> Option<bool> {
    let args = [
        ped.0[0],
        ped.0[1],
        i32_arg(bone),
        f32_arg(sx),
        f32_arg(sy),
        f32_arg(sz),
        f32_arg(blend),
    ];
    call_vise_builtin(PED_BONE_SET_SCALE, &args)
        .ok()?
        .bool_at(0)
}

pub(crate) fn ped_bone_clear(ped: EntityRef16, bone: i32) -> Option<bool> {
    let args = [ped.0[0], ped.0[1], i32_arg(bone)];
    call_vise_builtin(PED_BONE_CLEAR, &args).ok()?.bool_at(0)
}

pub(crate) fn ped_bone_clear_all(ped: EntityRef16) -> Option<bool> {
    call_vise_builtin(PED_BONE_CLEAR_ALL, &handle_args(ped))
        .ok()?
        .bool_at(0)
}

pub(crate) fn ped_bone_override_count(ped: EntityRef16) -> Option<i32> {
    call_vise_builtin(PED_BONE_OVERRIDE_COUNT, &handle_args(ped))
        .ok()?
        .i32_at(0)
}

pub(crate) fn ped_bone_count(ped: EntityRef16) -> Option<i32> {
    call_vise_builtin(PED_BONE_COUNT, &handle_args(ped))
        .ok()?
        .i32_at(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_arg_encoding_matches_vise_native_call() {
        assert_eq!(f32_arg(1.5), u64::from(1.5_f32.to_bits()));
        assert_eq!(i32_arg(-1), 0xFFFF_FFFF_u64);
        let h = EntityRef16([0x1234, 0x5678]);
        assert_eq!(handle_args(h), [0x1234, 0x5678]);
        let ret = BuiltinReturns {
            count: 4,
            slots: [1, 3, -7_i32 as u32 as u64, 2],
        };
        assert_eq!(ret.bool_at(0), Some(true));
        assert_eq!(ret.i32_at(2), Some(-7));
        assert_eq!(ret.i32_at(4), None);
        let empty = BuiltinReturns::default();
        assert_eq!(handle_return(&empty), None);
        let handle_ret = BuiltinReturns {
            count: 2,
            slots: [0x1234, 0x5678, 0, 0],
        };
        assert_eq!(handle_return(&handle_ret), Some(h));
    }
}
