# VISF — VISE Port

> [!NOTE]
> **Candidate Modmee Coexistence Build (2026-12-25):** This VISE-port branch now implements compatible runtime coexistence with **Modmee Character Editor**. Modmee's edited body/face shapes and custom outfits are preserved and merged into VISE scenes, and the outfit/undress flow no longer fights Modmee's dress gate (including the three-choice undress/restore menu). This is a **candidate release**, not a general third-party-mod support guarantee: it has been verified in-game only with the exact stack listed below.

**Tested stack for this candidate build:**

| Component | Tested version |
| --- | --- |
| LarpCity (LARP) | `v1.3.1` Windows NVIDIA (FULL), `release/v1.3.1` (`01a5913`), game build `1.0.2.1` |
| VISE | `1.2.2` (Host ABI `1.11`) |
| Modmee Character Editor | `0.42.7` (loader `0.4.4`; defaults `hook_chain=1`, `pose_front=1`, `dress_gate=1`, `editor_key=F5`); `0.42.8` is installed but awaiting in-game verification |
| VISF-VISE | `feature/vise-port` (`visf-vise.asi`, SHA-256 `B6EE34A4CFAAF2C7350BB0097F40100785A99E30FC7D6AC0BC54AC3631FC1BDE`, 25 animation packs) |

See [the Modmee coexistence report](docs/modmee-character-editor-coexistence.md) for hook-level details and in-game validation notes. Other third-party mod combinations remain unsupported as stated below.

> [!WARNING]
> **WORK IN PROGRESS — NOT READY FOR PRODUCTION USE**
>
> This branch is not yet complete. It may have compatibility issues when used alongside other VISE mods; these issues are actively being investigated and resolved. This branch is also frequently rebased onto the latest upstream commits, so its Git history is unstable and existing commit references may change.

