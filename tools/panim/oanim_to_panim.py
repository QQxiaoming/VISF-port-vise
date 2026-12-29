#!/usr/bin/env python3
"""
oanim_to_panim.py — Convert OStimGTA `.oanim` v2 clips + OStim scene metadata
into VISF drop-in `.panim` v1 animation packs.

Pipeline:
  Skyrim OStim HKX --(OStimGTA/tools/convert_ostim.py)--> `ostimgta/animations/*.oanim`
                   --(this script)--> `VISF/assets/packs/ostim_*/<stage>.panim` + `pack.json`

The retargeting mirrors `OStimGTA/src/skeleton_engine.h` (bindActorSkeleton /
applyPoseToActor) exactly:
  * canonical Skyrim basis (Right=+X, Forward=+Y, Up=+Z) -> RAGE Z-up via C=Rz(180)
  * delta_g = C * qDelta * C^-1
  * target_world = delta_g * qRestAlign * bindObjQ
  * local_q = conj(parent_world) * target_world
  * height-proportional spine distribution across SKEL_Spine0..6 and smooth
    SLOT_SPINE2 -> SLOT_NECK blend across SKEL_Neck0..2
  * root translation uses the same SKYRIM_SCALE / TARGET_FLOOR_Z constants as
    `hkx_to_panim.py`, so `solve_stage_alignment` and the VISF runtime stay consistent.

Pure Python 3.10+ standard library (no numpy required).
"""

from __future__ import annotations

import argparse
import array
import collections
import glob
import json
import math
import os
import struct
import sys
from typing import Dict, List, Optional, Sequence, Tuple

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
if SCRIPT_DIR not in sys.path:
    sys.path.insert(0, SCRIPT_DIR)

from compile_pack import joaat32  # noqa: E402
import hkx_to_panim as hp  # noqa: E402

# ---------------------------------------------------------------------------
# Constants (mirrors OStimGTA/src/skeleton_engine.h & VISF/tools/panim/hkx_to_panim.py)
# ---------------------------------------------------------------------------

OANIM_MAGIC = b"OANM"
C = hp.Q_SKYRIM_TO_target          # (0, 0, 1, 0), Rz(180) == qBasis in OStimGTA_skeleton_dump.json
C_INV = hp.q_conj(C)
SKYRIM_TO_METERS = 1.0 / 70.0
ROOT_SCALE = hp.SKYRIM_SCALE / SKYRIM_TO_METERS   # 0.917, matches hkx_to_panim.py
TARGET_FLOOR_Z = hp.TARGET_FLOOR_Z                # -0.965

PANIM_MAGIC = b"PANM"
PANIM_VERSION = 1

# Canonical Skyrim bind directions (OStim1PStandingM_0.hkx frame 0) from skeleton_engine.h
SKY_LUARM = (-0.205190, -0.117731, -0.971615)
SKY_RUARM = (+0.205190, -0.117731, -0.971615)
SKY_LFARM = (-0.226125, +0.455965, -0.860792)
SKY_RFARM = (+0.226125, +0.455965, -0.860792)
SKY_LHAND = (-0.131281, +0.258857, -0.956953)
SKY_RHAND = (+0.131281, +0.258857, -0.956953)
SKY_LPALM_S = (+0.233422, +0.972265, +0.014668)
SKY_RPALM_S = (-0.233422, +0.972265, +0.014668)
SKY_HIP_NECK = (-0.001029, -0.131032, +0.991378)
SKY_LSHLDR = (-0.1858, -0.1118, +0.5342)
SKY_RSHLDR = (+0.1858, -0.1118, +0.5342)
K_SKY_SPINE_FRACS = (0.0855, 0.2794, 0.5024, 1.0)
K_SKY_HIP_H = 0.981864
K_SKY_MOUTH_H = 1.6641
K_CLAV_TARGET_BLEND_W = 0.85

# Direct slot -> GTA bone mapping (matches kDirectBoneMap in skeleton_engine.h)
DIRECT_SLOT_MAP: Dict[int, str] = {
    0: "SKEL_Pelvis",
    5: "SKEL_Head",
    6: "SKEL_L_Clavicle", 7: "SKEL_L_UpperArm", 8: "SKEL_L_Forearm", 9: "SKEL_L_Hand",
    10: "SKEL_R_Clavicle", 11: "SKEL_R_UpperArm", 12: "SKEL_R_Forearm", 13: "SKEL_R_Hand",
    14: "SKEL_L_Thigh", 15: "SKEL_L_Calf", 16: "SKEL_L_Foot", 17: "SKEL_L_Toe0",
    18: "SKEL_R_Thigh", 19: "SKEL_R_Calf", 20: "SKEL_R_Foot", 21: "SKEL_R_Toe0",
}
for _side, _base in (("L", 22), ("R", 37)):
    for _f in range(5):
        for _seg in range(3):
            DIRECT_SLOT_MAP[_base + _f * 3 + _seg] = (
                f"SKEL_{_side}_Finger{_f}{_seg}" if _f == 0
                else f"SKEL_{_side}_Finger{_f}{_seg + 1}"
            )
BONE_TO_DIRECT_SLOT = {v: k for k, v in DIRECT_SLOT_MAP.items()}

SPINE_BONES = [f"SKEL_Spine{i}" for i in range(7)]
NECK_BONES = [f"SKEL_Neck{i}" for i in range(3)]


