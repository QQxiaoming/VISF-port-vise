//! Native in-game bottom-right `CUiPrompt` interaction button prompts for Mandy's crib hangout
//! (`"Spend Time With Mandy"` on `INPUT_CONTEXT_Y` and `"Send Mandy Home"` on `INPUT_CONTEXT_X`).
//!
//! Uses the game's exact native `CPromptSystem` (`0x09E2_5800`) + `CUiPrompt` (`0xD00` bytes allocated via
//! `rage::operator new` `0x04F9_7130`), zero external overlays and zero `scrThread` dependency.
//! Input activation is read directly from each prompt's own `CStandardPromptMode` (`[prompt + 0xC40]`),
//! updated every frame by the game's `CPromptSystem` (`0x14042D460` -> `0x14042D5D0` -> `0x14042D670`) from
//! live `CControl` state — so whatever keycap or controller button the Xbox title displays (custom `controls.ini`
//! `F`/`E`/`B`/`MOUSE3`, default keyboard, Xbox, or PlayStation DualSense) works natively.
//! Disjoint unique IDs (`0xBEBE_5201..0xBEBE_5202`) avoid any collision with vanilla prompts or `mod-burglary`.

use std::ffi::CString;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::input::gamepad;
use crate::input::keybinds::PadBind;
use crate::runtime::rva::{
    BASE, HASH_CURRENCY_CAT, check_bytes, detect_external_detour_kind, is_committed_read,
    is_lucia_ped, is_ped_dead_or_dying, is_valid_ptr, local_player_ped, rd,
};
use crate::util::math::joaat32 as joaat;

// Verified game_scarlett_master.exe (1.0.2.1) CUiPrompt RVAs & prologues (live-proven in `mod-burglary`).
const RVA_PROMPT_SYSTEM_PTR: usize = 0x09E2_5800;
const RVA_CONTROL_HASH_MAP: usize = 0x0AB7_7B90;

const RVA_RAGE_ALLOC: usize = 0x04F9_7130;
const ENTRY_RAGE_ALLOC: &[u8] = &[0xBA, 0x10, 0x00, 0x00, 0x00, 0xE9, 0x36, 0x50, 0xE0, 0xFF];

const RVA_UIPROMPT_PARAMS_CTOR: usize = 0x05A7_4910;
const ENTRY_UIPROMPT_PARAMS_CTOR: &[u8] =
    &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x31, 0xFF, 0x48, 0xC7];

const RVA_UIPROMPT_CTOR: usize = 0x0050_ADA0;
const ENTRY_UIPROMPT_CTOR: &[u8] = &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x48];

pub(crate) const RVA_UIPROMPT_SET_FLAG: usize = 0x0050_8870;
pub(crate) const ENTRY_UIPROMPT_SET_FLAG: &[u8] =
    &[0x41, 0x89, 0xD1, 0x41, 0xC1, 0xE9, 0x06, 0x4A, 0x8B, 0x84];

const RVA_UIPROMPT_SET_ENABLED: usize = 0x0050_88F0;
const ENTRY_UIPROMPT_SET_ENABLED: &[u8] =
    &[0xF6, 0x81, 0xC2, 0x00, 0x00, 0x00, 0x20, 0x75, 0x09, 0x48];

const RVA_UIPROMPT_SET_ID: usize = 0x0050_8DB0;
const ENTRY_UIPROMPT_SET_ID: &[u8] = &[0x48, 0x39, 0x91, 0xD0, 0x0B, 0x00, 0x00, 0x75, 0x01, 0xC3];

const RVA_UIPROMPT_ADD_CONTROL: usize = 0x0050_8D50;
const ENTRY_UIPROMPT_ADD_CONTROL: &[u8] =
    &[0xF6, 0x81, 0x7C, 0x0C, 0x00, 0x00, 0x08, 0x75, 0x09, 0x48];

const RVA_UIPROMPT_SET_STD_MODE: usize = 0x056C_6780;
const ENTRY_UIPROMPT_SET_STD_MODE: &[u8] =
    &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89, 0xCE, 0xB9];

const RVA_UIPROMPT_SET_TEXT_CSTR: usize = 0x056C_6710;
const ENTRY_UIPROMPT_SET_TEXT_CSTR: &[u8] =
    &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x48];

const RVA_UIPROMPT_AFTER_SET_TEXT: usize = 0x0050_AC40;
const ENTRY_UIPROMPT_AFTER_SET_TEXT: &[u8] =
    &[0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x8D, 0x99];

const RVA_UIPROMPT_REGISTER: usize = 0x0050_A080;
const ENTRY_UIPROMPT_REGISTER: &[u8] =
    &[0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53];

const RVA_CONTROL_HASH_TO_INPUT: usize = 0x00B1_B050;
const ENTRY_CONTROL_HASH_TO_INPUT: &[u8] =
    &[0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x28, 0x48];

const PRIMARY_Y_HASHES: &[(&str, u32)] = &[
    ("INPUT_CONTEXT_Y", 0xD51B_784F),
    ("INPUT_PICKUP", 0xE636_0A8E),
    ("INPUT_ENTER", 0xCEFD_9220),
    ("INPUT_FRONTEND_Y", 0x7C01_62C0),
];

const SECONDARY_X_HASHES: &[(&str, u32)] = &[
    ("INPUT_CONTEXT_X", 0xE3BF_959B),
    ("INPUT_JUMP", 0xD9D0_E1C0),
    ("INPUT_RELOAD", 0xE30C_D707),
    ("INPUT_FRONTEND_X", 0x6DB8_C62F),
];

const PROMPT_ID_SPEND_TIME: u64 = 0x0000_0000_BEBE_5201;
const PROMPT_ID_SEND_HOME: u64 = 0x0000_0000_BEBE_5202;
/// Data-only registration contract for a native prompt slot.
/// Runtime ownership and display remain in the prompt manager; feature modules never allocate prompts.
struct NativePromptSpec {
    slot_index: usize,
    unique_id: u64,
    controls: &'static [(&'static str, u32)],
    initial_label: &'static str,
    sort_order: Option<i32>,
    native_context: bool,
}

const NATIVE_PROMPT_SPECS: &[NativePromptSpec] = &[
    NativePromptSpec {
        slot_index: 0,
        unique_id: PROMPT_ID_SPEND_TIME,
        controls: PRIMARY_Y_HASHES,
        initial_label: "Spend Time With Mandy",
        sort_order: Some(0),
        native_context: true,
    },
    NativePromptSpec {
        slot_index: 1,
        unique_id: PROMPT_ID_SEND_HOME,
        controls: SECONDARY_X_HASHES,
        initial_label: "Send Mandy Home",
        sort_order: Some(1),
        native_context: false,
    },
];

const UIPROMPT_SIZE: usize = 0xD00;
/// `CUiPrompt::m_controls` (`ControlEntry[4]` at `+0x30..+0x3F`, `count: i32` at `+0x40`),
/// verified directly in `CUiPrompt::AddControl` (`0x140508D50` -> `0x140508EF0`).
const UIPROMPT_CONTROLS_OFF: usize = 0x30;
const UIPROMPT_CONTROL_COUNT_OFF: usize = 0x40;
const UIPROMPT_TEXT_OFF: usize = 0xB50;
const UIPROMPT_DIRTY_OFF: usize = 0x124;
/// Candidate rejection code written by `CPromptSystem` during control-bucket resolution.
const UIPROMPT_REJECTION_OFF: usize = 0xBD8;
/// `CUiPrompt::m_sortOrder` (`i32`), cached by `FillHudData` (`0x14047E55C`); set to `0x7FFF_FFFF` to force recompute.
const UIPROMPT_SORT_ORDER_CACHE_OFF: usize = 0xBF8;
/// `CUiPrompt::m_explicitSortOrder` (`i32`), read by `FillHudData` (`0x14047E651`) when `[prompt + 0xC04] == 1`.
const UIPROMPT_EXPLICIT_ORDER_OFF: usize = 0xC00;
/// `CUiPrompt::m_useExplicitSortOrder` (`u8`), checked (`== 1`) by `FillHudData` (`0x14047E5FC`).
const UIPROMPT_USE_EXPLICIT_ORDER_OFF: usize = 0xC04;
/// `CUiPrompt::m_mode` (`CStandardPromptMode*`), stored by `CUiPrompt::SetMode` (`0x14050AD72`).
const UIPROMPT_MODE_OFF: usize = 0xC40;
/// `CUiPrompt::m_controlSlotMask` (`u16`), written as `1 << slot_idx` by `CUiPrompt::SetSlot` (`0x140509FB0`)
/// and read by `CPromptSystem::GetControlSlot` (`0x1406F9FE6`) when `FLAG_ALLOW_CONCURRENT_MODES` (bit 13) is set:
/// `1` -> `stack_70[0]` and `2` -> `stack_70[1]` coexist in `ResolveControlBucket` (`0x1406FA844..0x1406FA871`)
/// while cleanly evicting exclusive vanilla prompts in `stack_70[2..3]`.
const UIPROMPT_CONTROL_SLOT_MASK_OFF: usize = 0xC7A;
/// `CUiPrompt::m_runtimeFlags` (`u8`), bit `0x02` triggers `CPromptSystem::BeginFrame` (`0x14097C340` -> `0x1456E1B90`)
/// to rebuild all control buckets cleanly after live control updates.
const UIPROMPT_RUNTIME_FLAGS_OFF: usize = 0xC7C;
const UIPROMPT_RUNTIME_FLAG_DIRTY_BUCKETS: u8 = 0x02;
const SORT_ORDER_UNSET: i32 = 0x7FFF_FFFF;
/// `CStandardPromptMode::m_controlBits` (`u8`, bit 0 = control 0 pressed in `CControl`, set by `0x14042D744`).
const STD_MODE_PRESSED_BITS_OFF: usize = 0x10;
/// `CStandardPromptMode::m_progress` (`f32`, set to `1.0` on press by `0x14042D5B2`).
const STD_MODE_PROGRESS_OFF: usize = 0x14;
const FLAG_VISIBLE: u32 = 0;
const FLAG_SCRIPT: u32 = 1;
/// Native in-game `CUiPrompt` flag bit 13 (`1ULL << 13 = 0x2000`, `0xC1 & 0x20`), verified in
/// `CPromptSystem::AddCandidate -> 0x1406F9EE0` (`0x1406F9F0B`) & `ResolveControlBucket` (`0x1406FA844..0x1406FA871`):
/// routes the prompt through `GetControlSlot` (`[prompt + 0xC7A]`) so slot `1` and slot `2` coexist natively
/// in the same physical-button bucket while still competing against and evicting conflicting vanilla prompts.
const FLAG_ALLOW_CONCURRENT_MODES: u32 = 13;
const FLAG_IGNORE_DISABLED_CONTROL: u32 = 61;