This branch is based on [VISF](https://github.com/fxceless/VISF) and adapts it into a VISE plugin. The project is still under development, and some features and compatibility behaviors still require in-game verification.

## Installation and Build

VISE 1.2.2 (1.2.0+ with Host ABI 1.11 and the corresponding Game UI interfaces) is required. When using a portable package built from this branch, merge its `plugins` directory into the VISE `plugins` directory. The plugin and animation packs are installed at `plugins\visf-vise.asi` and `plugins\visf\packs`, respectively.

This branch is VISE-plugin only: the former standalone loader and payload build targets have been removed. The formerly separate support and gameplay crates are merged into the single plugin crate at `crates/visf-vise` (`visf_vise` cdylib).

This repository is a Cargo workspace. On Windows, the standard entry points live under `scripts\`:

```powershell
.\scripts\check.ps1   # cargo fmt --all -- --check, cargo check --workspace --all-targets, cargo test --workspace --lib
.\scripts\build.ps1   # builds target\release\visf_vise.dll and assembles dist\VISF-VISE-Portable
.\scripts\deploy.ps1 -DeployRoot "<path to Larp\bin>"   # tests, build, and deploy into the game directory
```

For a quick build you can also run `cargo build --release -p visf-vise-plugin`. The deploy script accepts `-DeployRoot` or the `VISF_DEPLOY_ROOT` environment variable, and deploys `plugins\visf-vise.asi` plus the packs from `assets\packs` to `plugins\visf\packs`.

## Major Changes from Upstream

The following is an itemized comparison with `upstream/main`. "Implemented" does not mean that every item has passed in-game verification.

### VISE Loading and Host Integration

- Added the `visf-vise.asi` plugin entry point, allowing VISE Host to load VISF instead of relying solely on the original standalone payload entry point.
- Added checks for Host ABI 1.11, the target game version, hook function pointers, and Game UI capabilities. Initialization of the affected component is rejected when a required interface is unavailable.
- Adapted hook registration, tick registration, unload handling, and log output to the VISE Host API while retaining installation statistics and failure reports.
- Added hook preflight checks, required-hook failure handling, and partial rollback. Failure of the optional text hook does not prevent gameplay features from starting.
- Added independent data-directory discovery, default-settings initialization, and VISE log-file output for the plugin.
- Registered VISF's own native Settings page (switches, choices and all 21 numeric sliders) through the VISE 1.2.0+ Native Settings Pages API (1.2.1+ conditional row visibility), with in-game polling and Chinese localization via `need_text`. No `vise-menu` extension is required.
- Removed the standalone payload path (`payload/`) and universal DLL loader (`loader/`); VISE Host is now the only supported entry point.

### VISE Game UI Migration

- Migrated VISF toast notifications to VISE `notice_show` and `notice_cancel`.
- Unified in-game prompts for people, companions, furniture, vehicles, and escort interactions under VISE Prompt.
- Added separate state management for targeted-person and phone prompts to avoid reentrancy, duplicate registration, and lock contention.
- Migrated some native three-option menus to VISE Group or Page. Mandy's story selection remains on the native Modal for now.
- Migrated Flirt action selection to VISE Group.
- Registered Fappages, Pester, and Strangers as VISE phone apps.
- Registered Lucia's story contacts as VISE callable contacts.
- Added polling, closing, retry-on-failure, and diagnostic logging for phone apps, contacts, Prompts, Groups, and Pages.
- Added state queries for the phone home screen, prompt visibility, and native Prompt stack to investigate cases where registration succeeds but nothing is displayed.
- Managed two stock Fappages phone strings through the VISE text override interface and cleared them on exit.
- Added an image-upload bridge so the plugin can directly provide phone icons, Pester images, and Strangers profile pictures.

### Localization and UI Text

- Added a runtime localization module and the Simplified Chinese vocabulary in `assets/locales/zh-CN.json`.
- Routed in-game prompts, menus, phone text, settings labels, and character names through a common translation entry point.
- Added Chinese labels for settings, input descriptions, Fappages, Pester, and contact interfaces.
- Added a character and location glossary to standardize translations of names such as Jason, Lucia, and Mandy.
- Continued to use device-independent semantic actions so phone interfaces do not display keyboard-only instructions after a device switch.
- Localized VISE prompt labels and removed NUL characters before passing them to the Host API.

### Keyboard, Controller, and Native Input

- Replaced some direct key-code reads with native `INPUT_*` actions so keyboard, controller, and in-game rebindings can work together.
- Extracted a scene action-mapping layer that converts previous/next stage, camera switching, outfit cycling, and scene movement into semantic actions.
- Removed the Spend Time / Send Home custom keybind overrides; both actions now use the native prompt (`INPUT_CONTEXT_Y`) with no configurable key.
- Choice Dialog (`open_modal`) and Quick Start (`quick_start`) debug hotkeys were removed entirely along with custom keybind configuration; all player entry points use VISE native prompts.
- Removed the `next_pack` / `prev_pack` whole-pack jump binds (keyboard, mouse and gamepad). Native Next/Previous Stage prompts already flow seamlessly across packs at stage boundaries.
- Removed the `end_scene` / `next_stage` / `prev_stage` custom debug binds; Next Stage, Previous Stage and End Scene use only the native VISE prompts (`INPUT_CONTEXT_A`/`X`/`B`) with no configurable key.
- Moved scene Next Stage, Previous Stage, End Scene, Butt Smack, Cycle Camera, and Scene Options to standard on-screen VISE prompts bound to `INPUT_CONTEXT_X` / `INPUT_CONTEXT_A` / `INPUT_CONTEXT_B` / `INPUT_CONTEXT_Y` / `INPUT_FRONTEND_LB` / `INPUT_FRONTEND_RB`, with VISF sampling those standard buttons itself under the scene control lock. Butt Smack is now the native `INPUT_CONTEXT_Y` scene button instead of a direct Y key sampler. Outfit cycling and playback speed now live in a native **second-level** Scene Options dialog opened by a short RB tap (holding RB stays the move modifier): `group_show` slots A/X/Y/B = Speed Down / Speed Up / Back / Cycle Outfit, independent of the first-level scene prompt bar's A/X/Y/B. `F6` camera cycling and `intimacy-keys.ini` were removed; the Pause Menu no longer offers keybind presets or per-action rebinding, but retains read-only reference rows for Numpad fine-tuning, I/J/K/L + O/U, and mouse/right-stick continuous camera input that the VISE standard prompt API does not yet cover.
- Added a unified targeted-interaction entry point that prioritizes the game's native locked-person target.
- Added a limited position-and-facing fallback when the native target is temporarily unavailable during cold start, preventing person interactions from disappearing entirely.
- Changed the street-twerking entry interaction to use native `Aim/Lock + Interact` semantics for both keyboard and controller.
- Added arbitration between target locking, active scenes, native prompts, and mod prompts to reduce cases where one press triggers both native and VISF actions.
- Blocked new VISF interaction entry points during a scene to prevent a second scene from starting.
- Changed Raw Input mouse capture to prefer the host input path and only take temporary control during scene capture when necessary, restoring it afterward.
- Added diagnostics for mouse movement, wheel packets, camera frames, and Raw Input sources to investigate broken scene-orbit controls.
- Retained fixed (non-configurable) Numpad positioning and continuous camera input (I/J/K/L + O/U, mouse/wheel, right stick/LT/RT) plus DualSense haptics for VISF-specific operations that have no native semantic equivalent; all player-facing discrete controls follow the VISE standard.

### Flirting, Following, and Street Interactions

- Bound flirt actions strictly to the currently locked person to avoid targeting another nearby NPC.
- Added prompt cleanup when a flirt candidate becomes invalid, walks away, moves out of range, or changes lock state.
- Fixed a possible follower-intelligence crash caused by adding accepted street NPCs to the native `CPedGroup`. Temporary street NPCs now use independent navigation and vehicle tasks.
- Added state recovery for followers entering and leaving vehicles, resuming walking, and entering safehouses.
- Kept appointment-spawned NPCs on the native group path, separate from temporary street NPC following.
- Added escort-client exit-task checks to prevent repeated entry and exit from a vehicle.
- Added unified state cleanup after negotiation, cancellation, vehicle return, combat, invalidation, or timeout.
- Added checks that cancel native vehicle-entry tasks during the waiting phase to reduce unwanted returns to the driver's seat.
- Allowed the street-client driving phase to begin only after both participants are seated, and added passenger/driver seat task-conflict handling.
- Unified scene lifecycle handling across Flirt, Escort, companion, and furniture entry points. Other entry points are hidden or ignored while a scene is active.

### Phone, Contacts, and Images

- Removed Fappages, Pester, and Strangers' dependency on the old standalone phone texture installer.
- Embedded three phone-app icons and uploaded their RGBA data through the VISE image interface.
- Compiled 50 Pester PNG profile images into the plugin and uploaded or switched them according to the current contact when profile pages opened.
- Added fallback slots, upload retries, and removal cleanup for phone-app and contact images.
- Added texture-resource binding for Pester and Strangers photo messages and media previews.
- Added Ctrl handling for returning to phone conversations or contact lists while retaining native return events and controller B.
- Prevented image-preview returns from navigating back more than one level and isolated photo-request state between contacts.
- Removed the old Pester UI Patcher, Mandy Areola Patcher, VISE Texture Installer, and their packaged resources.
- Removed the old `app-icon.bc7` resource in favor of plugin-embedded PNG/RGBA assets.

### Scenes, Animation, and Character Handling

- Improved undressing, outfit restoration, and multi-person scene state management to avoid stale clothing state after scene exit or character changes.
- Added a male skin-tone table and adjusted scene-person capture and skin/outfit resource matching.
- Added playback checks for both participants in private club dances. If one side is not playing, both are stopped and retried; unavailable state is logged as a warning only.
- Added entity and physics candidate positioning, candidate height/center logging, and fallback handling for pole dancing.
- Adjusted apartment pole entry arbitration to avoid simultaneous activation with native furniture interaction.
- Adjusted scene cameras, free movement, and loading compatibility for the animation packs.
- Reorganized animation, input, interaction, people, runtime, UI, utility, and world data into separate module directories.
- Added dedicated modules including `targeted_interaction`, `action_map`, `vise_bridge`, and `pester_assets`.

### Build, Resources, and Verification

- Expanded CI from `main` only to all branches, pull requests, and manual runs.
- Added core localization tests, VISE plugin builds, plugin tests, and Release builds to CI.
- Added automatic assembly of `VISF-VISE-Portable`, including validation that all bundled animation packs and their `pack.json` files are present.
- Standardized the portable layout as `plugins\visf-vise.asi` and `plugins\visf\packs`.
- Added dependencies for PNG/RGBA decoding and the Windows components required for character screenshots.
- Added documentation for input controls, port fixes, VISE native compatibility, game resources, club-dance animations, and club-dance wardrobes.
- Added in-game verification items and diagnostic logs for flirting, following, Escort interactions, cameras, pole dancing, photos, phone Prompts, and club dancing.
- Preserved the upstream README as `docs/archive/README.original.md`; the new README now focuses on installation, building, and differences in the VISE branch.

## Source Layout

The repository is a single-crate Cargo workspace: the plugin crate at `crates/visf-vise` builds the `visf_vise` cdylib (deployed as `plugins\visf-vise.asi`). Shared build, check, test, and deployment entry points live in `scripts/` and are reused by `.github/workflows/ci.yml`.

- `crates/visf-vise/src/lib.rs`: crate root and gameplay framework module tree:
  - `animation/` (`skeleton/{mod,guest_fit}`, `pack`, `audio`, `camera`, `face`), `input/` (keybinds, gamepad, DualSense, mouse), `interaction/` (`companion/{mod,locations}`, `flirt/{mod,data}`, `escort/{mod,catalog}`, `strip_club/{mod,venues,clips}`, `target`), `people/` (undress, outfit scope, skin tables, `strangers/{photo,capture,portraits}`), `runtime/` (`rva/{mod,symbols,prologues}`, hook policy, model outfits, `mission/mandy_sink`), `ui/` (VISE bridge, prompts, native UI, `phone/{fappages/{mod,data},pester/{mod,data},pester_assets}`), `world/` (furniture, catalog), `util/`, `ambient/`.
  - `lib.rs` keeps the scene state machine and frame tick; `settings.rs` registers pause-menu entries and `lifecycle.rs` handles install/shutdown.
  - `vise/` is the VISE host integration: `vise/mod.rs` is the plugin entry point (`vise_plugin_init` / `vise_plugin_shutdown`, hooks, tick, menu, logging, data directory); `host.rs` bridges the host detour API, `i18n.rs` loads `assets/locales/zh-CN.json`, `native_screen.rs` and `pause_entries.rs` manage native pause-menu entries, and `switches.rs` implements the Mod Settings switch/choice/slider registry.
  - `assets/` holds textures and images embedded into the crate at compile time.
- `assets/packs/`: 25 drop-in `.panim` animation packs with their `pack.json` manifests.
- `assets/locales/`: Simplified Chinese strings (`zh-CN.json`) embedded into the plugin crate.
- `tools/panim/`: `.panim` authoring toolchain (`hkx_to_panim`, `compile_pack`, `expand`, rig presets); `tools/packs/`: batch pack builders (`build_lucia_packs.py`, `build_furniture_packs.py`, pass `--skyrim-packs` / `--skyrim-rigs` when the archives or Skyrim skeletons live outside the defaults). See `tools/README.md`.
- `scripts/`: PowerShell entry points `check.ps1`, `build.ps1`, `deploy.ps1`, and shared `common.ps1`.
- `docs/`: design notes, verification reports, glossary and archived upstream README; see `docs/README.md` for the index.
- `dist/`: generated portable bundle (ignored by Git).

## Documentation

- [Documentation index](docs/README.md): design notes, verification reports and glossary.
- [Preserved original README](docs/archive/README.original.md): original upstream text from the [VISF repository](https://github.com/fxceless/VISF).

This project is licensed under [GPL-3.0-or-later](LICENSE).
