#!/usr/bin/env python3
"""Verify VISF club-dance dictionaries and clip hashes against the decoded RPF name table.

Usage:
    python tools/panim/verify_dance_dicts.py \
        --names "C:/Users/Quard/AppData/Local/vicerpf/names.txt"

    # Reverse-lookup arbitrary joaat32 hashes:
    python tools/panim/verify_dance_dicts.py --names <names.txt> --resolve 0x953C842F 0xCDF58064

    # List dance dictionaries present in names.txt but not referenced by the mod:
    python tools/panim/verify_dance_dicts.py --names <names.txt> --missing

The name table (`names.txt`) contains dictionary / resource names, not YCD clip names.
Clip hashes are therefore checked only against `joaat32(clip_name)` in the source tables.
"""

import argparse
import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ESCORT = ROOT / "crates/visf-vise/src/interaction/escort/catalog.rs"
STRIP_CLUB = ROOT / "crates/visf-vise/src/interaction/strip_club/mod.rs"

# Main dance tables and dictionary anchors live before the first test module of escort.rs.
ESCORT_MAIN_LINES = 3000
STRIP_CLUB_DANCE_LINES = 670


def joaat32(s: str) -> int:
    h = 0
    for b in s.lower().encode("utf-8"):
        h = (h + b) & 0xFFFFFFFF
        h = (h + ((h << 10) & 0xFFFFFFFF)) & 0xFFFFFFFF
        h ^= h >> 6
    h = (h + ((h << 3) & 0xFFFFFFFF)) & 0xFFFFFFFF
    h ^= h >> 11
    return (h + ((h << 15) & 0xFFFFFFFF)) & 0xFFFFFFFF


def load_names(path: Path) -> dict[int, list[str]]:
    table: dict[int, list[str]] = {}
    with path.open(encoding="utf-8", errors="replace") as f:
        for raw in f:
            name = raw.strip()
            if name:
                table.setdefault(joaat32(name), []).append(name)
    return table


DANCE_KW = re.compile(r"dance|dancer|twerk|stripperpole|stripper|makeitrain|solicit|gogo|floor_to_private_trans|stage_to_floor_trans", re.I)
DICT_LITERAL = re.compile(r'"((?:scripted|ambient|scenario|gameplay|recordings)@[^"]+)"')


def used_dict_in_source() -> set[str]:
    """All dictionary-name literals referenced anywhere under crates/."""
    found: set[str] = set()
    for rs in (ROOT / "crates").rglob("*.rs"):
        found.update(DICT_LITERAL.findall(rs.read_text(encoding="utf-8", errors="replace")))
    return found


def report_missing(names: list[str], used: set[str], *, all_variants: bool, groups: set[str] | None) -> None:
    """List dance dictionaries in names.txt that the mod has not wired into any routine."""
    buckets: dict[str, list[str]] = {
        "club_business": [],   # scripted@businesses@strip_club@
        "club_events": [],     # scripted@non_interactive_events@club@ / ped_twerk@
        "story": [],           # scripted@story@ / interactive_events@ / safehouse@ / open_world@
        "ambient_scenarios": [],  # ambient@scenarios@ / scenario@
    }
    for n in names:
        # DJ callout / delivery clusters are ambient voice packs, not dance animations.
        if "@clusters@" in n:
            continue
        if n.startswith("scripted@businesses@strip_club@"):
            buckets["club_business"].append(n)
        elif n.startswith("scripted@non_interactive_events@club@") or n.startswith("scripted@non_interactive_events@ped_twerk@"):
            buckets["club_events"].append(n)
        elif n.startswith(("scripted@story@", "scripted@interactive_events@", "scripted@safehouse@", "scripted@open_world@")):
            if DANCE_KW.search(n):
                buckets["story"].append(n)
        elif n.startswith(("ambient@scenarios@", "scenario@")):
            if not DANCE_KW.search(n):
                continue
            # Only the @base dictionary is a playable loop; @base@lod / @idles@* / @react_look@*
            # / @stand_enter* / @stand_exit* are separate auxiliary dictionaries.
            if all_variants or n.endswith("@base"):
                buckets["ambient_scenarios"].append(n)

    print("Missing dance dictionaries (present in names.txt, not referenced in crates/**/*.rs)")
    for key, arr in buckets.items():
        arr = sorted(set(arr))
        miss = [n for n in arr if n not in used]
        print(f"\n[{key}] total={len(arr)} used={len(arr) - len(miss)} missing={len(miss)}")
        if groups and key not in groups:
            continue
        for n in miss:
            print(f"  {joaat32(n):08X}  {n}")