# ---------------------------------------------------------------------------
# Quaternion / vector helpers (xyzw convention, pure Python)
# ---------------------------------------------------------------------------

def v_norm(v: Sequence[float]) -> Optional[Tuple[float, float, float]]:
    n = math.sqrt(sum(x * x for x in v))
    if n < 1e-9:
        return None
    return (v[0] / n, v[1] / n, v[2] / n)


def v_dot(a: Sequence[float], b: Sequence[float]) -> float:
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def v_sub(a: Sequence[float], b: Sequence[float]) -> Tuple[float, float, float]:
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def v_cross(a: Sequence[float], b: Sequence[float]) -> Tuple[float, float, float]:
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def q_norm(q: Sequence[float]) -> Tuple[float, float, float, float]:
    n = math.sqrt(sum(x * x for x in q))
    if n < 1e-8:
        return (0.0, 0.0, 0.0, 1.0)
    return (q[0] / n, q[1] / n, q[2] / n, q[3] / n)


def q_slerp(a: Sequence[float], b: Sequence[float], t: float) -> Tuple[float, float, float, float]:
    d = v_dot(a, b) + a[3] * b[3]
    if d < 0.0:
        b = (-b[0], -b[1], -b[2], -b[3])
        d = -d
    if d > 0.9995:
        return q_norm(tuple(a[i] + t * (b[i] - a[i]) for i in range(4)))
    theta = math.acos(min(1.0, max(-1.0, d)))
    s = math.sin(theta)
    w1 = math.sin((1.0 - t) * theta) / s
    w2 = math.sin(t * theta) / s
    return q_norm(tuple(w1 * a[i] + w2 * b[i] for i in range(4)))


def shortest_arc_quat(a: Sequence[float], b: Sequence[float]) -> Tuple[float, float, float, float]:
    na, nb = v_norm(a), v_norm(b)
    if na is None or nb is None:
        return (0.0, 0.0, 0.0, 1.0)
    d = v_dot(na, nb)
    if d < -0.999999:
        axis = v_cross((1.0, 0.0, 0.0), na)
        if v_norm(axis) is None:
            axis = v_cross((0.0, 1.0, 0.0), na)
        return q_norm((*v_norm(axis), 0.0))
    c = v_cross(na, nb)
    return q_norm((c[0], c[1], c[2], 1.0 + d))


def two_vec_align_quat(sf: Sequence[float], ss: Sequence[float],
                       df: Sequence[float], ds: Sequence[float]) -> Tuple[float, float, float, float]:
    sx, dx = v_norm(sf), v_norm(df)
    if sx is None or dx is None:
        return shortest_arc_quat(sf, df)
    sd = v_dot(ss, sx)
    sy = v_norm(v_sub(ss, tuple(sd * x for x in sx)))
    dd = v_dot(ds, dx)
    dy = v_norm(v_sub(ds, tuple(dd * x for x in dx)))
    if sy is None or dy is None:
        return shortest_arc_quat(sf, df)
    sz, dz = v_norm(v_cross(sx, sy)), v_norm(v_cross(dx, dy))
    if sz is None or dz is None:
        return shortest_arc_quat(sf, df)
    R = [[dx[i] * sx[j] + dy[i] * sy[j] + dz[i] * sz[j] for j in range(3)] for i in range(3)]
    tr = R[0][0] + R[1][1] + R[2][2]
    if tr > 0.0:
        s = math.sqrt(tr + 1.0) * 2.0
        w, x = 0.25 * s, (R[2][1] - R[1][2]) / s
        y, z = (R[0][2] - R[2][0]) / s, (R[1][0] - R[0][1]) / s
    elif R[0][0] > R[1][1] and R[0][0] > R[2][2]:
        s = math.sqrt(1.0 + R[0][0] - R[1][1] - R[2][2]) * 2.0
        x, w = 0.25 * s, (R[2][1] - R[1][2]) / s
        y, z = (R[0][1] + R[1][0]) / s, (R[0][2] + R[2][0]) / s
    elif R[1][1] > R[2][2]:
        s = math.sqrt(1.0 + R[1][1] - R[0][0] - R[2][2]) * 2.0
        y, w = 0.25 * s, (R[0][2] - R[2][0]) / s
        x, z = (R[0][1] + R[1][0]) / s, (R[1][2] + R[2][1]) / s
    else:
        s = math.sqrt(1.0 + R[2][2] - R[0][0] - R[1][1]) * 2.0
        z, w = 0.25 * s, (R[1][0] - R[0][1]) / s
        x, y = (R[0][2] + R[2][0]) / s, (R[1][2] + R[2][1]) / s
    return q_norm((x, y, z, w))


def to_gta_q(q_char: Sequence[float]) -> Tuple[float, float, float, float]:
    return q_norm(hp.q_mul(hp.q_mul(C, q_char), C_INV))


def q_char_of_vec(v_obj: Sequence[float]) -> Optional[Tuple[float, float, float]]:
    """Rotate a GTA object-space vector into canonical character space via C^-1."""
    return hp.q_rot(C_INV, v_obj)


# ---------------------------------------------------------------------------
# OStimGTA rest-pose alignment (qRestAlign), computed from the GTA bind pose
# ---------------------------------------------------------------------------