#[repr(C, align(16))]
struct AlignedPromptParams {
    bytes: [u8; 0xC0],
}

#[inline]
fn effective_crib_pad(slot_idx: usize, bind: PadBind) -> PadBind {
    if bind == PadBind::NONE {
        PadBind::single(if slot_idx == 0 {
            gamepad::BTN_Y
        } else {
            gamepad::BTN_X
        })
    } else {
        bind
    }
}

/// True when the two simultaneous crib prompts share at least one physical controller button
/// (e.g. `LB+Y` + `LB+X` sharing `LB`, or `LT+Y` + `Y` sharing `Y`), requiring the game's native
/// 2-slot bucket coexistence (`FLAG_ALLOW_CONCURRENT_MODES` bit 13 + `CUiPrompt+0xC7A` = `1`/`2`)
/// so `ResolveControlBucket` renders both full multi-button prompts together while evicting vanilla conflicts.
#[inline]
pub fn slots_share_physical_button(primary: PadBind, secondary: PadBind) -> bool {
    let eff0 = effective_crib_pad(0, primary);
    let eff1 = effective_crib_pad(1, secondary);
    ((eff0.modifier | eff0.button) & (eff1.modifier | eff1.button)) != 0
}

/// Native `CUiPrompt+0xC7A` control slot bitmask (`1` -> `stack_70[0]`, `2` -> `stack_70[1]`, `0` -> exclusive).
#[inline]
fn control_slot_mask(slot_idx: usize, allow_shared: bool) -> u16 {
    if allow_shared && slot_idx < 2 {
        1u16 << slot_idx
    } else {
        0
    }
}

#[derive(Default)]
struct PromptSlot {
    ptr: usize,
    visible: bool,
    prev_pressed: bool,
    /// Requires observing the bound control released at least once after becoming visible so holding
    /// `F`/`Y` to exit a vehicle near Mandy never accidentally fires the prompt on frame 1.
    armed_release: bool,
    last_text: String,
    last_pad_bind: Option<PadBind>,
    /// Whether the game's native 2-slot coexistence (`FLAG_ALLOW_CONCURRENT_MODES` bit 13 + `0xC7A`) is active.
    shared_control: bool,
    /// Number of active controls currently written at `[ptr + 0x30]` (`1` or `2`).
    ctrl_count: u8,
    /// True when `[ptr + 0x30]` enforces the player's full `PadBind`.
    pad_matched: bool,
    native_context: bool,
}

impl PromptSlot {
    const fn new() -> Self {
        Self {
            ptr: 0,
            visible: false,
            prev_pressed: false,
            armed_release: false,
            last_text: String::new(),
            last_pad_bind: None,
            shared_control: false,
            ctrl_count: 1,
            pad_matched: true,
            native_context: false,
        }
    }
}

struct PromptManager {
    init_attempted: bool,
    prologues_ok: bool,
    slots: [PromptSlot; 2],
}

impl PromptManager {
    const fn new() -> Self {
        Self {
            init_attempted: false,
            prologues_ok: false,
            slots: [PromptSlot::new(), PromptSlot::new()],
        }
    }
}

static PROMPTS: Mutex<PromptManager> = Mutex::new(PromptManager::new());
static READY: AtomicBool = AtomicBool::new(false);
static NATIVE_CONTEXT_PROMPT_OCCUPIED: AtomicBool = AtomicBool::new(false);

fn verify_prompt_prologues(base: usize) -> bool {
    let checks: &[(&str, usize, &[u8])] = &[
        ("RAGE_ALLOC", RVA_RAGE_ALLOC, ENTRY_RAGE_ALLOC),
        (
            "UIPROMPT_PARAMS_CTOR",
            RVA_UIPROMPT_PARAMS_CTOR,
            ENTRY_UIPROMPT_PARAMS_CTOR,
        ),
        ("UIPROMPT_CTOR", RVA_UIPROMPT_CTOR, ENTRY_UIPROMPT_CTOR),
        (
            "UIPROMPT_SET_FLAG",
            RVA_UIPROMPT_SET_FLAG,
            ENTRY_UIPROMPT_SET_FLAG,
        ),
        (
            "UIPROMPT_SET_ENABLED",
            RVA_UIPROMPT_SET_ENABLED,
            ENTRY_UIPROMPT_SET_ENABLED,
        ),
        (
            "UIPROMPT_SET_ID",
            RVA_UIPROMPT_SET_ID,
            ENTRY_UIPROMPT_SET_ID,
        ),
        (
            "UIPROMPT_ADD_CONTROL",
            RVA_UIPROMPT_ADD_CONTROL,
            ENTRY_UIPROMPT_ADD_CONTROL,
        ),
        (
            "UIPROMPT_SET_STD_MODE",
            RVA_UIPROMPT_SET_STD_MODE,
            ENTRY_UIPROMPT_SET_STD_MODE,
        ),
        (
            "UIPROMPT_SET_TEXT_CSTR",
            RVA_UIPROMPT_SET_TEXT_CSTR,
            ENTRY_UIPROMPT_SET_TEXT_CSTR,
        ),
        (
            "UIPROMPT_AFTER_SET_TEXT",
            RVA_UIPROMPT_AFTER_SET_TEXT,
            ENTRY_UIPROMPT_AFTER_SET_TEXT,
        ),
        (
            "UIPROMPT_REGISTER",
            RVA_UIPROMPT_REGISTER,
            ENTRY_UIPROMPT_REGISTER,
        ),
        (
            "CONTROL_HASH_TO_INPUT",
            RVA_CONTROL_HASH_TO_INPUT,
            ENTRY_CONTROL_HASH_TO_INPUT,
        ),
    ];
    let mut ok = true;
    for &(name, rva, expected) in checks {
        let addr = base + rva;
        if check_bytes(addr, expected) {
            continue;
        }
        if let Some((kind, dest)) = detect_external_detour_kind(addr) {
            tracing::info!(
                "intimacy::prompt: {name} (+{rva:#x}) externally detoured ({kind} -> {dest:#x}); accepting"
            );
            continue;
        }
        tracing::error!("intimacy::prompt: prologue mismatch at {name} (+{rva:#x})");
        ok = false;
    }
    ok
}

fn get_prompt_system(base: usize) -> Option<usize> {
    let sys = unsafe { rd::<usize>(base + RVA_PROMPT_SYSTEM_PTR)? };
    if !is_valid_ptr(sys) {
        return None;
    }
    let active = unsafe { rd::<u8>(sys + 0xE8)? };
    (active == 1).then_some(sys)
}