def parse_steps(lines: list[str], tag: str) -> list[dict]:
    steps, cur = [], {}
    for lineno, line in enumerate(lines, 1):
        for key, pattern in (
            ("dict_hash", r"dict_hash:\s*(0x[0-9A-Fa-f_]+)"),
            ("clip_hash", r"clip_hash:\s*(0x[0-9A-Fa-f_]+)"),
            ("dict_name", r'dict_name:\s*"([^"]+)"'),
            ("clip_name", r'clip_name:\s*"([^"]+)"'),
        ):
            m = re.search(pattern, line)
            if m:
                val = m.group(1)
                cur[key] = int(val.replace("_", ""), 16) if key.endswith("hash") else val
        if "clip_name" in cur:
            steps.append({"file": tag, "line": lineno, **cur})
            cur = {}
    return steps


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--names", type=Path, required=True, help="decoded vicerpf names.txt")
    ap.add_argument("--resolve", nargs="*", help="reverse-lookup joaat32 hashes and exit")
    ap.add_argument("--missing", action="store_true", help="list dance dictionaries not wired into the mod")
    ap.add_argument("--group", nargs="*", choices=["club_business", "club_events", "story", "ambient_scenarios"],
                    help="restrict --missing output to these groups")
    ap.add_argument("--all-variants", action="store_true",
                    help="include @base@lod / @idles@* / @react_look@* / @stand_enter* auxiliary dictionaries")
    ap.add_argument("--strict", action="store_true",
                    help="with --missing, count only dictionaries wired into playable routines (ignore capture anchors)")
    args = ap.parse_args()

    table = load_names(args.names)
    print(f"Loaded {sum(len(v) for v in table.values())} names ({len(table)} distinct hashes)")

    if args.resolve:
        for raw in args.resolve:
            h = int(raw, 16) & 0xFFFFFFFF
            hits = table.get(h, [])
            print(f"0x{h:08X} -> {hits if hits else 'UNRESOLVED'}")
        return 0

    if args.missing:
        names = [n for group in table.values() for n in group]
        if args.strict:
            escort_lines = (ROOT / "crates/visf-vise/src/interaction/escort/catalog.rs").read_text(encoding="utf-8").splitlines()[:ESCORT_MAIN_LINES]
            strip_lines = (ROOT / "crates/visf-vise/src/interaction/strip_club/mod.rs").read_text(encoding="utf-8").splitlines()[:STRIP_CLUB_DANCE_LINES]
            playable = {st["dict_name"] for st in parse_steps(escort_lines, "escort") + parse_steps(strip_lines, "strip")}
            playable |= set(re.findall(r'dict:\s*"([^"]+)"', "\n".join(escort_lines + strip_lines)))
            for h in (0xCDF58064, 0x953C842F):
                playable.update(table.get(h, []))
            used = playable
        else:
            used = used_dict_in_source()
        report_missing(names, used, all_variants=args.all_variants,
                       groups=set(args.group) if args.group else None)
        return 0

    escort = ESCORT.read_text(encoding="utf-8").splitlines()[:ESCORT_MAIN_LINES]
    strip = STRIP_CLUB.read_text(encoding="utf-8").splitlines()[:STRIP_CLUB_DANCE_LINES]

    steps = parse_steps(escort, "escort.rs") + parse_steps(strip, "strip_club.rs")
    errors: list[str] = []
    for st in steps:
        jd, jc = joaat32(st["dict_name"]), joaat32(st["clip_name"])
        if st["dict_hash"] != jd:
            errors.append(f"{st['file']}:{st['line']} dict_hash {st['dict_hash']:#x} != {jd:#x} ({st['dict_name']})")
        if st["clip_hash"] != jc:
            errors.append(f"{st['file']}:{st['line']} clip_hash {st['clip_hash']:#x} != {jc:#x} ({st['clip_name']})")
        if jd not in table:
            errors.append(f"{st['file']}:{st['line']} dict missing from names.txt: {st['dict_name']}")

    dicts = set(re.findall(r'dict:\s*"([^"]+)"', "\n".join(escort + strip)))
    for d in sorted(dicts):
        if joaat32(d) not in table:
            errors.append(f"dict missing from names.txt: {d}")

    anchor_start = "\n".join(escort).find("const EXPANDED_CLUB_DANCE_DICT_ANCHORS")
    anchor_block = "\n".join(escort)[anchor_start:] if anchor_start >= 0 else ""
    expanded_anchors = re.findall(r'^\s+"([^"]+)",\s*$', anchor_block[:anchor_block.find("];")] if "];" in anchor_block else "", re.M)
    for d in expanded_anchors:
        if joaat32(d) not in table:
            errors.append(f"expanded anchor missing from names.txt: {d}")

    # FixedDanceMove / anchor dicts
    for h in (0xCDF58064, 0x953C842F):
        if h not in table:
            errors.append(f"fixed dict hash unresolved: {h:#x}")
        else:
            print(f"Fixed dict {h:#08X} -> {table[h][0]}")

    print(f"Checked {len(steps)} (dict, clip) steps, {len(dicts)} NativeDanceMove/PairedLapMove/CrowdRain dicts, "
          f"and {len(expanded_anchors)} expanded capture anchors")
    if errors:
        for e in errors:
            print("ERROR:", e, file=sys.stderr)
        return 1
    print("OK: all dance dictionary and clip hashes verified")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
