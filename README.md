# VISF — VISE Port

> [!NOTE]
> **Candidate Modmee Coexistence Build (2026-12-25):** This VISE-port branch now implements compatible runtime coexistence with **Modmee Character Editor**. Modmee's edited body/face shapes and custom outfits are preserved and merged into VISE scenes, and the outfit/undress flow no longer fights Modmee's dress gate (including the three-choice undress/restore menu). This is a **candidate release**, not a general third-party-mod support guarantee: it has been verified in-game only with the exact stack listed below.

**Tested stack for this candidate build:**

| Component | Tested version |
| --- | --- |
| LarpCity (LARP) | `v1.3.1` Windows NVIDIA (FULL), `release/v1.3.1` (`01a5913`), game build `1.0.2.1` |
| VISE | `0.9.8` (Host ABI `1.10`) |
| Modmee Character Editor | `0.42.7` (loader `0.4.4`; defaults `hook_chain=1`, `pose_front=1`, `dress_gate=1`, `editor_key=F5`); `0.42.8` is installed but awaiting in-game verification |
| VISF-VISE | `feature/vise-port` (`visf-vise.asi`, SHA-256 `EE283CD4EF8C4AE49E6CDC13AC5A52722C4F02E407C3A1F89FB1FA6FD7AFEBE4`, 25 animation packs) |

See [the Modmee coexistence report](docs/modmee-character-editor-coexistence.md) for hook-level details and in-game validation notes. Other third-party mod combinations remain unsupported as stated below.

> [!WARNING]
> **WORK IN PROGRESS — NOT READY FOR PRODUCTION USE**
>
> This branch is not yet complete. It may have compatibility issues when used alongside other VISE mods; these issues are actively being investigated and resolved. This branch is also frequently rebased onto the latest upstream commits, so its Git history is unstable and existing commit references may change.

This branch is based on [VISF](https://github.com/fxceless/VISF) and adapts it into a VISE plugin. The project is still under development, and some features and compatibility behaviors still require in-game verification.

## Installation and Build

VISE with Host ABI 1.10 and the corresponding Game UI interfaces is required. When using a portable package built from this branch, merge its `plugins` directory into the VISE `plugins` directory. The plugin and animation packs are installed at `plugins\visf-vise.asi` and `plugins\visf\packs`, respectively.

This branch is VISE-plugin only: the former `loader/` (`xinput1_4.dll` proxy) and `payload/` (standalone `bbc_mods.dll`) build targets have been removed. The root `bbc-mods` crate and `mods/intimacy` are retained as library dependencies of `vise-plugin`.

On Windows, build the plugin with `cargo build --release --manifest-path vise-plugin\Cargo.toml` (or run `.\local-build-deploy.ps1` for tests, bundle assembly, and deployment). Deploy the resulting binary using the layout described above together with the `packs` directory.

## Major Changes from Upstream

The following is an itemized comparison with `upstream/main`. "Implemented" does not mean that every item has passed in-game verification.

### VISE Loading and Host Integration

- Added the `visf-vise.asi` plugin entry point, allowing VISE Host to load VISF instead of relying solely on the original standalone payload entry point.
- Added checks for Host ABI 1.10, the target game version, hook function pointers, and Game UI capabilities. Initialization of the affected component is rejected when a required interface is unavailable.
- Adapted hook registration, tick registration, unload handling, and log output to the VISE Host API while retaining installation statistics and failure reports.
- Added hook preflight checks, required-hook failure handling, and partial rollback. Failure of the optional text hook does not prevent gameplay features from starting.
- Marked VISE-managed hooks so that VISE Host behavior is not confused with the chaining behavior of the original standalone loader.
- Added independent data-directory discovery, default-settings initialization, and VISE log-file output for the plugin.
- Registered the VISF submenu through the `vise-menu` extension. Missing menu extensions do not affect registered gameplay features.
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

- Added a runtime localization module and the Simplified Chinese vocabulary in `locales/zh-CN.json`.
- Routed in-game prompts, menus, phone text, settings labels, and character names through a common translation entry point.
- Added Chinese labels for settings, input descriptions, Fappages, Pester, and contact interfaces.
- Added a character and location glossary to standardize translations of names such as Jason, Lucia, and Mandy.
- Continued to use device-independent semantic actions so phone interfaces do not display keyboard-only instructions after a device switch.
- Localized VISE prompt labels and removed NUL characters before passing them to the Host API.

### Keyboard, Controller, and Native Input

- Replaced some direct key-code reads with native `INPUT_*` actions so keyboard, controller, and in-game rebindings can work together.
- Extracted a scene action-mapping layer that converts previous/next stage, camera switching, outfit cycling, and scene movement into semantic actions.
- Added a unified targeted-interaction entry point that prioritizes the game's native locked-person target.
- Added a limited position-and-facing fallback when the native target is temporarily unavailable during cold start, preventing person interactions from disappearing entirely.
- Changed the street-twerking entry interaction to use native `Aim/Lock + Interact` semantics for both keyboard and controller.
- Added arbitration between target locking, active scenes, native prompts, and mod prompts to reduce cases where one press triggers both native and VISF actions.
- Blocked new VISF interaction entry points during a scene to prevent a second scene from starting.
- Changed Raw Input mouse capture to prefer the host input path and only take temporary control during scene capture when necessary, restoring it afterward.
- Added diagnostics for mouse movement, wheel packets, camera frames, and Raw Input sources to investigate broken scene-orbit controls.
- Retained configurable keys, keyboard combinations, mouse-wheel actions, and DualSense haptics for VISF-specific operations that have no native semantic equivalent.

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
- Preserved the upstream README as `README.original.md`; the new README now focuses on installation, building, and differences in the VISE branch.

## Documentation

- [Preserved original README](README.original.md): original upstream text from the [VISF repository](https://github.com/fxceless/VISF).

This project is licensed under [GPL-3.0-or-later](LICENSE).