def compute_rest_align(gta_bind: dict, norm_h: float = 0.984) -> Dict[str, Tuple[float, float, float, float]]:
    P = lambda n: gta_bind[n]["world_pos"]

    def two_vec(fwd_from: str, fwd_to: str, side_from: str, side_to: str,
                sky_fwd: Sequence[float], sky_side: Sequence[float]):
        vf = v_norm(v_sub(P(fwd_to), P(fwd_from)))
        vs = v_norm(v_sub(P(side_to), P(side_from)))
        if vf is None or vs is None:
            return (0.0, 0.0, 0.0, 1.0)
        qc = two_vec_align_quat(q_char_of_vec(vf), q_char_of_vec(vs), sky_fwd, sky_side)
        return to_gta_q(qc)

    q_l_uarm = two_vec("SKEL_L_UpperArm", "SKEL_L_Forearm", "SKEL_L_Forearm", "SKEL_L_Hand", SKY_LUARM, SKY_LFARM)
    q_r_uarm = two_vec("SKEL_R_UpperArm", "SKEL_R_Forearm", "SKEL_R_Forearm", "SKEL_R_Hand", SKY_RUARM, SKY_RFARM)
    q_l_farm = two_vec("SKEL_L_Forearm", "SKEL_L_Hand", "SKEL_L_Finger41", "SKEL_L_Finger11", SKY_LFARM, SKY_LPALM_S)
    q_r_farm = two_vec("SKEL_R_Forearm", "SKEL_R_Hand", "SKEL_R_Finger41", "SKEL_R_Finger11", SKY_RFARM, SKY_RPALM_S)
    q_l_hand = two_vec("SKEL_L_Hand", "SKEL_L_Finger21", "SKEL_L_Finger41", "SKEL_L_Finger11", SKY_LHAND, SKY_LPALM_S)
    q_r_hand = two_vec("SKEL_R_Hand", "SKEL_R_Finger21", "SKEL_R_Finger41", "SKEL_R_Finger11", SKY_RHAND, SKY_RPALM_S)

    hip_mid = tuple(0.5 * (P("SKEL_L_Thigh")[i] + P("SKEL_R_Thigh")[i]) for i in range(3))
    v_hip_neck = q_char_of_vec(v_sub(P("SKEL_Neck2"), hip_mid))
    q_spine = to_gta_q(q_slerp((0.0, 0.0, 0.0, 1.0), shortest_arc_quat(v_hip_neck, SKY_HIP_NECK), 0.5))

    spine_pivot = P("SKEL_Spine0")

    def clav_align(side: str, sky_shldr: Sequence[float]):
        cl, ua = P(f"SKEL_{side}_Clavicle"), P(f"SKEL_{side}_UpperArm")
        v_raw = v_norm(q_char_of_vec(v_norm(v_sub(ua, cl))))
        if v_raw is None or not math.isfinite(norm_h) or norm_h < 0.25:
            return (0.0, 0.0, 0.0, 1.0)
        rot_d = hp.q_rot(q_spine, v_sub(cl, spine_pivot))
        cl_rel = q_char_of_vec(tuple(spine_pivot[i] + rot_d[i] - hip_mid[i] for i in range(3)))
        v_tgt = v_norm(tuple(sky_shldr[i] * norm_h - cl_rel[i] for i in range(3)))
        if v_tgt is None:
            return (0.0, 0.0, 0.0, 1.0)
        return to_gta_q(q_slerp((0.0, 0.0, 0.0, 1.0), shortest_arc_quat(v_raw, v_tgt), K_CLAV_TARGET_BLEND_W))

    rest: Dict[str, Tuple[float, float, float, float]] = {
        "SKEL_L_Clavicle": clav_align("L", SKY_LSHLDR),
        "SKEL_R_Clavicle": clav_align("R", SKY_RSHLDR),
        "SKEL_L_UpperArm": q_l_uarm,
        "SKEL_R_UpperArm": q_r_uarm,
        "SKEL_L_Forearm": q_l_farm,
        "SKEL_R_Forearm": q_r_farm,
        "SKEL_L_Hand": q_l_hand,
        "SKEL_R_Hand": q_r_hand,
    }
    for side in ("L", "R"):
        hand = rest[f"SKEL_{side}_Hand"]
        for f in range(5):
            for seg in range(3):
                n = f"SKEL_{side}_Finger{f}{seg}" if f == 0 else f"SKEL_{side}_Finger{f}{seg + 1}"
                rest[n] = hand
    for n in SPINE_BONES:
        rest[n] = q_spine
    return rest


def compute_spine_height_blend(bone_char_z: float, hip_char_z: float, neck_char_z: float,
                               spine_idx: int, spine_count: int) -> Tuple[int, int, float]:
    torso_h = neck_char_z - hip_char_z
    if math.isfinite(torso_h) and torso_h > 0.05:
        hf = (bone_char_z - hip_char_z) / torso_h
        if hf <= K_SKY_SPINE_FRACS[0]:
            return (1, 1, 0.0)
        if hf <= K_SKY_SPINE_FRACS[1]:
            return (1, 2, (hf - K_SKY_SPINE_FRACS[0]) / (K_SKY_SPINE_FRACS[1] - K_SKY_SPINE_FRACS[0]))
        if hf <= K_SKY_SPINE_FRACS[2]:
            return (2, 3, (hf - K_SKY_SPINE_FRACS[1]) / (K_SKY_SPINE_FRACS[2] - K_SKY_SPINE_FRACS[1]))
        return (3, 3, 0.0)
    u = spine_idx / max(1, spine_count - 1)
    if u <= 0.5:
        return (1, 2, u * 2.0)
    return (2, 3, (u - 0.5) * 2.0)


