#!/usr/bin/env python3
"""Derive pole-grip hand coordinates directly from RPF9-decoded animation data.

Data sources (all offline, no in-game telemetry required):
  1. `vicerpf convert <model.zft> --clip <dict.zcd> -o <out>` -> glTF with the fr1 skeleton
  2. `vicerpf convert <dict.zcd> -o <out>` -> `<dict>.zcd.json` with every animation track
     (bone rotations / translations + `moverabsolutetranslation`), 30 fps
  3. `vicerpf cat <dict.zcd> > <dict>` -> raw decoded RSC8 body with the clip-name buckets
     and each clip's playback window `[start, end]` in the animation's timeline
  4. `tools/panim/rigs/target_fr1_bind.json` -> fr1 bind skeleton (bone hash, parent,
     local translation/rotation), same game Z-up frame as the zcd tracks

Coordinate semantics (game Z-up, matching `compute_pole_move_anchor` in escort.rs):
  `grip_right` = frame-0 gripping (right) hand X relative to SKEL_ROOT
  `grip_fwd`   = frame-0 gripping (right) hand Y relative to SKEL_ROOT
  Those are exactly the `(right, fwd)` parameters consumed by `NativeDanceMove`.
  `hand_z` is the hand's height above the pelvis/root origin, useful for checking
  high hangs vs low poses and for setting `origin_z_offset` / `base_z_offset`.

Usage:
  python tools/panim/pole_grip_from_rpf.py \
      --bind tools/panim/rigs/target_fr1_bind.json \
      --json <out>/.../pose_c_and_d.zcd.json \
      --zcd <cat-output>/pose_c_and_d.zcd \
      --all
  python tools/panim/pole_grip_from_rpf.py ... --clip c_low_base_ped_00
  python tools/panim/pole_grip_from_rpf.py ... --all --compare crates/visf-vise/src/interaction/escort/catalog.rs
"""

import argparse
import json
import math
import re
import struct
import sys
from pathlib import Path


def joaat(s: str) -> int:
    h = 0
    for b in s.lower().encode():
        h = (h + b) & 0xFFFFFFFF
        h = (h + ((h << 10) & 0xFFFFFFFF)) & 0xFFFFFFFF
        h ^= h >> 6
    h = (h + ((h << 3) & 0xFFFFFFFF)) & 0xFFFFFFFF
    h ^= h >> 11
    return (h + ((h << 15) & 0xFFFFFFFF)) & 0xFFFFFFFF


def qmul(a, b):
    x1, y1, z1, w1 = a
    x2, y2, z2, w2 = b
    return (w1 * x2 + x1 * w2 + y1 * z2 - z1 * y2,
            w1 * y2 - x1 * z2 + y1 * w2 + z1 * x2,
            w1 * z2 + x1 * y2 - y1 * x2 + z1 * w2,
            w1 * w2 - x1 * x2 - y1 * y2 - z1 * z2)


def qrot(q, v):
    x, y, z, w = q
    ux, uy, uz = v
    tx = 2 * (y * uz - z * uy)
    ty = 2 * (z * ux - x * uz)
    tz = 2 * (x * uy - y * ux)
    return (ux + w * tx + y * tz - z * ty,
            uy + w * ty + z * tx - x * tz,
            uz + w * tz + x * ty - y * tx)


def qnorm(q):
    l = math.sqrt(sum(c * c for c in q))
    return tuple(c / l for c in q) if l else (0.0, 0.0, 0.0, 1.0)