unsafe fn resolve_control_input(
    base: usize,
    candidates: &[(&'static str, u32)],
) -> Option<(&'static str, u16, u8)> {
    let lookup: unsafe extern "win64" fn(usize, *mut [u8; 4], u32) =
        unsafe { std::mem::transmute(base + RVA_CONTROL_HASH_TO_INPUT) };
    let map_ptr = base + RVA_CONTROL_HASH_MAP;
    for &(name, hash) in candidates {
        let mut out = [0u8; 4];
        unsafe { lookup(map_ptr, &mut out, hash) };
        let input_id = u16::from_le_bytes([out[0], out[1]]);
        let input_flag = out[2];
        if input_id != 0 && input_flag != 0 {
            return Some((name, input_id, input_flag));
        }
    }
    None
}

unsafe fn set_prompt_flag(base: usize, prompt: usize, flag_idx: u32, val: bool) {
    let f: unsafe extern "win64" fn(usize, u32, u8) =
        unsafe { std::mem::transmute(base + RVA_UIPROMPT_SET_FLAG) };
    unsafe { f(prompt, flag_idx, u8::from(val)) };
}

unsafe fn set_prompt_enabled(base: usize, prompt: usize, enabled: bool) {
    let f: unsafe extern "win64" fn(usize, u8) =
        unsafe { std::mem::transmute(base + RVA_UIPROMPT_SET_ENABLED) };
    unsafe { f(prompt, u8::from(enabled)) };
}

unsafe fn set_prompt_text_cstr(base: usize, prompt: usize, text: &str) {
    let text = crate::vise::i18n::translate_owned(text);
    let Ok(cs) = CString::new(text.replace('\0', "")) else {
        return;
    };
    let set_cstr: unsafe extern "win64" fn(usize, *const i8) -> u8 =
        unsafe { std::mem::transmute(base + RVA_UIPROMPT_SET_TEXT_CSTR) };
    let after: unsafe extern "win64" fn(usize, usize) =
        unsafe { std::mem::transmute(base + RVA_UIPROMPT_AFTER_SET_TEXT) };
    let changed = unsafe { set_cstr(prompt + UIPROMPT_TEXT_OFF, cs.as_ptr()) };
    if changed != 0 {
        unsafe {
            let dirty = (prompt + UIPROMPT_DIRTY_OFF) as *mut u8;
            *dirty |= 2;
        }
    }
    unsafe { after(prompt, 0) };
}

unsafe fn create_and_register_slot(
    base: usize,
    sys: usize,
    unique_id: u64,
    candidates: &[(&'static str, u32)],
    initial_label: &str,
    explicit_sort_order: Option<i32>,
) -> usize {
    let Some((ctrl_name, input_id, input_flag)) =
        (unsafe { resolve_control_input(base, candidates) })
    else {
        tracing::warn!("intimacy::prompt: failed to resolve control input for slot {unique_id:#x}");
        return 0;
    };

    let rage_alloc: unsafe extern "win64" fn(usize) -> usize =
        unsafe { std::mem::transmute(base + RVA_RAGE_ALLOC) };
    let prompt = unsafe { rage_alloc(UIPROMPT_SIZE) };
    if !is_valid_ptr(prompt) {
        tracing::error!("intimacy::prompt: RAGE alloc(0xD00) failed for slot {unique_id:#x}");
        return 0;
    }

    let mut params = AlignedPromptParams { bytes: [0u8; 0xC0] };
    let params_ctor: unsafe extern "win64" fn(
        *mut AlignedPromptParams,
    ) -> *mut AlignedPromptParams = unsafe { std::mem::transmute(base + RVA_UIPROMPT_PARAMS_CTOR) };
    let prompt_ctor: unsafe extern "win64" fn(usize, *const AlignedPromptParams) -> usize =
        unsafe { std::mem::transmute(base + RVA_UIPROMPT_CTOR) };
    let set_id: unsafe extern "win64" fn(usize, u64) =
        unsafe { std::mem::transmute(base + RVA_UIPROMPT_SET_ID) };
    let set_std_mode: unsafe extern "win64" fn(usize) =
        unsafe { std::mem::transmute(base + RVA_UIPROMPT_SET_STD_MODE) };
    let add_ctrl: unsafe extern "win64" fn(usize, u16, u8) -> u32 =
        unsafe { std::mem::transmute(base + RVA_UIPROMPT_ADD_CONTROL) };
    let register: unsafe extern "win64" fn(usize, usize) =
        unsafe { std::mem::transmute(base + RVA_UIPROMPT_REGISTER) };

    unsafe {
        params_ctor(&mut params);
        prompt_ctor(prompt, &params);
        set_prompt_flag(base, prompt, FLAG_VISIBLE, false);
        set_prompt_flag(base, prompt, FLAG_SCRIPT, true);
        set_prompt_flag(base, prompt, FLAG_IGNORE_DISABLED_CONTROL, true);
        set_id(prompt, unique_id);
        set_std_mode(prompt);
        let ctrl_idx = add_ctrl(prompt, input_id, input_flag);
        if let Some(order) = explicit_sort_order {
            std::ptr::write_volatile((prompt + UIPROMPT_EXPLICIT_ORDER_OFF) as *mut i32, order);
            std::ptr::write_volatile((prompt + UIPROMPT_USE_EXPLICIT_ORDER_OFF) as *mut u8, 1);
            std::ptr::write_volatile(
                (prompt + UIPROMPT_SORT_ORDER_CACHE_OFF) as *mut i32,
                SORT_ORDER_UNSET,
            );
        }
        set_prompt_text_cstr(base, prompt, initial_label);
        set_prompt_enabled(base, prompt, false);
        register(sys, prompt);

        tracing::info!(
            "intimacy::prompt: registered native CUiPrompt slot {unique_id:#x} @ {prompt:#x} ctrl={ctrl_name} (id={input_id:#x}, flag={input_flag:#x}, idx={ctrl_idx}, order={explicit_sort_order:?})"
        );
    }

    prompt
}

fn ensure_initialized(mgr: &mut PromptManager, base: usize) -> bool {
    if mgr.init_attempted {
        return mgr.prologues_ok && mgr.slots[0].ptr != 0;
    }
    let Some(sys) = get_prompt_system(base) else {
        return false;
    };
    mgr.init_attempted = true;
    mgr.prologues_ok = verify_prompt_prologues(base);
    if !mgr.prologues_ok {
        return false;
    }

    unsafe {
        for spec in NATIVE_PROMPT_SPECS {
            let slot = &mut mgr.slots[spec.slot_index];
            slot.ptr = create_and_register_slot(
                base,
                sys,
                spec.unique_id,
                spec.controls,
                spec.initial_label,
                spec.sort_order,
            );
            slot.native_context = spec.native_context;
        }
    }

    let ok = mgr.slots[0].ptr != 0;
    READY.store(ok, Ordering::Release);
    ok
}

fn scene_safe_slot_text<'a>(
    scene_active: bool,
    lock_context_occupied: bool,
    native_context_occupied: bool,
    slot_uses_native_context: bool,
    text: Option<&'a str>,
) -> Option<&'a str> {
    if scene_active
        || lock_context_occupied
        || (native_context_occupied && slot_uses_native_context)
    {
        None
    } else {
        text
    }
}

/// Slot 1 is the `Send <Name> Home` prompt; the target lock that shows it also raises the
/// followup lock, so that one slot must survive the followup block while the lock is held.
#[inline]
fn followup_lock_hides_slot(
    slot_uses_native_context: bool,
    followup_locked: bool,
    send_home_lock_held: bool,
) -> bool {
    followup_locked && (slot_uses_native_context || !send_home_lock_held)
}

fn apply_slot(base: usize, slot: &mut PromptSlot, text: Option<&str>) {
    if slot.ptr == 0 {
        return;
    }
    let text = scene_safe_slot_text(
        crate::is_scene_active(),
        followup_lock_hides_slot(
            slot.native_context,
            crate::followup_lock_blocked(),
            crate::interaction::companion::send_home_target_lock_held(),
        ),
        NATIVE_CONTEXT_PROMPT_OCCUPIED.load(Ordering::Acquire),
        slot.native_context,
        text,
    );
    match text {
        Some(lbl) if !lbl.is_empty() => {
            if slot.last_text != lbl {
                unsafe { set_prompt_text_cstr(base, slot.ptr, lbl) };
                slot.last_text.clear();
                slot.last_text.push_str(lbl);
                if slot.visible {
                    tracing::info!("intimacy[prompt-diag]: slot={:#x} label={lbl:?}", slot.ptr);
                }
            }
            if !slot.visible {
                unsafe {
                    set_prompt_flag(base, slot.ptr, FLAG_VISIBLE, true);
                    set_prompt_enabled(base, slot.ptr, true);
                }
                slot.visible = true;
                slot.prev_pressed = false;
                slot.armed_release = false;
                tracing::info!(
                    "intimacy[prompt-diag]: slot={:#x} shown label={lbl:?}",
                    slot.ptr
                );
            }
        }
        _ => {
            if slot.visible {
                unsafe {
                    set_prompt_enabled(base, slot.ptr, false);
                    set_prompt_flag(base, slot.ptr, FLAG_VISIBLE, false);
                }
                slot.visible = false;
                slot.prev_pressed = false;
                slot.armed_release = false;
                tracing::info!(
                    "intimacy[prompt-diag]: slot={:#x} hidden label={:?}",
                    slot.ptr,
                    slot.last_text
                );
            }
        }
    }
}

pub(crate) fn set_native_context_prompt_occupied(occupied: bool) {
    NATIVE_CONTEXT_PROMPT_OCCUPIED.store(occupied, Ordering::Release);
}

pub(crate) fn native_context_prompt_occupied() -> bool {
    NATIVE_CONTEXT_PROMPT_OCCUPIED.load(Ordering::Acquire)
}

/// Refreshes the "a vanilla context prompt (typically a hold-to-activate one) owns the same
/// physical key as our `INPUT_CONTEXT_Y` entry" signal.
///
/// Deliberately NOT gated on the player's native interaction *ped* target: vanilla hold prompts
/// for entering vehicles / picking things up have no ped target, yet they still collide with the
/// StreetFlirt entry (both render on `F` in VODKA's default `bindings.ini`). Reading the
/// `CPromptSystem` active prompt text directly is the reliable evidence — when it is non-empty
/// and does not belong to any VISF-owned prompt, the vanilla prompt owns the key this frame.
pub(crate) unsafe fn refresh_native_context_prompt_occupied(base: usize) {
    let Some(sys) = get_prompt_system(base) else {
        set_native_context_prompt_occupied(false);
        return;
    };
    let Some(count) = (unsafe { rd::<u32>(sys + 0x200) }) else {
        set_native_context_prompt_occupied(false);
        return;
    };
    if !(1..=64).contains(&count) {
        set_native_context_prompt_occupied(false);
        return;
    }
    let enabled = unsafe { rd::<u8>(sys + 0xF20) }.unwrap_or(0) != 0;
    if !enabled {
        set_native_context_prompt_occupied(false);
        return;
    }
    let active = sys + 0xD70;
    let inline = unsafe { rd::<u8>(active + 0x0F) }.unwrap_or(0) & 0x80 != 0;
    let text_ptr = if inline {
        active
    } else {
        unsafe { rd::<usize>(active) }.unwrap_or(0)
    };
    let mut bytes = [0u8; 256];
    let mut len = 0;
    while len < bytes.len() && text_ptr >= 0x1_0000 {
        let Some(byte) = (unsafe { rd::<u8>(text_ptr + len) }) else {
            break;
        };
        if byte == 0 {
            break;
        }
        bytes[len] = byte;
        len += 1;
    }
    let active_text = String::from_utf8_lossy(&bytes[..len]);
    // Our own VISE-registered prompts (targeted entry, managed crib prompts, phone prompt) reach
    // the same native prompt manager, so they must never be mistaken for a vanilla conflict.
    let owned = PROMPTS.try_lock().ok().is_some_and(|mgr| {
        mgr.slots.iter().any(|slot| {
            slot.visible
                && !slot.last_text.is_empty()
                && crate::vise::i18n::translate_owned(&slot.last_text) == active_text
        })
    }) || crate::ui::vise_bridge::vise_prompt_label_matches(&active_text);
    let occupied = !active_text.is_empty() && !owned;
    if occupied != NATIVE_CONTEXT_PROMPT_OCCUPIED.swap(occupied, Ordering::AcqRel) {
        tracing::info!(
            "intimacy[flirt-input]: native active prompt changed occupied={} owned={} text={:?} count={} enabled={} (yielding INPUT_CONTEXT_Y to the vanilla prompt)",
            occupied,
            owned,
            active_text,
            count,
            enabled,
        );
    }
}

pub fn diagnostic_visible_slots() -> Option<Vec<(usize, String)>> {
    let mgr = PROMPTS.try_lock().ok()?;
    Some(
        mgr.slots
            .iter()
            .enumerate()
            .filter(|(_, slot)| slot.visible)
            .map(|(index, slot)| (index, slot.last_text.clone()))
            .collect(),
    )
}

pub struct ArbitrationDiagnostic {
    requested: bool,
    rejection: Option<u32>,
    runtime_flags: Option<u8>,
}

impl std::fmt::Debug for ArbitrationDiagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ArbitrationDiagnostic")
            .field("requested", &self.requested)
            .field("rejection", &self.rejection)
            .field("runtime_flags", &self.runtime_flags)
            .finish()
    }
}

pub fn diagnostic_entry_arbitration() -> Option<ArbitrationDiagnostic> {
    Some(ArbitrationDiagnostic {
        requested: crate::ui::vise_bridge::managed_prompt_active(
            crate::ui::vise_bridge::ManagedPrompt::EscortPrimary,
        ),
        rejection: None,
        runtime_flags: None,
    })
}

pub fn street_twerk_entry_accepted() -> bool {
    crate::ui::vise_bridge::managed_prompt_active(
        crate::ui::vise_bridge::ManagedPrompt::EscortPrimary,
    )
}

