# the Xbox title Intimacy Framework — Animation Pack Authoring Guide

This toolchain converts paired two-character Blender animations (authored from scratch or retargeted from Skyrim XP32, Sims 4, GTA V, or Mixamo rigs) into compact `.panim` binary files loaded at runtime by the plugin crate (`crates/visf-vise`).

## Folder Layout (Drop-in Packs)

In the repository, packs live under `assets/packs/<pack_id>/` and are deployed to `plugins\visf\packs\<pack_id>\`. At runtime the packs directory can also be overridden with `VISE_PACKS_DIR=<dir>`:

```text
assets/packs/
  mandy_bedroom_core/
    pack.json
    stage0_foreplay.panim
    stage1_position_a.panim
    stage2_position_b.panim
    stage3_position_c.panim
```

## Quick Start (Retargeting a Pack in Blender)

1. Export the Xbox title template rig and bone-mapping presets once:
   ```powershell
   python tools\panim\export_rigs.py
   ```
   This writes `tools\panim\rigs\retarget_presets.json` (Skyrim XP32 / Sims 4 / Mixamo -> the Xbox title `SKEL_*`) and exports the `fr1` template rig.
2. In Blender, duplicate the Xbox title rig into two armatures named `Actor0_Jason` and `Actor1_Mandy` (standing on `Z = 0` relative to the bed anchor).
3. Import your source paired animation (e.g., Skyrim `.hkx` converted to `.fbx`, Sims 4 `.blend`, or GTA V `.ycd` via Sollumz) and retarget onto `Actor0_Jason` and `Actor1_Mandy` using Rokoko Studio Live (free Blender add-on) or Auto-Rig Pro with the bone names from `retarget_presets.json`.
4. Export both armatures + their baked animation to a single `.glb` (glTF 2.0 Binary, with Animations checked).
5. Compile `.glb` -> `.panim`:
   ```powershell
   python tools\panim\compile_pack.py --glb my_position.glb --out assets\packs\my_pack\stage1.panim --fps 30
   ```
6. Add the stage entry to `pack.json` and test in-game! Use the live alignment nudge controls (`Numpad 4/6/8/2/7/9` or Mod Settings) to fine-tune actor offsets without reopening Blender.

## Rebuilding the three Foot Play additions

From the VISF repository root, point `--sources` at the folders holding your original Anub, Billyy, Drago, FlufyFox and Open Animations RE archives. The rig directory needs `skeleton.hkx` and `skeleton_female.hkx`.

```powershell
python tools/panim/expand.py --sources ./archives --rigs ./rigs/skyrim --out ./rebuilt --packs foot_balance foot_edge foot_tandem
```

The builder checks the source tracks against the hashes in `foot_alignment.py` before applying the fitted rotations and root positions. If the tracks change, review the fit against the new motion. Omitting `--packs` rebuilds every pack listed in `expand.py` and also requires Open Animations 3P Plus.

## Generating the Built-in Verification Pack

```powershell
python tools\panim\compile_pack.py --generate-sample assets\packs
```

## Converting OStimGTA `.oanim` packs into VISF `.panim` packs

`oanim_to_panim.py` converts the `.oanim` v2 clips produced by `OStimGTA/tools/convert_ostim.py`
(typically installed under `.../ostimgta/animations/`) together with the OStim scene JSONs
(`.../ostimgta/data/scenes/`) into drop-in VISF `assets/packs/ostim_*` folders.

```powershell
python tools/panim/oanim_to_panim.py ^
  --oanim-dir ..\..\ostimgta ^
  --scenes-dir ..\..\ostimgta\data\scenes ^
  --out-dir ..\..\assets\packs ^
  --report tools\panim\oanim_conversion_report.json
```

The `.oanim` v2 frame record is `40 + 8*numBones` bytes: `rootPos[3]` (12B),
`rootRotDelta[4]` (16B), `spine0Off[3]` (12B), then `qDelta[numBones][4]` int16
at offset **40**. Reading `qDelta` from offset 28 (the `spine0Off` field) shifts every
bone quaternion by 6 int16 values and scrambles the entire pose — this was the root cause
of the earlier broken offline conversions. No extra `Q_BIND_Y180` bone rotation is applied;
the baked `qDelta` is already the character-space rest-relative delta consumed directly by
`OStimGTA/src/skeleton_engine.h`.

The converter mirrors `OStimGTA/src/skeleton_engine.h` (`qRestAlign`, height-proportional
SKEL_Spine0..6 distribution, `SKEL_Neck0..2` blend, direct 1:1 arm/leg/finger slot map),
reuses `hkx_to_panim.py`'s `solve_stage_alignment` for floor/contact alignment, and groups
compatible scenes by VISF anchor type and cast (`ostim_bed_mf`, `ostim_pair_ff`,
`ostim_chair_mf`, `ostim_couch_mf`, `ostim_table_mf`, `ostim_wall_mf`, `ostim_trio_*`).
Complete 2-actor clip pairs whose `_0`/`_1` files exist in `manifest.json` but are not
referenced by any scene JSON are also recovered as extra stages. Single-actor 1P idle
and redress clips are emitted into `ostim_1p_solo` (`anchor_type: "solo"`, accepted by
`check_cast`). 4P/5P and MM/MMM casts are not emitted (no VISF anchor). Pure Python
standard library — no numpy required.

Playback speed is set per stage via `default_speed` in `pack.json` (the runtime advances
`time_secs += dt * speed`). `--speed` (default `2.0`) writes that value; `.panim` frame data
is untouched, so the speed can be changed without regenerating the clips.