def build_slot_map(gta_bind: dict) -> Dict[str, Tuple[int, int, float]]:
    """Map each GTA bind bone -> (slotA, slotB, blendT). Omitted bones keep bind rotation."""
    smap: Dict[str, Tuple[int, int, float]] = dict(
        (bone, (slot, slot, 0.0)) for bone, slot in BONE_TO_DIRECT_SLOT.items() if bone in gta_bind
    )
    hip_mid = tuple(0.5 * (gta_bind["SKEL_L_Thigh"]["world_pos"][i]
                           + gta_bind["SKEL_R_Thigh"]["world_pos"][i]) for i in range(3))
    hip_z = q_char_of_vec(hip_mid)[2]
    neck_z = q_char_of_vec(gta_bind["SKEL_Neck2"]["world_pos"])[2]
    spine = [n for n in SPINE_BONES if n in gta_bind]
    for i, n in enumerate(spine):
        smap[n] = compute_spine_height_blend(
            q_char_of_vec(gta_bind[n]["world_pos"])[2], hip_z, neck_z, i, len(spine)
        )
    neck = [n for n in NECK_BONES if n in gta_bind]
    for i, n in enumerate(neck):
        v = (i + 1) / float(len(neck))
        smap[n] = (3, 4, v)
    # Spine_Root follows pelvis delta (no rest alignment)
    if "SKEL_Spine_Root" in gta_bind:
        smap["SKEL_Spine_Root"] = (0, 0, 0.0)
    return smap


# ---------------------------------------------------------------------------
# .oanim v2 reader
# ---------------------------------------------------------------------------

class OAnimClip:
    __slots__ = ("path", "flags", "duration", "fps", "num_frames", "num_bones",
                 "slots", "frames", "root_rot_delta", "spine0_off", "slot_to_idx", "annotations")

    def __init__(self, path: str):
        with open(path, "rb") as f:
            data = f.read()
        if len(data) < 48:
            raise ValueError(f"{path}: truncated header")
        magic, ver, flags, dur, fps, nf, nb, na, pelv_h, r0, r1, r2, r3 = struct.unpack_from("<4sIIffIHHf4I", data, 0)
        if magic != OANIM_MAGIC or ver != 2:
            raise ValueError(f"{path}: unsupported OAnim magic/version {magic!r} v{ver}")
        if nb not in (52, 56) or nf < 1:
            raise ValueError(f"{path}: bad bone/frame count nb={nb} nf={nf}")
        slot_table = struct.unpack_from(f"<{nb}I", data, 48)
        frame_stride = 40 + nb * 8
        off = 48 + nb * 4
        if off + nf * frame_stride > len(data):
            raise ValueError(f"{path}: truncated frame data")
        root_pos = []
        root_rot_delta = []
        spine0_off = []
        q_deltas = []
        qfmt = f"<{nb * 4}h"
        qscale = 1.0 / 32767.0
        for _ in range(nf):
            # v2 frame record (40 + 8*nb bytes):
            #   rootPos[3] (12B) | rootRotDelta[4] (16B) | spine0Off[3] (12B) | qDelta[nb][4] (8*nb B)
            rp = struct.unpack_from("<3f", data, off)
            rrd = struct.unpack_from("<4f", data, off + 12)
            s0o = struct.unpack_from("<3f", data, off + 28)
            qs = struct.unpack_from(qfmt, data, off + 40)
            root_pos.append(rp)
            root_rot_delta.append(rrd)
            spine0_off.append(s0o)
            q_deltas.append([
                (qs[b * 4] * qscale, qs[b * 4 + 1] * qscale, qs[b * 4 + 2] * qscale, qs[b * 4 + 3] * qscale)
                for b in range(nb)
            ])
            off += frame_stride
        annotations = []
        for _ in range(na):
            atime, tlen = struct.unpack_from("<fH", data, off)
            off += 6
            annotations.append((atime, data[off:off + tlen].decode("utf-8", errors="replace")))
            off += tlen
        self.path = path
        self.flags = flags
        self.duration = dur
        self.fps = fps
        self.num_frames = nf
        self.num_bones = nb
        self.slots = slot_table
        self.frames = (root_pos, q_deltas)
        self.root_rot_delta = root_rot_delta
        self.spine0_off = spine0_off
        self.slot_to_idx = {s: i for i, s in enumerate(slot_table)}
        self.annotations = annotations


# ---------------------------------------------------------------------------
# Retargeting: .oanim -> VISF actor clip
# ---------------------------------------------------------------------------