#[inline]
fn step_slot_latch(prev_pressed: &mut bool, armed_release: &mut bool, down: bool) -> bool {
    if !*armed_release {
        if !down {
            *armed_release = true;
        }
        *prev_pressed = down;
        return false;
    }
    let edge = down && !*prev_pressed;
    *prev_pressed = down;
    edge
}

fn pad_btn_input_candidates(btn: u32) -> &'static [&'static str] {
    match btn {
        gamepad::BTN_A => &["INPUT_CONTEXT_A", "INPUT_FRONTEND_ACCEPT", "INPUT_SPRINT"],
        gamepad::BTN_B => &[
            "INPUT_CONTEXT_B",
            "INPUT_FRONTEND_CANCEL",
            "INPUT_MELEE_ATTACK_LIGHT",
        ],
        gamepad::BTN_X => &[
            "INPUT_CONTEXT_X",
            "INPUT_FRONTEND_X",
            "INPUT_JUMP",
            "INPUT_RELOAD",
        ],
        gamepad::BTN_Y => &[
            "INPUT_CONTEXT_Y",
            "INPUT_FRONTEND_Y",
            "INPUT_ENTER",
            "INPUT_PICKUP",
        ],
        gamepad::BTN_LB => &[
            "INPUT_FRONTEND_LB",
            "INPUT_OPEN_WHEEL_MENU",
            "INPUT_GAME_MENU_TAB_LEFT",
        ],
        gamepad::BTN_RB => &[
            "INPUT_FRONTEND_RB",
            "INPUT_COVER",
            "INPUT_GAME_MENU_TAB_RIGHT",
        ],
        gamepad::BTN_LT => &["INPUT_CONTEXT_LT", "INPUT_FRONTEND_LT", "INPUT_AIM"],
        gamepad::BTN_RT => &["INPUT_CONTEXT_RT", "INPUT_FRONTEND_RT", "INPUT_ATTACK"],
        gamepad::BTN_LTHUMB => &["INPUT_FRONTEND_LS", "INPUT_DUCK", "INPUT_SPECIAL_ABILITY"],
        gamepad::BTN_RTHUMB => &[
            "INPUT_FRONTEND_RS",
            "INPUT_LOOK_BEHIND",
            "INPUT_SPECIAL_ABILITY_SECONDARY",
        ],
        gamepad::BTN_DPAD_UP => &["INPUT_FRONTEND_UP", "INPUT_PHONE"],
        gamepad::BTN_DPAD_DOWN => &["INPUT_FRONTEND_DOWN", "INPUT_HUD_SPECIAL"],
        gamepad::BTN_DPAD_LEFT => &[
            "INPUT_FRONTEND_LEFT",
            "INPUT_SELECT_QUICKSELECT_SIDEARMS_LEFT",
        ],
        gamepad::BTN_DPAD_RIGHT => &[
            "INPUT_FRONTEND_RIGHT",
            "INPUT_SELECT_QUICKSELECT_SIDEARMS_RIGHT",
        ],
        gamepad::BTN_START => &["INPUT_FRONTEND_PAUSE", "INPUT_FRONTEND_PAUSE_ALTERNATE"],
        gamepad::BTN_BACK => &["INPUT_FRONTEND_SELECT", "INPUT_NEXT_CAMERA"],
        _ => &[],
    }
}