class Skeleton:
    """fr1 bind skeleton, keyed by joaat32 bone name (the `bone` field of zcd tracks)."""
    def __init__(self, path: Path):
        d = json.loads(path.read_text(encoding="utf-8"))
        self.by_name = d
        self.roots = [n for n, v in d.items() if v["parent"] is None]
        self.children = {n: [] for n in d}
        for n, v in d.items():
            p = v["parent"]
            if p is not None and p in self.children:
                self.children[p].append(n)

    def world(self, rots, trans):
        out = {}
        def walk(name, pq, pp):
            v = self.by_name[name]
            h = int(v["hash"]) & 0xFFFFFFFF
            tr = trans.get(h, tuple(v["local_pos"]))
            ro = qnorm(rots.get(h, tuple(v["local_rot"])))
            wq = qmul(pq, ro)
            wp = tuple(pp[k] + qrot(pq, tr)[k] for k in range(3))
            out[name] = (wp, wq)
            for c in self.children[name]:
                walk(c, wq, wp)
        for r in self.roots:
            walk(r, (0.0, 0.0, 0.0, 1.0), (0.0, 0.0, 0.0))
        return out


class Zcd:
    """Minimal RSC8 clip-name bucket reader for a `vicerpf cat` decoded .zcd body."""
    def __init__(self, path: Path):
        self.d = path.read_bytes()

    def u16(self, o): return struct.unpack_from("<H", self.d, o)[0]
    def u32(self, o): return struct.unpack_from("<I", self.d, o)[0]
    def u64(self, o): return struct.unpack_from("<Q", self.d, o)[0]
    def f32(self, o): return struct.unpack_from("<f", self.d, o)[0]

    def ptr(self, o):
        v = self.u64(o)
        return v - 0x50000000 if 0x50000000 <= v < 0x50000000 + len(self.d) else None

    def cstr(self, o):
        e = self.d.find(b"\0", o)
        return self.d[o:e].decode("latin-1")

    def clips(self):
        b = self.ptr(0x48)
        nb = self.u32(0x50)
        out = []
        for i in range(nb):
            p = self.ptr(b + 8 * i)
            while p:
                obj = self.ptr(p + 8)
                name = Path(self.cstr(self.ptr(obj + 0x28))).stem
                ap = self.ptr(obj + 0x68)
                aobj = self.ptr(ap) if ap else None
                out.append(dict(
                    key=self.u32(p),
                    name=name,
                    dur=self.f32(obj + 0x78),
                    start=self.f32(aobj + 0x28) if aobj else 0.0,
                    end=self.f32(aobj + 0x2C) if aobj else 0.0,
                ))
                p = self.ptr(p + 0x10)
        return out


def track_value(t, f):
    v = t.get("values")
    if not v:
        return None
    if isinstance(v[0], (int, float)):
        return (v[0],) if len(v) == 1 else (v[f],)
    return tuple(v[0]) if len(v) == 1 else tuple(v[f])


def bone_hash(b: str) -> int:
    b = b or ""
    return int(b, 16) if b.startswith("0x") else (joaat(b) if b else 0)


def index_animation(a):
    rots, trans, movers = {}, {}, []
    for t in a["tracks"]:
        h = bone_hash(t.get("bone"))
        k = t["kind"]
        if k == "bonerotation":
            rots[h] = t
        elif k == "bonetranslation":
            trans[h] = t
        elif k in ("moverabsolutetranslation", "moverdeltatranslation"):
            movers.append(t)
    return rots, trans, movers


def iter_animations(path: Path):
    """Stream the `animations` objects of a `vicerpf convert <dict.zcd>` JSON.

    Large dictionaries (e.g. `delights@big_stage`) decode to ~500 MB; loading the whole
    document at once would take several GB of RAM. Every animation starts at a 6-space
    indented `{"name": ...` line, so accumulating between those boundaries suffices.
    """
    dec = json.JSONDecoder()
    buf = None
    with path.open(encoding="utf-8") as f:
        for line in f:
            if line.startswith('      {"name":'):
                if buf is not None:
                    yield dec.raw_decode(buf.lstrip())[0]
                buf = line
            elif buf is not None:
                buf += line
    if buf is not None:
        yield dec.raw_decode(buf.lstrip())[0]