def retarget_oanim(clip: OAnimClip, gta_bind: dict, rest_align: dict, slot_map: dict,
                   rig_kind: int, max_frames: Optional[int] = None) -> dict:
    nf = clip.num_frames if max_frames is None else min(clip.num_frames, max_frames)
    fps = float(clip.fps) if clip.fps > 0.0 else 30.0
    root_pos, all_q = clip.frames
    slot_to_idx = clip.slot_to_idx
    bone_order = sorted(gta_bind.keys(), key=lambda n: gta_bind[n]["idx"])

    # Pre-allocate per-bone local rotation tracks
    local_tracks: Dict[str, List[Tuple[float, float, float, float]]] = {n: [] for n in bone_order}
    root_trans: List[Tuple[float, float, float]] = []
    zero_trans = [(0.0, 0.0, 0.0)] * nf

    for fi in range(nf):
        rp = root_pos[fi]
        root_trans.append((-float(rp[0]) * ROOT_SCALE, -float(rp[1]) * ROOT_SCALE,
                           float(rp[2]) * ROOT_SCALE + TARGET_FLOOR_Z))
        qd = all_q[fi]
        world_q: Dict[str, Tuple[float, float, float, float]] = {}
        for bn in bone_order:
            b = gta_bind[bn]
            parent = b.get("parent")
            pw = world_q.get(parent) if parent else None
            if pw is None:
                pw = (0.0, 0.0, 0.0, 1.0)
            spec = slot_map.get(bn)
            if spec is None or bn == "SKEL_ROOT":
                lq = q_norm(b["local_rot"])
            else:
                sA, sB, bt = spec
                iA, iB = slot_to_idx.get(sA), slot_to_idx.get(sB)
                if iA is None:
                    lq = q_norm(b["local_rot"])
                else:
                    qa = q_norm(qd[iA])
                    qb = q_norm(qd[iB]) if (iB is not None and bt > 0.0 and iB != iA) else qa
                    delta_char = q_slerp(qa, qb, bt) if bt > 0.0 else qa
                    delta_g = hp.q_mul(hp.q_mul(C, delta_char), C_INV)
                    q_align = rest_align.get(bn, (0.0, 0.0, 0.0, 1.0))
                    target_w = hp.q_mul(delta_g, hp.q_mul(q_align, b["world_rot"]))
                    lq = hp.q_norm(hp.q_mul(hp.q_conj(pw), hp.q_norm(target_w)))
            world_q[bn] = hp.q_norm(hp.q_mul(pw, lq))
            local_tracks[bn].append(lq)

    tracks = []
    for bn in bone_order:
        tr = {"bone_hash": joaat32(bn), "name": bn, "rot": local_tracks[bn]}
        if bn == "SKEL_ROOT":
            tr["trans"] = root_trans
        elif bn in ("SKEL_Pelvis", "SKEL_Spine_Root"):
            tr["trans"] = zero_trans
        tracks.append(tr)
    return {
        "rig_kind": rig_kind,
        "root_offset": (0.0, 0.0, 0.0),
        "root_yaw": 0.0,
        "tracks": tracks,
        "frame_count": nf,
        "fps": fps,
        "duration": clip.duration,
    }


def actor_fk_dict(actor: dict) -> dict:
    """Expose bone-name-keyed tracks for `hkx_to_panim.eval_target_fk_frame`."""
    tracks = []
    for tr in actor["tracks"]:
        t = dict(tr)
        if "name" in t:
            t["bone_hash"] = t["name"]
        tracks.append(t)
    return {"rig_kind": actor["rig_kind"], "tracks": tracks}


# ---------------------------------------------------------------------------
# Fast .panim v1 writer (binary-compatible with compile_pack.write_panim)
# ---------------------------------------------------------------------------

def write_panim_fast(path: str, fps: float, frame_count: int, looping: bool, actors: List[dict]) -> int:
    total_tracks = sum(len(a["tracks"]) for a in actors)
    duration = max(0.0, (frame_count - 1) / fps) if frame_count > 1 else (1.0 / fps)
    flags = 1 if looping else 0
    parts = [struct.pack("<4sHHfIHHIfI", PANIM_MAGIC, PANIM_VERSION, flags, float(fps),
                         int(frame_count), len(actors), 0, total_tracks, float(duration), 0)]
    for actor in actors:
        ox, oy, oz = actor.get("root_offset", (0.0, 0.0, 0.0))
        parts.append(struct.pack("<ffffHHIII", float(ox), float(oy), float(oz),
                                 float(actor.get("root_yaw", 0.0)), len(actor["tracks"]),
                                 int(actor.get("rig_kind", 0)), 0, 0, 0))
        for tr in actor["tracks"]:
            bh = tr["bone_hash"] if isinstance(tr["bone_hash"], int) else joaat32(tr["bone_hash"])
            rot, trans = tr.get("rot"), tr.get("trans")
            ch = (1 if rot is not None else 0) | (2 if trans is not None else 0)
            parts.append(struct.pack("<IB3x", bh, ch))
            if rot is not None:
                flat = array.array("f")
                for q in rot:
                    n = math.sqrt(q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3])
                    if n > 1e-8:
                        flat.extend((q[0] / n, q[1] / n, q[2] / n, q[3] / n))
                    else:
                        flat.extend((0.0, 0.0, 0.0, 1.0))
                parts.append(flat.tobytes())
            if trans is not None:
                flat = array.array("f")
                for t in trans:
                    flat.extend((float(t[0]), float(t[1]), float(t[2])))
                parts.append(flat.tobytes())
    buf = b"".join(parts)
    os.makedirs(os.path.dirname(os.path.abspath(path)), exist_ok=True)
    with open(path, "wb") as f:
        f.write(buf)
    return len(buf)


# ---------------------------------------------------------------------------
# Scene discovery & pack grouping
# ---------------------------------------------------------------------------

ANCHOR_BY_FOLDER = {
    "OStim2P": "bed",
    "OStimBed2P": "bed",
    "OStimDoubleBedLeft2P": "bed",
    "OStimDoubleBedRight2P": "bed",
    "OStimSingleBedLeft2P": "bed",
    "OStimSingleBedRight2P": "bed",
    "OStimBench2P": "couch",
    "OStimChair2P": "chair",
    "OStimTable2P": "table",
    "OStimCookingPot2P": "table",
    "OStimShelf2P": "table",
    "OStimWall2P": "wall",
    "OStim3P": "bed",
    "OStimChair3P": "chair",
}