unsafe fn resolve_control_by_names(
    base: usize,
    names: &[&'static str],
) -> Option<(&'static str, u16, u8)> {
    let lookup: unsafe extern "win64" fn(usize, *mut [u8; 4], u32) =
        unsafe { std::mem::transmute(base + RVA_CONTROL_HASH_TO_INPUT) };
    let map_ptr = base + RVA_CONTROL_HASH_MAP;
    for &name in names {
        let hash = joaat(name);
        let mut out = [0u8; 4];
        unsafe { lookup(map_ptr, &mut out, hash) };
        let input_id = u16::from_le_bytes([out[0], out[1]]);
        let input_flag = out[2];
        if input_id != 0 && input_flag != 0 {
            return Some((name, input_id, input_flag));
        }
    }
    None
}

/// Live-updates `CUiPrompt::m_controls` (`[prompt + 0x30..0x44]`) to match the player's
/// full native `PadBind` (or restores the default `INPUT_CONTEXT_Y`/`X` when `PadBind::NONE`),
/// configures the game's native 2-slot bucket coexistence (`FLAG_ALLOW_CONCURRENT_MODES` bit 13 +
/// `[prompt + 0xC7A] = 1`/`2`) whenever both crib prompts share a physical button, refreshes
/// explicit HUD sort order, and marks `[prompt + 0xC7C] |= 0x02` so `CPromptSystem::BeginFrame`
/// rebuilds control buckets cleanly.
unsafe fn sync_slot_controls(
    base: usize,
    slot: &mut PromptSlot,
    slot_idx: usize,
    pad_bind: PadBind,
    allow_shared: bool,
) {
    if slot.ptr == 0
        || (slot.last_pad_bind == Some(pad_bind) && slot.shared_control == allow_shared)
    {
        return;
    }
    let default_cands = if slot_idx == 0 {
        PRIMARY_Y_HASHES
    } else {
        SECONDARY_X_HASHES
    };
    let mut resolved: Vec<(&'static str, u16, u8)> = Vec::new();
    let mut matched = true;

    if pad_bind == PadBind::NONE {
        if let Some(c) = unsafe { resolve_control_input(base, default_cands) } {
            resolved.push(c);
        }
    } else {
        if pad_bind.modifier != 0 {
            if let Some(c) = unsafe {
                resolve_control_by_names(base, pad_btn_input_candidates(pad_bind.modifier))
            } {
                resolved.push(c);
            } else {
                matched = false;
            }
        }
        if let Some(c) =
            unsafe { resolve_control_by_names(base, pad_btn_input_candidates(pad_bind.button)) }
        {
            resolved.push(c);
        } else {
            matched = false;
        }
        if resolved.is_empty() {
            matched = false;
            if let Some(c) = unsafe { resolve_control_input(base, default_cands) } {
                resolved.push(c);
            }
        }
    }

    if resolved.is_empty() {
        return;
    }

    let slot_mask = control_slot_mask(slot_idx, allow_shared);
    unsafe {
        if slot_mask != 0 {
            std::ptr::write_volatile(
                (slot.ptr + UIPROMPT_CONTROL_SLOT_MASK_OFF) as *mut u16,
                slot_mask,
            );
            set_prompt_flag(base, slot.ptr, FLAG_ALLOW_CONCURRENT_MODES, true);
        } else {
            set_prompt_flag(base, slot.ptr, FLAG_ALLOW_CONCURRENT_MODES, false);
            std::ptr::write_volatile((slot.ptr + UIPROMPT_CONTROL_SLOT_MASK_OFF) as *mut u16, 0);
        }

        let base_entries = (slot.ptr + UIPROMPT_CONTROLS_OFF) as *mut u8;
        std::ptr::write_bytes(base_entries, 0, 16);
        for (i, &(_, id, flag)) in resolved.iter().take(4).enumerate() {
            let entry = base_entries.add(i * 4);
            std::ptr::write_unaligned(entry as *mut u16, id);
            *entry.add(2) = flag;
            *entry.add(3) = 0;
        }
        let count_ptr = (slot.ptr + UIPROMPT_CONTROL_COUNT_OFF) as *mut i32;
        std::ptr::write_volatile(count_ptr, resolved.len().min(4) as i32);

        // Invalidate cached `sort_order` so `FillHudData` (`0x14047E55C`) recomputes from explicit `0xC00`.
        std::ptr::write_volatile(
            (slot.ptr + UIPROMPT_SORT_ORDER_CACHE_OFF) as *mut i32,
            SORT_ORDER_UNSET,
        );

        // Trigger `CPromptSystem::BeginFrame` (`0x14097C340` -> `0x1456E1B90`) to rebuild control buckets.
        let rt_flags = (slot.ptr + UIPROMPT_RUNTIME_FLAGS_OFF) as *mut u8;
        let prev_rt = std::ptr::read_volatile(rt_flags);
        std::ptr::write_volatile(rt_flags, prev_rt | UIPROMPT_RUNTIME_FLAG_DIRTY_BUCKETS);

        if let Some(mode) = rd::<usize>(slot.ptr + UIPROMPT_MODE_OFF)
            && is_valid_ptr(mode)
        {
            std::ptr::write_volatile((mode + STD_MODE_PRESSED_BITS_OFF) as *mut u16, 0);
            std::ptr::write_volatile((mode + STD_MODE_PROGRESS_OFF) as *mut f32, 0.0);
        }

        let dirty = (slot.ptr + UIPROMPT_DIRTY_OFF) as *mut u8;
        *dirty |= 2;
        let after: unsafe extern "win64" fn(usize, usize) =
            std::mem::transmute(base + RVA_UIPROMPT_AFTER_SET_TEXT);
        after(slot.ptr, 0);
        if slot.visible {
            set_prompt_enabled(base, slot.ptr, false);
            set_prompt_flag(base, slot.ptr, FLAG_VISIBLE, false);
            slot.visible = false;
        }
    }

    let names: Vec<&str> = resolved.iter().map(|(n, _, _)| *n).collect();
    tracing::info!(
        "intimacy::prompt: slot {slot_idx} controls -> [{}] (bind={}, matched={matched}, concurrent_f13={}, slot_mask={slot_mask:#x})",
        names.join(" + "),
        pad_bind.format_ini(),
        slot_mask != 0
    );
    slot.last_pad_bind = Some(pad_bind);
    slot.shared_control = allow_shared;
    slot.ctrl_count = resolved.len().min(4) as u8;
    slot.pad_matched = matched;
    slot.prev_pressed = false;
    slot.armed_release = false;
}

#[inline]
fn eval_slot_down(ctrl_count: u8, bits: u8, progress: f32, kb_active: bool) -> bool {
    if ctrl_count >= 2 {
        if kb_active {
            // Physical keyboard key active with the default Game Prompt:
            // the Xbox title maps control[1] (e.g. `INPUT_CONTEXT_Y` -> `F`, `INPUT_CONTEXT_X` -> `Space`).
            let action_bit: u8 = 1u8 << (ctrl_count - 1);
            (bits & action_bit) != 0
        } else {
            // Controller / idle: require ALL bound controls simultaneously (e.g. `LB + Y` => bits & 0x3 == 0x3)
            // so a bare `Y`/`X` press or 1-frame release lag (`bits = 0x2, progress = 0.00`) NEVER fires.
            let req_mask: u8 = (1u8 << ctrl_count) - 1;
            (bits & req_mask) == req_mask
        }
    } else {
        (bits & 1) != 0 || progress > 0.5
    }
}

fn poll_slot_triggered(slot: &mut PromptSlot, label: &str, kb_active: bool) -> bool {
    if crate::is_scene_active()
        || (slot.native_context && NATIVE_CONTEXT_PROMPT_OCCUPIED.load(Ordering::Acquire))
        || !slot.visible
        || !is_valid_ptr(slot.ptr)
    {
        slot.prev_pressed = false;
        slot.armed_release = false;
        return false;
    }
    let Some(mode) = (unsafe { rd::<usize>(slot.ptr + UIPROMPT_MODE_OFF) }) else {
        return false;
    };
    if !is_valid_ptr(mode) {
        return false;
    }
    let bits = unsafe { rd::<u8>(mode + STD_MODE_PRESSED_BITS_OFF) }.unwrap_or(0);
    let progress = unsafe { rd::<f32>(mode + STD_MODE_PROGRESS_OFF) }.unwrap_or(0.0);
    let down = eval_slot_down(slot.ctrl_count, bits, progress, kb_active);
    let triggered = step_slot_latch(&mut slot.prev_pressed, &mut slot.armed_release, down);
    if triggered {
        let log_lbl = if slot.last_text.is_empty() {
            label
        } else {
            slot.last_text.as_str()
        };
        let rejection = unsafe { rd::<u32>(slot.ptr + UIPROMPT_REJECTION_OFF) };
        tracing::info!(
            "intimacy::prompt: native CUiPrompt '{log_lbl}' triggered (slot={:#x}, mode={mode:#x}, bits={bits:#x}, progress={progress:.2}, kb_active={kb_active}, rejection={rejection:?})",
            slot.ptr
        );
    }
    triggered
}

/// Polls the game's native `CStandardPromptMode` input state for both registered crib prompts.
/// `kb_active` must be true ONLY when a physical keyboard key (not a controller button or its
/// release-lag frame) is actively driving input.
/// Returns `(primary_triggered, secondary_triggered)` on a clean rising edge after release.
pub fn poll_triggered(kb_active: bool) -> (bool, bool) {
    let primary = if crate::ui::vise_bridge::managed_prompt_active(
        crate::ui::vise_bridge::ManagedPrompt::SpendTime,
    ) {
        crate::ui::vise_bridge::take_managed_prompt(
            crate::ui::vise_bridge::ManagedPrompt::SpendTime,
        )
    } else if READY.load(Ordering::Acquire) {
        PROMPTS.try_lock().is_ok_and(|mut mgr| {
            poll_slot_triggered(&mut mgr.slots[0], "Spend Time With Mandy", kb_active)
        })
    } else {
        false
    };
    let secondary = if crate::ui::vise_bridge::managed_prompt_active(
        crate::ui::vise_bridge::ManagedPrompt::SendHome,
    ) {
        crate::ui::vise_bridge::take_managed_prompt(crate::ui::vise_bridge::ManagedPrompt::SendHome)
    } else if READY.load(Ordering::Acquire) {
        PROMPTS.try_lock().is_ok_and(|mut mgr| {
            poll_slot_triggered(&mut mgr.slots[1], "Send Mandy Home", kb_active)
        })
    } else {
        false
    };
    (primary, secondary)
}

/// Queues the VISE-managed phone prompt for the host tick. Slot 2 is intentionally no longer
/// allocated by VISF.
pub fn set_phone_book_prompt(label: Option<&str>) {
    crate::ui::vise_bridge::pump_phone_book_prompt(label);
}

/// Clears trigger edge latches while prompts are inactive/occluded so stale presses never fire later.
pub fn reset_trigger_latches() {
    if !READY.load(Ordering::Acquire) {
        return;
    }
    if let Ok(mut mgr) = PROMPTS.try_lock() {
        for slot in &mut mgr.slots[..2] {
            slot.prev_pressed = false;
            slot.armed_release = false;
        }
    }
}

/// Takes VISE edges for the context-specific furniture/wall/car prompts.
pub fn poll_furniture_triggered() -> (bool, bool) {
    let primary = crate::ui::vise_bridge::take_managed_prompt(
        crate::ui::vise_bridge::ManagedPrompt::FurniturePrimary,
    ) || crate::ui::vise_bridge::take_managed_prompt(
        crate::ui::vise_bridge::ManagedPrompt::CarPrimary,
    );
    let secondary = crate::ui::vise_bridge::take_managed_prompt(
        crate::ui::vise_bridge::ManagedPrompt::CarSecondary,
    );
    (primary, secondary)
}

/// Clears trigger latches on all context-specific furniture/wall/car VISE prompts.
pub fn reset_furniture_latch() {
    crate::ui::vise_bridge::reset_managed_prompt(
        crate::ui::vise_bridge::ManagedPrompt::FurniturePrimary,
    );
    crate::ui::vise_bridge::reset_managed_prompt(crate::ui::vise_bridge::ManagedPrompt::CarPrimary);
    crate::ui::vise_bridge::reset_managed_prompt(
        crate::ui::vise_bridge::ManagedPrompt::CarSecondary,
    );
}

/// Shows or hides context-specific furniture/wall/car VISE prompts:
/// - `is_car == false`: shows the primary `[Y / E]` action and optionally keeps the companion
///   dismiss prompt visible right underneath so
///   players can immediately dismiss their date after finishing a truck-bed, wall, or furniture scene.
/// - `is_car == true`: shows `[X / G]` + optional `[B]` so `[Y]` ALWAYS
///   enters/exits vehicles cleanly with zero conflict.
/// Must be called on the script thread under `RVA_NATIVES_LOCK`.
pub fn set_furniture_prompts(
    primary: Option<&str>,
    secondary: Option<&str>,
    is_car: bool,
    dismiss_opt: Option<(&str, PadBind)>,
) {
    let _ = crate::ui::vise_bridge::set_managed_prompt(
        crate::ui::vise_bridge::ManagedPrompt::SpendTime,
        None,
    );
    let vise_primary = crate::ui::vise_bridge::ManagedPrompt::FurniturePrimary;
    let vise_car_primary = crate::ui::vise_bridge::ManagedPrompt::CarPrimary;
    let vise_car_secondary = crate::ui::vise_bridge::ManagedPrompt::CarSecondary;
    if is_car {
        if let Err(status) = crate::ui::vise_bridge::set_managed_prompt(vise_primary, None) {
            tracing::error!("intimacy[VISE]: hide furniture prompt failed status={status}");
        }
        if let Err(status) = crate::ui::vise_bridge::set_managed_prompt(vise_car_primary, primary) {
            tracing::error!("intimacy[VISE]: car primary prompt failed status={status}");
        }
        if let Err(status) =
            crate::ui::vise_bridge::set_managed_prompt(vise_car_secondary, secondary)
        {
            tracing::error!("intimacy[VISE]: car secondary prompt failed status={status}");
        }
    } else {
        if let Err(status) = crate::ui::vise_bridge::set_managed_prompt(vise_car_primary, None) {
            tracing::error!("intimacy[VISE]: hide car primary prompt failed status={status}");
        }
        if let Err(status) = crate::ui::vise_bridge::set_managed_prompt(vise_car_secondary, None) {
            tracing::error!("intimacy[VISE]: hide car secondary prompt failed status={status}");
        }
        if let Err(status) = crate::ui::vise_bridge::set_managed_prompt(vise_primary, primary) {
            tracing::error!("intimacy[VISE]: furniture prompt failed status={status}");
        }
    }

    if let Some((label, bind)) = dismiss_opt {
        if bind == PadBind::NONE {
            let _ = crate::ui::vise_bridge::set_managed_prompt(
                crate::ui::vise_bridge::ManagedPrompt::SendHome,
                Some(label),
            );
        } else {
            let base = BASE.load(Ordering::Acquire);
            if base != 0
                && let Ok(mut mgr) = PROMPTS.try_lock()
                && ensure_initialized(&mut mgr, base)
            {
                unsafe { sync_slot_controls(base, &mut mgr.slots[1], 1, bind, false) };
                apply_slot(base, &mut mgr.slots[1], Some(label));
            }
        }
    } else {
        let _ = crate::ui::vise_bridge::set_managed_prompt(
            crate::ui::vise_bridge::ManagedPrompt::SendHome,
            None,
        );
        if READY.load(Ordering::Acquire) {
            let base = BASE.load(Ordering::Acquire);
            if base != 0
                && let Ok(mut mgr) = PROMPTS.try_lock()
            {
                apply_slot(base, &mut mgr.slots[1], None);
            }
        }
    }
}

/// Updates companion prompts (must be called on the script thread under `RVA_NATIVES_LOCK`),
/// dynamically syncing each slot's native button glyphs (`[prompt + 0x30]`) to the player's rebound `PadBind`
/// and hiding any active furniture/wall/car VISE prompts.
pub fn set_prompts_with_binds(
    primary: Option<&str>,
    primary_pad: PadBind,
    secondary: Option<&str>,
    secondary_pad: PadBind,
) {
    let _ = crate::ui::vise_bridge::set_managed_prompt(
        crate::ui::vise_bridge::ManagedPrompt::FurniturePrimary,
        None,
    );
    let _ = crate::ui::vise_bridge::set_managed_prompt(
        crate::ui::vise_bridge::ManagedPrompt::CarPrimary,
        None,
    );
    let _ = crate::ui::vise_bridge::set_managed_prompt(
        crate::ui::vise_bridge::ManagedPrompt::CarSecondary,
        None,
    );

    if primary_pad == PadBind::NONE {
        if let Err(status) = crate::ui::vise_bridge::set_managed_prompt(
            crate::ui::vise_bridge::ManagedPrompt::SpendTime,
            primary,
        ) {
            tracing::error!("intimacy[VISE]: companion primary prompt failed status={status}");
        }
    } else {
        let _ = crate::ui::vise_bridge::set_managed_prompt(
            crate::ui::vise_bridge::ManagedPrompt::SpendTime,
            None,
        );
    }
    if secondary_pad == PadBind::NONE {
        if let Err(status) = crate::ui::vise_bridge::set_managed_prompt(
            crate::ui::vise_bridge::ManagedPrompt::SendHome,
            secondary,
        ) {
            tracing::error!("intimacy[VISE]: companion secondary prompt failed status={status}");
        }
    } else {
        let _ = crate::ui::vise_bridge::set_managed_prompt(
            crate::ui::vise_bridge::ManagedPrompt::SendHome,
            None,
        );
    }

    if primary_pad == PadBind::NONE && secondary_pad == PadBind::NONE {
        if READY.load(Ordering::Acquire) {
            let base = BASE.load(Ordering::Acquire);
            if base != 0
                && let Ok(mut mgr) = PROMPTS.try_lock()
            {
                apply_slot(base, &mut mgr.slots[0], None);
                apply_slot(base, &mut mgr.slots[1], None);
            }
        }
        return;
    }

    let base = BASE.load(Ordering::Acquire);
    if base == 0 {
        return;
    }
    let Ok(mut mgr) = PROMPTS.try_lock() else {
        return;
    };
    if primary.is_none() && secondary.is_none() {
        if !mgr.init_attempted {
            return;
        }
    } else if !ensure_initialized(&mut mgr, base) {
        return;
    }
    let allow_shared = primary.is_some()
        && secondary.is_some()
        && slots_share_physical_button(primary_pad, secondary_pad);
    if primary.is_some() && primary_pad != PadBind::NONE {
        unsafe { sync_slot_controls(base, &mut mgr.slots[0], 0, primary_pad, allow_shared) };
    }
    if secondary.is_some() && secondary_pad != PadBind::NONE {
        unsafe { sync_slot_controls(base, &mut mgr.slots[1], 1, secondary_pad, allow_shared) };
    }
    apply_slot(
        base,
        &mut mgr.slots[0],
        (primary_pad != PadBind::NONE).then_some(primary).flatten(),
    );
    apply_slot(
        base,
        &mut mgr.slots[1],
        (secondary_pad != PadBind::NONE)
            .then_some(secondary)
            .flatten(),
    );
}

/// Immediately hides all companion and furniture prompts.
pub fn hide_all() {
    set_prompts_with_binds(None, PadBind::NONE, None, PadBind::NONE);
}

/// Returns `true` when any Escort / Strip Club VISE prompt is currently requested.
pub fn has_visible_escort_prompts() -> bool {
    [
        crate::ui::vise_bridge::ManagedPrompt::EscortPrimary,
        crate::ui::vise_bridge::ManagedPrompt::EscortSecondary,
        crate::ui::vise_bridge::ManagedPrompt::EscortCancel,
    ]
    .into_iter()
    .any(crate::ui::vise_bridge::managed_prompt_active)
}

/// Shows or hides VISE prompts for Lucia's Pole Dance, Street Twerk, and Street Escort loops.
/// Must be called on the script thread under `RVA_NATIVES_LOCK`.
/// Returns `false` if the VISE request state cannot be updated so the caller can retry next tick.
pub fn set_escort_prompts(
    primary: Option<&str>,
    secondary: Option<&str>,
    cancel: Option<&str>,
) -> bool {
    let p = crate::ui::vise_bridge::set_managed_prompt(
        crate::ui::vise_bridge::ManagedPrompt::EscortPrimary,
        primary,
    );
    let s = crate::ui::vise_bridge::set_managed_prompt(
        crate::ui::vise_bridge::ManagedPrompt::EscortSecondary,
        secondary,
    );
    let c = crate::ui::vise_bridge::set_managed_prompt(
        crate::ui::vise_bridge::ManagedPrompt::EscortCancel,
        cancel,
    );
    if p.is_err() || s.is_err() || c.is_err() {
        return false;
    }
    true
}

/// Takes VISE edges for the Escort / Dance prompts:
/// returns `(primary_y, secondary_x, cancel_b)`.
pub fn poll_escort_triggered() -> (bool, bool, bool) {
    let p = crate::ui::vise_bridge::take_managed_prompt(
        crate::ui::vise_bridge::ManagedPrompt::EscortPrimary,
    );
    let s = crate::ui::vise_bridge::take_managed_prompt(
        crate::ui::vise_bridge::ManagedPrompt::EscortSecondary,
    );
    let c = crate::ui::vise_bridge::take_managed_prompt(
        crate::ui::vise_bridge::ManagedPrompt::EscortCancel,
    );
    (p, s, c)
}

/// Clears trigger latches on all Escort / Dance VISE prompts.
pub fn reset_escort_latches() {
    crate::ui::vise_bridge::reset_managed_prompt(
        crate::ui::vise_bridge::ManagedPrompt::EscortPrimary,
    );
    crate::ui::vise_bridge::reset_managed_prompt(
        crate::ui::vise_bridge::ManagedPrompt::EscortSecondary,
    );
    crate::ui::vise_bridge::reset_managed_prompt(
        crate::ui::vise_bridge::ManagedPrompt::EscortCancel,
    );
}

// ============================================================================
// Native Throw-Cash & 919 Cover-Charge Suppression (Lucia's own club shift only)
// ============================================================================
// The vanilla strip-club script registers a `[Q / LB] Throw Cash` CUiPrompt near stage
// dancers. When the player IS Lucia on her own clocked-in shift, she is the worker, not
// the patron, so that native prompt is meaningless and competes with VISF's stage prompts.
// Jason's stage-show flow (where throwing cash at Lucia is real gameplay) is untouched:
// suppression is gated on `strip_club::is_on_shift()` AND the local player being Lucia.
//
// Inside NINE1NINE (919), the vanilla club also charges a cover fee on the corridor into
// the dance floor. Lucia on her own shift works there and must pass for free: both the
// native fee prompt and the `CInventory::RemoveItemAutoResolve` cash deduction are vetoed
// only while `strip_club::is_lucia_working_nine1nine()` holds.
//
// `CUiPrompt::Register` (`0x14050A080`) keeps registered `CUiPrompt*` in `[sys + 0x128]`
// with count `[sys + 0x130]` (u16) and capacity `[sys + 0x132]` (u16). Vanilla scripts
// show prompts via `CUiPrompt::SetFlag(prompt, 0, true)`; detouring it vetoes visibility
// at the exact point it is requested, and the per-frame scan handles direct writes.

pub static ORIG_UIPROMPT_SET_FLAG: AtomicUsize = AtomicUsize::new(0);
pub static ORIG_INV_REMOVE_ITEM_AUTO: AtomicUsize = AtomicUsize::new(0);

static SUPPRESS_NATIVE_TIP_PROMPTS: AtomicBool = AtomicBool::new(false);
static SUPPRESS_919_ENTRY_FEE: AtomicBool = AtomicBool::new(false);
static LAST_TIP_PROMPT_DIAG_MS: AtomicU64 = AtomicU64::new(0);
static SHOULDER_INPUT_IDS: OnceLock<Vec<u16>> = OnceLock::new();

/// Cover charge is $50 in NINE1NINE; bound the veto to small currency spends so a large
/// scripted or accidental purchase can never be silently swallowed by this work-mode rule.
const MAX_SUPPRESSED_919_COVER_USD: i64 = 100;

const UIPROMPT_UNIQUE_ID_OFF: usize = 0xBD0;
const CPROMPT_SYSTEM_PROMPTS_OFF: usize = 0x128;
const CPROMPT_SYSTEM_PROMPT_COUNT_OFF: usize = 0x130;
const CPROMPT_SYSTEM_PROMPT_CAP_OFF: usize = 0x132;

/// `Q` maps to `BTN_LB` in LARP's controls.ini and `BTN_RB` in VODKA's bindings.ini;
/// the vanilla throw-cash / tip prompt uses one of these shoulder-button controls.
const THROW_CASH_CONTROL_HASHES: &[u32] = &[
    0xE885_EF16, // INPUT_FRONTEND_LB
    0x5D0E_1CB9, // INPUT_CONTEXT_LB
    0xDE79_4E3E, // INPUT_COVER
    0xAC4B_D4F1, // INPUT_OPEN_WHEEL_MENU
    0xCBD5_B26E, // INPUT_GAME_MENU_TAB_LEFT
    0x17BE_C168, // INPUT_FRONTEND_RB
    0x9654_DBE5, // INPUT_CONTEXT_RB
    0x110A_D1D2, // INPUT_GAME_MENU_TAB_RIGHT
];

fn shoulder_button_input_ids(base: usize) -> &'static [u16] {
    SHOULDER_INPUT_IDS.get_or_init(|| {
        let mut ids = Vec::new();
        for &hash in THROW_CASH_CONTROL_HASHES {
            if let Some((_, input_id, _)) = (unsafe { resolve_control_input(base, &[("", hash)]) })
                && !ids.contains(&input_id)
            {
                ids.push(input_id);
            }
        }
        ids
    })
}

fn is_visf_native_prompt(unique_id: u64) -> bool {
    matches!(unique_id, PROMPT_ID_SPEND_TIME | PROMPT_ID_SEND_HOME)
}

/// Reads the live `atlString` char* at `CUiPrompt + 0xB50` without risking a fault on a
/// partially constructed prompt.
///
/// `CUiPrompt::SetFlag` can fire while the prompt's `atlString` still holds inline/short
/// characters (SSO) or stale ASCII in its pointer slot (e.g. `0x004D5441` = "ATM" observed in
/// Delights Cabaret). `is_valid_ptr` alone accepted such low values, and blindly reading 128
/// bytes at "ATM" caused an unhandled `0xC0000005`. Real 64-bit user-mode heap strings live far
/// above 4 GiB and must be committed readable across the whole probed window.
unsafe fn native_prompt_text(prompt: usize) -> String {
    const MAX_TEXT: usize = 128;
    let Some(ptr) = (unsafe { rd::<usize>(prompt + UIPROMPT_TEXT_OFF) }) else {
        return String::new();
    };
    if !is_plausible_prompt_cstr_ptr(ptr) || !is_committed_read(ptr, 1) {
        return String::new();
    }
    let readable = if is_committed_read(ptr, MAX_TEXT) {
        MAX_TEXT
    } else {
        (1..MAX_TEXT)
            .rev()
            .find(|&n| is_committed_read(ptr, n))
            .unwrap_or(0)
    };
    if readable == 0 {
        return String::new();
    }
    let bytes = unsafe { std::slice::from_raw_parts(ptr as *const u8, readable) };
    let len = bytes.iter().position(|&b| b == 0).unwrap_or(readable);
    String::from_utf8_lossy(&bytes[..len]).into_owned()
}

/// Pure guard for the minimum user-mode pointer threshold used by `native_prompt_text`.
fn is_plausible_prompt_cstr_ptr(ptr: usize) -> bool {
    ptr >= 0x1_0000_0000 && ptr < 0x0000_7FFF_FFFF_0000
}

fn native_prompt_input_ids(prompt: usize) -> Vec<u16> {
    let count = unsafe { rd::<u32>(prompt + UIPROMPT_CONTROL_COUNT_OFF) }
        .unwrap_or(0)
        .min(4);
    (0..count)
        .filter_map(|i| unsafe { rd::<u16>(prompt + UIPROMPT_CONTROLS_OFF + (i as usize) * 4) })
        .collect()
}

/// Pure policy predicate for the 919 lobby-to-dance-floor cover-charge prompt. Unlike the
/// throw-cash prompt this one can be bound to any interact key (Y/E/etc.), so wording is the
/// discriminator; VISF's own prompts are always excluded by unique ID.
fn should_suppress_native_entry_fee_fields(unique_id: u64, text: &str) -> bool {
    if is_visf_native_prompt(unique_id) {
        return false;
    }
    let lower = text.to_ascii_lowercase();
    let has_price = lower.contains('$');
    lower.contains("entry fee")
        || lower.contains("cover charge")
        || lower.contains("cover fee")
        || lower.contains("pay cover")
        || lower.contains("pay to enter")
        || lower.contains("pay (")
        || lower.contains("admission")
        || (lower.contains("dance floor")
            && (has_price || lower.contains("pay") || lower.contains("fee")))
        || text.contains("入场费")
        || (text.contains("入场") && (has_price || text.contains("费") || text.contains("支付")))
        || (text.contains("支付") && (has_price || text.contains("费")))
        || text.contains("门票")
        || text.contains("落座费")
}

/// Pure policy predicate, unit-tested without a live game process. The cash/tip wording is
/// required AND the prompt must be bound to the Q/LB/RB shoulder key, so unrelated prompts
/// that happen to share the button (e.g. "Leave Club") stay visible.
fn should_suppress_native_tip_fields(
    unique_id: u64,
    text: &str,
    input_ids: &[u16],
    shoulder_ids: &[u16],
) -> bool {
    if is_visf_native_prompt(unique_id) {
        return false;
    }
    let lower = text.to_ascii_lowercase();
    let tip_text = lower.contains("cash")
        || lower.contains("money")
        || lower.contains("tip")
        || lower.contains("rain")
        || lower.contains("dollar")
        || lower.contains("throw")
        || lower.contains("give")
        || lower.contains("donate")
        || lower.contains('$')
        || text.contains('钱')
        || text.contains("小费")
        || text.contains("打赏");
    tip_text && input_ids.iter().any(|id| shoulder_ids.contains(id))
}

fn should_suppress_native_club_prompt(
    active: bool,
    nine1nine: bool,
    unique_id: u64,
    text: &str,
    input_ids: &[u16],
    shoulder_ids: &[u16],
) -> bool {
    if is_visf_native_prompt(unique_id) {
        return false;
    }
    (active && should_suppress_native_tip_fields(unique_id, text, input_ids, shoulder_ids))
        || (nine1nine && should_suppress_native_entry_fee_fields(unique_id, text))
}

/// Detour of `CUiPrompt::SetFlag(prompt, flag_idx, val)` (`0x140508870`). Vetoes the visible bit
/// for vanilla throw-cash prompts during Lucia's solo club shift and for 919 cover-charge prompts
/// while she is working inside 919.
pub unsafe extern "win64" fn hook_ui_prompt_set_flag(prompt: usize, flag_idx: u32, val: u8) {
    let mut val = val;
    if (SUPPRESS_NATIVE_TIP_PROMPTS.load(Ordering::Acquire)
        || SUPPRESS_919_ENTRY_FEE.load(Ordering::Acquire))
        && flag_idx == FLAG_VISIBLE
        && val != 0
        && is_valid_ptr(prompt)
    {
        let base = BASE.load(Ordering::Acquire);
        if base != 0 {
            let suppress = should_suppress_native_club_prompt(
                SUPPRESS_NATIVE_TIP_PROMPTS.load(Ordering::Acquire),
                SUPPRESS_919_ENTRY_FEE.load(Ordering::Acquire),
                unsafe { rd::<u64>(prompt + UIPROMPT_UNIQUE_ID_OFF) }.unwrap_or(0),
                &unsafe { native_prompt_text(prompt) },
                &native_prompt_input_ids(prompt),
                shoulder_button_input_ids(base),
            );
            if suppress {
                val = 0;
            }
        }
    }
    let orig = ORIG_UIPROMPT_SET_FLAG.load(Ordering::Acquire);
    if orig != 0 {
        let f: unsafe extern "win64" fn(usize, u32, u8) = unsafe { std::mem::transmute(orig) };
        unsafe { f(prompt, flag_idx, val) };
    }
}

/// Pure policy predicate for vetoing the 919 corridor cover charge via
/// `CInventory::RemoveItemAutoResolve` (`0x02EC_18F0`). Only small Green Wallet currency spends
/// are suppressed while Lucia is on shift inside 919.
fn should_suppress_919_cover_deduction(active: bool, cat_hash: u32, amount: i64) -> bool {
    active && cat_hash == HASH_CURRENCY_CAT && amount > 0 && amount <= MAX_SUPPRESSED_919_COVER_USD
}

/// Detour of `CInventory::RemoveItemAutoResolve(inv, out_op_id, cat_hash, amount,
/// container_filter, reason_hash, flag_ptr, extra)` (`0x142EC18F0`, void return).
/// Vetoes the NINE1NINE cover-charge deduction during Lucia's own work shift; the game's
/// script continues normally after the call, so the doorway opens without taking her cash.
pub unsafe extern "win64" fn hook_inv_remove_item_auto(
    inv: usize,
    out_op_id: *mut u32,
    cat_hash: u32,
    amount: i64,
    container_filter: u32,
    reason_hash: u32,
    flag_ptr: *const u8,
    extra: u32,
) {
    if SUPPRESS_919_ENTRY_FEE.load(Ordering::Acquire)
        && should_suppress_919_cover_deduction(true, cat_hash, amount)
    {
        if !out_op_id.is_null() {
            unsafe { *out_op_id = 0 };
        }
        tracing::info!(
            "intimacy[club]: suppressed 919 corridor cover charge ${amount} (inv={inv:#x}, reason={reason_hash:#x}) during Lucia work shift"
        );
        return;
    }
    let orig = ORIG_INV_REMOVE_ITEM_AUTO.load(Ordering::Acquire);
    if orig != 0 {
        let f: unsafe extern "win64" fn(usize, *mut u32, u32, i64, u32, u32, *const u8, u32) =
            unsafe { std::mem::transmute(orig) };
        unsafe {
            f(
                inv,
                out_op_id,
                cat_hash,
                amount,
                container_filter,
                reason_hash,
                flag_ptr,
                extra,
            )
        };
    }
}

/// Per-frame fallback for direct visibility writes plus throttled diagnostics of native
/// prompts visible during Lucia's solo shift (so a newly worded vanilla tip prompt can be
/// added to the policy without guessing). Also refreshes the 919 cover-fee suppression flags.
pub unsafe fn pump_native_tip_suppression(now_ms: u64) {
    let active = crate::interaction::strip_club::is_on_shift()
        && local_player_ped().is_some_and(|p| is_lucia_ped(p) && !is_ped_dead_or_dying(p));
    let nine1nine = crate::interaction::strip_club::is_lucia_working_nine1nine();
    SUPPRESS_NATIVE_TIP_PROMPTS.store(active, Ordering::Release);
    SUPPRESS_919_ENTRY_FEE.store(nine1nine, Ordering::Release);
    if !active && !nine1nine {
        return;
    }
    let base = BASE.load(Ordering::Acquire);
    if base == 0 {
        return;
    }
    let Some(sys) = get_prompt_system(base) else {
        return;
    };
    let count = unsafe { rd::<u16>(sys + CPROMPT_SYSTEM_PROMPT_COUNT_OFF) }.unwrap_or(0) as usize;
    let cap = unsafe { rd::<u16>(sys + CPROMPT_SYSTEM_PROMPT_CAP_OFF) }.unwrap_or(0) as usize;
    let Some(arr) = (unsafe { rd::<usize>(sys + CPROMPT_SYSTEM_PROMPTS_OFF) }) else {
        return;
    };
    if !is_valid_ptr(arr) || count == 0 || count > cap || cap > 4096 {
        return;
    }
    let shoulder_ids = shoulder_button_input_ids(base);
    let diag = now_ms.saturating_sub(LAST_TIP_PROMPT_DIAG_MS.load(Ordering::Acquire)) >= 1500;
    if diag {
        LAST_TIP_PROMPT_DIAG_MS.store(now_ms, Ordering::Release);
    }
    for i in 0..count {
        let Some(prompt) = (unsafe { rd::<usize>(arr + i * 8) }) else {
            continue;
        };
        if !is_valid_ptr(prompt) {
            continue;
        }
        let visible = unsafe { rd::<u64>(prompt + 0xC0) }.is_some_and(|bits| bits & 1 != 0);
        let unique_id = unsafe { rd::<u64>(prompt + UIPROMPT_UNIQUE_ID_OFF) }.unwrap_or(0);
        let text = unsafe { native_prompt_text(prompt) };
        let input_ids = native_prompt_input_ids(prompt);
        let suppressed = should_suppress_native_club_prompt(
            active,
            nine1nine,
            unique_id,
            &text,
            &input_ids,
            shoulder_ids,
        );
        if suppressed && visible {
            unsafe { set_prompt_flag(base, prompt, FLAG_VISIBLE, false) };
        }
        if diag && visible && !text.is_empty() && (active || nine1nine) {
            tracing::info!(
                "intimacy[prompt]: solo-shift native prompt id={unique_id:#x} text='{}' inputs={input_ids:?} suppressed={suppressed}",
                text
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_scene_suppresses_every_prompt_display_request() {
        assert_eq!(
            scene_safe_slot_text(true, false, false, true, Some("Use Bed")),
            None
        );
        assert_eq!(
            scene_safe_slot_text(false, false, false, true, Some("Use Bed")),
            Some("Use Bed")
        );
        assert_eq!(scene_safe_slot_text(true, false, false, false, None), None);
        assert_eq!(
            scene_safe_slot_text(false, true, false, true, Some("Use Bed")),
            None
        );
    }

    #[test]
    fn native_context_prompt_only_suppresses_same_key_slots() {
        assert_eq!(
            scene_safe_slot_text(false, false, true, true, Some("Flirt")),
            None
        );
        assert_eq!(
            scene_safe_slot_text(false, false, true, false, Some("Strip Top")),
            Some("Strip Top")
        );
        assert_eq!(
            scene_safe_slot_text(false, false, false, true, Some("Flirt")),
            Some("Flirt")
        );
    }

    #[test]
    fn prompt_params_is_16_byte_aligned() {
        assert_eq!(std::mem::align_of::<AlignedPromptParams>(), 16);
        assert!(std::mem::size_of::<AlignedPromptParams>() >= 0xB4);
    }

    #[test]
    fn prompt_ids_are_disjoint_from_burglary() {
        assert_eq!(NATIVE_PROMPT_SPECS.len(), 2);
        for (i, spec) in NATIVE_PROMPT_SPECS.iter().enumerate() {
            assert!(spec.slot_index < 2);
            assert!(spec.initial_label.len() > 0);
            assert!(
                NATIVE_PROMPT_SPECS[..i]
                    .iter()
                    .all(|other| other.slot_index != spec.slot_index
                        && other.unique_id != spec.unique_id)
            );
        }
        assert_ne!(PROMPT_ID_SPEND_TIME, PROMPT_ID_SEND_HOME);
        assert!(PROMPT_ID_SPEND_TIME > 0xBEBE_5000);
        assert!(PROMPT_ID_SEND_HOME > 0xBEBE_5000);
    }

    #[test]
    fn prompt_latch_requires_release_before_firing_rising_edge() {
        let mut prev = false;
        let mut armed = false;
        // Button already held when prompt first appears (e.g. exiting car with F/Y) -> must not fire.
        assert!(!step_slot_latch(&mut prev, &mut armed, true));
        assert!(!armed);
        assert!(!step_slot_latch(&mut prev, &mut armed, true));
        // Release arms the latch.
        assert!(!step_slot_latch(&mut prev, &mut armed, false));
        assert!(armed);
        // Next fresh press fires once, held frame does not re-fire.
        assert!(step_slot_latch(&mut prev, &mut armed, true));
        assert!(!step_slot_latch(&mut prev, &mut armed, true));
        assert!(!step_slot_latch(&mut prev, &mut armed, false));
        assert!(step_slot_latch(&mut prev, &mut armed, true));
    }

    #[test]
    fn combo_slot_blocks_bare_y_release_lag_and_allows_kb_default() {
        // Exact live regression from the plugin log line 385: `LB+Y` bound (`ctrl_count=2`),
        // controller tapped bare `Y` and released (`bits=0x2, progress=0.00, kb_active=false`).
        assert!(!eval_slot_down(2, 0x02, 0.0, false));
        // Bare `LB` alone (`bits=0x01`) must also never fire on controller.
        assert!(!eval_slot_down(2, 0x01, 0.0, false));
        // Full `LB+Y` combo (`bits=0x03` / `0x33`) fires cleanly on controller.
        assert!(eval_slot_down(2, 0x03, 1.0, false));
        assert!(eval_slot_down(2, 0x33, 1.0, false));
        // Default keyboard `F` / `Space` (`bits=0x02`, physical KB key active) still fires cleanly.
        assert!(eval_slot_down(2, 0x02, 0.0, true));
        // Single-control prompt (`ctrl_count=1`) fires on bit 0 or progress > 0.5.
        assert!(eval_slot_down(1, 0x01, 0.0, false));
        assert!(!eval_slot_down(1, 0x02, 0.0, false));
    }

    #[test]
    fn shared_physical_button_detection_enables_native_concurrent_slots_when_needed() {
        use gamepad::{BTN_LB, BTN_LT, BTN_RB, BTN_X, BTN_Y};

        // Disjoint pairs keep standard exclusive bucket behavior (slot mask = 0).
        assert!(!slots_share_physical_button(PadBind::NONE, PadBind::NONE));
        assert!(!slots_share_physical_button(
            PadBind::single(BTN_Y),
            PadBind::combo(BTN_LT, BTN_X)
        ));
        assert!(!slots_share_physical_button(
            PadBind::combo(BTN_LB, BTN_Y),
            PadBind::combo(BTN_RB, BTN_X)
        ));
        assert!(!slots_share_physical_button(
            PadBind::combo(BTN_LB, BTN_Y),
            PadBind::NONE
        ));
        assert_eq!(control_slot_mask(0, false), 0);
        assert_eq!(control_slot_mask(1, false), 0);

        // Shared-modifier and shared-action pairs assign distinct native `0xC7A` slot masks (`1` & `2`).
        assert!(slots_share_physical_button(
            PadBind::combo(BTN_LB, BTN_Y),
            PadBind::combo(BTN_LB, BTN_X)
        ));
        assert!(slots_share_physical_button(
            PadBind::combo(BTN_LT, BTN_Y),
            PadBind::combo(BTN_LT, BTN_X)
        ));
        assert!(slots_share_physical_button(
            PadBind::combo(BTN_LT, BTN_Y),
            PadBind::single(BTN_Y)
        ));
        assert!(slots_share_physical_button(
            PadBind::single(BTN_Y),
            PadBind::combo(BTN_LT, BTN_Y)
        ));
        assert!(slots_share_physical_button(
            PadBind::combo(BTN_LB, BTN_Y),
            PadBind::combo(BTN_RB, BTN_Y)
        ));
        assert!(slots_share_physical_button(
            PadBind::single(BTN_Y),
            PadBind::single(BTN_Y)
        ));
        assert_eq!(control_slot_mask(0, true), 1);
        assert_eq!(control_slot_mask(1, true), 2);
        assert_eq!(control_slot_mask(2, true), 0);
    }

    #[test]
    fn send_home_slot_survives_the_followup_block_while_target_locked() {
        // The aim/target-lock input raises FOLLOWUP_LOCK_BLOCKED, but slot 1 ("Send <Name> Home")
        // only ever appears while that input is held: it must stay visible in exactly that case.
        assert!(!followup_lock_hides_slot(false, true, true));
        assert!(followup_lock_hides_slot(false, true, false));
        // Slot 0 (native context / Spend Time) keeps the original suppression.
        assert!(followup_lock_hides_slot(true, true, true));
        assert!(!followup_lock_hides_slot(true, false, true));
        assert!(!followup_lock_hides_slot(false, false, false));
    }

    #[test]
    fn solo_shift_suppresses_only_shoulder_bound_throw_cash_prompts() {
        let shoulder = &[0x1234u16];
        for text in [
            "Throw Cash",
            "Make It Rain",
            "Give Money (~1$~)",
            "Cash (~1$~)",
            "Tip Dancer",
            "给钱（~1$~）",
            "撒钱",
        ] {
            assert!(
                should_suppress_native_tip_fields(0xDEAD_BEEF, text, shoulder, shoulder),
                "expected suppression for '{text}'"
            );
            assert!(
                !should_suppress_native_tip_fields(0xDEAD_BEEF, text, &[0x9999], shoulder),
                "unrelated control must stay visible for '{text}'"
            );
        }
        assert!(!should_suppress_native_tip_fields(
            0xDEAD_BEEF,
            "Leave Club",
            shoulder,
            shoulder
        ));
        assert!(!should_suppress_native_tip_fields(
            PROMPT_ID_SPEND_TIME,
            "Throw Cash",
            shoulder,
            shoulder
        ));
        assert!(!should_suppress_native_tip_fields(
            PROMPT_ID_SEND_HOME,
            "Give Money",
            shoulder,
            shoulder
        ));
    }

    #[test]
    fn nine1nine_work_shift_suppresses_cover_prompt_and_small_currency_deduction() {
        let any_key = &[0xABCDu16];
        let shoulder = &[0x1234u16];
        for text in [
            "Entry fee required",
            "Pay ($50)",
            "Pay Cover ($50)",
            "Pay to Enter ($50)",
            "Enter Dance Floor ($50)",
            "Cover Charge ($50)",
            "需要入场费",
            "支付（$50）",
            "入场费（$50）",
        ] {
            assert!(
                should_suppress_native_entry_fee_fields(0xCAFE_BABE, text),
                "expected 919 cover prompt suppression for '{text}'"
            );
            assert!(
                should_suppress_native_club_prompt(
                    false,
                    true,
                    0xCAFE_BABE,
                    text,
                    any_key,
                    shoulder
                ),
                "expected 919 work-mode suppression for '{text}' on any key"
            );
        }
        for text in [
            "Clock Out",
            "Stop Dancing",
            "Perform on Stage Pole",
            "Leave Club",
            "Spend Time With Mandy",
        ] {
            assert!(
                !should_suppress_native_club_prompt(
                    true,
                    true,
                    0xCAFE_BABE,
                    text,
                    any_key,
                    shoulder
                ),
                "VISF/native club prompts must stay visible for '{text}'"
            );
        }
        assert!(!should_suppress_native_club_prompt(
            false,
            false,
            0xCAFE_BABE,
            "Pay ($50)",
            any_key,
            shoulder
        ));
        assert!(!should_suppress_native_entry_fee_fields(
            PROMPT_ID_SPEND_TIME,
            "Pay ($50)"
        ));
        // A prompt whose atlString failed to produce a readable heap char* yields an empty
        // string and must never be mistaken for a fee/tip label (nor crash on NUL scanning).
        assert!(!should_suppress_native_entry_fee_fields(0xCAFE_BABE, ""));
        assert!(!should_suppress_native_tip_fields(
            0xCAFE_BABE,
            "",
            &[0x1234],
            &[0x1234]
        ));
        // Inline ASCII bytes such as 0x004D5441 ("ATM") are never valid 64-bit heap cstr ptrs.
        assert!(!is_plausible_prompt_cstr_ptr(0x004D_5441));
        assert!(!is_plausible_prompt_cstr_ptr(0x0000_0000));
        assert!(!is_plausible_prompt_cstr_ptr(0x0001_0000));
        assert!(is_plausible_prompt_cstr_ptr(0x0000_0002_6BF8_1230));

        assert!(should_suppress_919_cover_deduction(
            true,
            HASH_CURRENCY_CAT,
            50
        ));
        assert!(should_suppress_919_cover_deduction(
            true,
            HASH_CURRENCY_CAT,
            100
        ));
        assert!(!should_suppress_919_cover_deduction(
            false,
            HASH_CURRENCY_CAT,
            50
        ));
        assert!(!should_suppress_919_cover_deduction(
            true,
            HASH_CURRENCY_CAT,
            300
        ));
        assert!(!should_suppress_919_cover_deduction(
            true,
            HASH_CURRENCY_CAT,
            0
        ));
        assert!(!should_suppress_919_cover_deduction(true, 0xDEAD_BEEF, 50));
    }
}