def load_pole_moves(escort_rs: Path):
    """Parse `label`, `clip`, `grip_right`, `grip_fwd` from POLE_MOVES."""
    src = escort_rs.read_text(encoding="utf-8").splitlines()
    s = next(i for i, l in enumerate(src) if l.startswith("const POLE_MOVES"))
    e = next(i for i, l in enumerate(src) if l.startswith("const TWERK_MOVES"))
    cur, rows = {}, []
    for l in src[s:e]:
        for k, pat in [("label", r'label: "([^"]+)"'),
                       ("clip", r'clip: "([^"]+)"'),
                       ("gr", r"grip_right: ([-\d.]+)"),
                       ("gf", r"grip_fwd: ([-\d.]+)")]:
            m = re.search(pat, l)
            if m:
                cur[k] = m.group(1)
        if l.strip() == "}," and "label" in cur:
            rows.append(cur.copy())
            cur = {}
    return {r["clip"]: r for r in rows if "clip" in r}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--bind", type=Path, required=True, help="tools/panim/rigs/target_fr1_bind.json")
    ap.add_argument("--json", type=Path, required=True, help="vicerpf convert <dict.zcd> JSON output")
    ap.add_argument("--zcd", type=Path, required=True, help="vicerpf cat <dict.zcd> raw decoded body")
    ap.add_argument("--clip", help="single clip stem (without .clip)")
    ap.add_argument("--all", action="store_true", help="compute every clip in the dictionary")
    ap.add_argument("--compare", type=Path, help="crates/visf-vise/src/interaction/escort/catalog.rs to diff against POLE_MOVES")
    args = ap.parse_args()

    skel = Skeleton(args.bind)
    anims = list(iter_animations(args.json))
    clips = Zcd(args.zcd).clips()
    moves = load_pole_moves(args.compare) if args.compare else {}

    if args.clip:
        clips = [c for c in clips if args.clip in c["name"]]
    elif not args.all:
        clips = [c for c in clips if c["name"] in moves]

    if not clips:
        print("no matching clips", file=sys.stderr)
        return 1

    print(f"anims={len(anims)} clips={len(clips)} fps=30 (zcd timeline)")
    print(f"{'clip':42s} {'anim(s)':>7s} {'frame':>5s} {'R hand (x,y,z)':>26s} {'L hand (x,y,z)':>26s} {'mover(x,y)':>17s} {'RPF(gr,gf)':>17s} {'POLE_MOVES':>17s}")
    for c in clips:
        cand = [a for a in anims if a["seconds"] >= c["end"] - 0.02]
        if not cand:
            continue
        a = min(cand, key=lambda x: x["seconds"])
        fps = (a["frames"] - 1) / a["seconds"] if a["seconds"] > 0 else 30.0
        f = min(a["frames"] - 1, max(0, round(c["start"] * fps)))
        rots, trans, movers = index_animation(a)
        rt = {h: v for h, t in rots.items() if (v := track_value(t, f)) is not None}
        tt = {h: v for h, t in trans.items() if (v := track_value(t, f)) is not None}
        w = skel.world(rt, tt)
        rh = w["SKEL_R_Hand"][0]
        lh = w["SKEL_L_Hand"][0]
        mv = track_value(movers[0], f) if movers else None
        mv_txt = f"({mv[0]:+.3f},{mv[1]:+.3f})" if mv and len(mv) >= 2 else "-"
        rpf = f"({rh[0]:+.4f},{rh[1]:+.4f})"
        mv_ref = moves.get(c["name"])
        cmp_txt = f"({float(mv_ref['gr']):+.4f},{float(mv_ref['gf']):+.4f})" if mv_ref else "-"
        rh_s = f"({rh[0]:+.4f},{rh[1]:+.4f},{rh[2]:+.4f})"
        lh_s = f"({lh[0]:+.4f},{lh[1]:+.4f},{lh[2]:+.4f})"
        print(f"{c['name']:42s} {a['seconds']:7.2f} {f:5d} "
              f"{rh_s:>26s} {lh_s:>26s} "
              f"{mv_txt:>17s} {rpf:>17s} {cmp_txt:>17s}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