def sex_list(scene: dict) -> str:
    out = []
    for a in scene.get("actors", []):
        s = a.get("intendedSex", "any")
        out.append("M" if s == "male" else ("F" if s == "female" else "?"))
    return "".join(out)


def infer_sexes(scene: dict, base: str) -> Optional[str]:
    sexes = sex_list(scene)
    if "?" not in sexes:
        return sexes
    # OStim uses "any" for actor 0 in many MF scenes; infer from the animation base
    # (strip trailing speed/stage suffix such as `_s1`, `_s4` before checking the token)
    import re
    core = re.sub(r"(?:_s\d+|_\d+)$", "", base.lower())
    if core.endswith("ff"):
        return "F" * len(sexes)
    if core.endswith("mf"):
        return "M" + "F" * (len(sexes) - 1)
    if core.endswith("mm"):
        return "M" * len(sexes)
    return None


def contact_info(scene: dict) -> Tuple[str, str, float]:
    """Return (alignment_mode, contact_mode, oral_mouth_open) inferred from actions/tags."""
    actions = " ".join(str(a.get("type", "")).lower() for a in scene.get("actions", []))
    tags = " ".join(t.lower() for t in scene.get("tags", []))
    blob = actions + " " + tags
    if "analsex" in actions or "anal" in tags:
        return ("none", "Anal", 0.0)
    if "vaginalsex" in actions or "vaginal" in blob:
        return ("vaginal", "Vaginal", 0.0)
    if any(k in blob for k in ("blowjob", "deepthroat", "oralsex", "sucking")):
        return ("oral", "Oral", 1.0)
    if "cunnilingus" in blob or "facesit" in blob:
        return ("cunnilingus", "Oral", 1.0)
    if "kiss" in blob:
        return ("kiss", "Foreplay", 0.0)
    if any(k in blob for k in ("handjob", "fingering", "footjob", "buttjob", "grinding", "masturbat")):
        return ("none", "Foreplay", 0.0)
    return ("none", "None", 0.0)


def oral_role(scene: dict, sexes: str) -> str:
    actions = " ".join(str(a.get("type", "")).lower() for a in scene.get("actions", []))
    tags = " ".join(t.lower() for t in scene.get("tags", []))
    blob = actions + " " + tags
    if "cunnilingus" in blob:
        return "MaleToFemale" if sexes.startswith("M") else "None"
    if any(k in blob for k in ("blowjob", "deepthroat", "oralsex")):
        return "FemaleToMale" if sexes.startswith("M") else "None"
    return "None"


def discover_stages(scenes_dir: str, manifest: dict) -> List[dict]:
    anims = manifest.get("animations", {})
    stages: Dict[str, dict] = {}
    for path in sorted(glob.glob(os.path.join(scenes_dir, "**", "*.json"), recursive=True)):
        try:
            scene = json.load(open(path, "r", encoding="utf-8"))
        except Exception:
            continue
        if scene.get("modpack") != "OStim":
            continue
        folder = os.path.basename(os.path.dirname(path))
        # Scene files live in .../OStim/<AnchorFolder>/<Sex|idle|sexual>/.../Scene.json
        parts = os.path.relpath(path, scenes_dir).split(os.sep)
        anchor_folder = parts[1] if len(parts) > 1 and parts[0] == "OStim" else (parts[0] if parts else folder)
        anchor = ANCHOR_BY_FOLDER.get(anchor_folder)
        is_solo_folder = anchor_folder.endswith("1P")
        if anchor is None and not is_solo_folder:
            continue
        speeds = scene.get("speeds", [])
        if not speeds:
            continue
        tags = tuple(scene.get("tags", []))
        actions = tuple(sorted(set(str(a.get("type", "")) for a in scene.get("actions", []))))
        for sp in speeds:
            base = str(sp.get("animation", "")).strip().lower()
            if not base:
                continue
            sexes = infer_sexes(scene, base)
            if sexes is None:
                continue
            if len(sexes) == 3:
                if sexes == "MFF":
                    pack_id, anchor = "ostim_trio_mff", "trio_mff"
                elif sexes == "MMF":
                    pack_id, anchor, sexes = "ostim_trio_mmf", "trio_mmf", "MFM"
                elif sexes == "FFF":
                    pack_id, anchor = "ostim_trio_fff", "trio_fff"
                else:
                    continue
            elif len(sexes) == 2:
                if sexes == "MF":
                    pack_id = f"ostim_{anchor}_mf"
                elif sexes == "FF":
                    pack_id, anchor = "ostim_pair_ff", "pair_ff"
                else:
                    continue  # VISF check_cast has no MM anchor
            else:
                if not is_solo_folder:
                    continue
                pack_id, anchor = "ostim_1p_solo", "solo"
            keys = [f"{base}_{i}" for i in range(len(sexes))]
            if any(k not in anims for k in keys):
                continue
            if base in stages:
                continue
            label = base.replace("ostim", "").replace("_", " ").strip().title()
            stages[base] = {
                "base": base,
                "pack_id": pack_id,
                "anchor": anchor,
                "sexes": sexes,
                "keys": keys,
                "label": label,
                "tags": tags,
                "actions": actions,
                "folder": anchor_folder,
            }

    # Recover clips that exist in the .oanim manifest but are not referenced by any
    # scene JSON: complete 2-actor `_0`/`_1` pairs, and single-actor 1P/redress clips.
    import re
    for key in sorted(anims):
        if key.endswith("_0"):
            base = key[:-2]
            keys = [f"{base}_0", f"{base}_1"] if f"{base}_1" in anims else [key]
        elif not re.search(r"_\d+$", key):
            base = key
            keys = [key]
        else:
            continue
        if base in stages:
            continue
        core = re.sub(r"(?:_s\d+|_\d+)$", "", base.lower())
        src_rel = str(anims[key].get("sourceRel", ""))
        src_folder = src_rel.split("/")[0] if "/" in src_rel else ""
        if len(keys) == 2:
            if core.endswith("ff"):
                sexes, pack_id, anchor = "FF", "ostim_pair_ff", "pair_ff"
            elif core.endswith("mf"):
                anchor = ANCHOR_BY_FOLDER.get(src_folder)
                if anchor is None:
                    continue
                sexes, pack_id = "MF", f"ostim_{anchor}_mf"
            else:
                continue
        else:
            # Single-actor 1P idle / redress clips (no paired actor track).
            if not ("1p" in core or core.startswith("ostimredress") or src_folder.lower().endswith("1p")):
                continue
            if not core.endswith(("m", "f")):
                continue
            sexes = "M" if core.endswith("m") else "F"
            pack_id, anchor = "ostim_1p_solo", "solo"
        stages[base] = {
            "base": base,
            "pack_id": pack_id,
            "anchor": anchor,
            "sexes": sexes,
            "keys": keys,
            "label": base.replace("ostim", "").replace("_", " ").strip().title(),
            "tags": (),
            "actions": (),
            "folder": ANCHOR_BY_FOLDER.get(src_folder, ""),
        }
    return sorted(stages.values(), key=lambda s: s["base"])


def rig_kinds(sexes: str) -> List[int]:
    return [0 if c == "M" else 1 for c in sexes]


# ---------------------------------------------------------------------------
# Main conversion
# ---------------------------------------------------------------------------

def run(oanim_dir: str, scenes_dir: str, out_packs_dir: str,
        rigs_dir: str, pack_filter: Optional[set] = None,
        limit_per_pack: Optional[int] = None, ground_only: bool = False,
        verify: bool = True, default_speed: float = 2.0) -> dict:
    manifest = json.load(open(os.path.join(oanim_dir, "animations", "manifest.json"), "r", encoding="utf-8"))
    gta_mr1 = json.load(open(os.path.join(rigs_dir, "target_mr1_bind.json"), "r", encoding="utf-8"))
    gta_fr1 = json.load(open(os.path.join(rigs_dir, "target_fr1_bind.json"), "r", encoding="utf-8"))
    norm_h = 0.984
    dump_path = os.path.join(oanim_dir, "OStimGTA_skeleton_dump.json")
    if os.path.isfile(dump_path):
        try:
            b = json.load(open(dump_path, "r", encoding="utf-8")).get("basis", {})
            if b.get("gtaPelvisHeight", 0) > 0 and b.get("bindMouthHeight", 0) > 0:
                norm_h = 0.5 * (b["gtaPelvisHeight"] / K_SKY_HIP_H + b["bindMouthHeight"] / K_SKY_MOUTH_H)
                norm_h = max(0.75, min(1.25, norm_h))
        except Exception:
            pass
    binds = {0: gta_mr1, 1: gta_fr1}
    rests = {0: compute_rest_align(gta_mr1, norm_h), 1: compute_rest_align(gta_fr1, norm_h)}
    smaps = {0: build_slot_map(gta_mr1), 1: build_slot_map(gta_fr1)}
    oanim_cache: Dict[str, OAnimClip] = {}

    def get_clip(key: str) -> OAnimClip:
        if key not in oanim_cache:
            p = os.path.join(oanim_dir, "animations", f"{key}.oanim")
            if not os.path.isfile(p):
                raise FileNotFoundError(p)
            oanim_cache[key] = OAnimClip(p)
        return oanim_cache[key]

    stages = discover_stages(scenes_dir, manifest)
    if pack_filter:
        stages = [s for s in stages if s["pack_id"] in pack_filter]
    by_pack: Dict[str, List[dict]] = collections.defaultdict(list)
    for s in stages:
        by_pack[s["pack_id"]].append(s)

    report = {"packs": {}, "skipped": [], "norm_h": round(norm_h, 4), "total_stages": 0, "total_bytes": 0}
    anim_entries = manifest.get("animations", {})

    for pack_id in sorted(by_pack.keys()):
        plist = by_pack[pack_id]
        if limit_per_pack is not None:
            plist = plist[:limit_per_pack]
        pack_dir = os.path.join(out_packs_dir, pack_id)
        os.makedirs(pack_dir, exist_ok=True)
        # Stage files are overwritten in place; no bulk deletion of existing packs.
        manifest_stages = []
        built = 0
        for spec in plist:
            base, sexes = spec["base"], spec["sexes"]
            kinds = rig_kinds(sexes)
            actors = []
            try:
                clips = [get_clip(k) for k in spec["keys"]]
                nf = min(c.num_frames for c in clips)
                fps = clips[0].fps if clips[0].fps > 0 else 30.0
                for ci, (c, rk) in enumerate(zip(clips, kinds)):
                    actors.append(retarget_oanim(c, binds[rk], rests[rk], smaps[rk], rk, max_frames=nf))
            except Exception as exc:
                report["skipped"].append({"base": base, "reason": str(exc)})
                continue

            mode, contact_mode, mouth_open = ("none", "None", 0.0) if ground_only else contact_info(
                {"actions": [{"type": a} for a in spec["actions"]], "tags": list(spec["tags"])}
            )
            off0 = [0.0, 0.0, 0.0]
            off1 = [0.0, 0.0, 0.0]
            bend = 0.0
            if len(actors) >= 2:
                # Contact / floor alignment using the exact VISF alignment solver
                a0 = actor_fk_dict(actors[0])
                a1 = actor_fk_dict(actors[1])
                try:
                    o0, o1, bend, _ = hp.solve_stage_alignment(
                        a0, a1, gta_mr1, gta_fr1, nf, mode, "both"
                    )
                    off0, off1 = list(o0), list(o1)
                except Exception as exc:
                    report["skipped"].append({"base": base, "reason": f"align: {exc}"})
                    continue
                actors[0]["root_offset"] = tuple(off0)
                actors[1]["root_offset"] = tuple(off1)
                if len(actors) == 3:
                    actors[2]["root_offset"] = tuple(off1)
            else:
                # 1P clip: floor height is already baked into SKEL_ROOT translation.
                contact_mode, mouth_open = "None", 0.0

            stage_id = base
            fname = f"{stage_id}.panim"
            nbytes = write_panim_fast(os.path.join(pack_dir, fname), fps, nf, True, actors)
            if verify:
                with open(os.path.join(pack_dir, fname), "rb") as f:
                    head = f.read(32)
                magic, ver, flags, _, fc, ac, _, _, _, _ = struct.unpack("<4sHHfIHHIfI", head)
                assert magic == PANIM_MAGIC and ver == PANIM_VERSION and fc == nf and ac == len(actors)
            manifest_stages.append({
                "id": stage_id,
                "label": spec["label"],
                "file": fname,
                "loop": True,
                "default_speed": default_speed,
                "strip": "full",
                "contact_mode": contact_mode,
                "oral_role": oral_role({"actions": [{"type": a} for a in spec["actions"]],
                                        "tags": list(spec["tags"])}, sexes) if not ground_only else "None",
                "oral_mouth_open": mouth_open,
                "baked_alignment": len(actors) <= 2,
                "actor0_offset": off0,
                "actor1_offset": off1,
                "penis_bend_deg": bend,
                "source": base,
            })
            built += 1
            report["total_stages"] += 1
            report["total_bytes"] += nbytes

        pack_manifest = {
            "id": pack_id,
            "name": "OStim " + pack_id.replace("ostim_", "").replace("_", " ").title(),
            "version": 1,
            "anchor_type": by_pack[pack_id][0]["anchor"],
            "stages": manifest_stages,
        }
        with open(os.path.join(pack_dir, "pack.json"), "w", encoding="utf-8") as f:
            json.dump(pack_manifest, f, indent=2, ensure_ascii=False)
        report["packs"][pack_id] = {"anchor": pack_manifest["anchor_type"], "stages": built}
        print(f"[OK] {pack_id:22s} anchor={pack_manifest['anchor_type']:10s} stages={built}", flush=True)
    return report


def main() -> None:
    default_root = "/home/qqm/Videos/gta6mod"
    ap = argparse.ArgumentParser(description="Convert OStimGTA .oanim packs to VISF .panim packs")
    ap.add_argument("--oanim-dir", default=os.path.join(default_root, "ostimgta"))
    ap.add_argument("--scenes-dir", default=os.path.join(default_root, "ostimgta", "data", "scenes"))
    ap.add_argument("--out-dir", default=os.path.join(SCRIPT_DIR, "..", "..", "assets", "packs"))
    ap.add_argument("--rigs-dir", default=os.path.join(SCRIPT_DIR, "rigs"))
    ap.add_argument("--packs", default="", help="Comma-separated pack IDs to convert (empty = all)")
    ap.add_argument("--limit-per-pack", type=int, default=None, help="Cap number of stages per pack")
    ap.add_argument("--ground-only", action="store_true", help="Ground actors without contact alignment")
    ap.add_argument("--no-verify", action="store_true")
    ap.add_argument("--speed", type=float, default=2.0, help="Default playback speed written to pack.json (default 2.0)")
    ap.add_argument("--report", default="", help="Optional path to write JSON conversion report")
    args = ap.parse_args()

    pack_filter = set(p.strip() for p in args.packs.split(",") if p.strip()) or None
    report = run(
        oanim_dir=args.oanim_dir,
        scenes_dir=args.scenes_dir,
        out_packs_dir=os.path.abspath(args.out_dir),
        rigs_dir=args.rigs_dir,
        pack_filter=pack_filter,
        limit_per_pack=args.limit_per_pack,
        ground_only=args.ground_only,
        verify=not args.no_verify,
        default_speed=args.speed,
    )
    print(f"Done: {report['total_stages']} stages, {report['total_bytes']/1048576:.1f} MiB, "
          f"{len(report['skipped'])} skipped", flush=True)
    if args.report:
        with open(args.report, "w", encoding="utf-8") as f:
            json.dump(report, f, indent=2, ensure_ascii=False)


if __name__ == "__main__":
    main()
