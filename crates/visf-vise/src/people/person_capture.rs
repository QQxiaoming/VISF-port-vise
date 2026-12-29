//! Debug-only capture of targeted ped resources (model, outfits and playing clips)
//! into `<VISF data dir>/captured-persons.log`. Disabled unless explicitly enabled.
//!
use std::collections::{HashMap, HashSet};
use std::fmt::Write as FmtWrite;
use std::fs::OpenOptions;
use std::io::Write as IoWrite;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};

use crate::interaction::target::InteractionTarget;
use crate::runtime::rva::{self, ENT_FWD_OFF, ENT_RIGHT_OFF};
use crate::ui::vise_bridge::{self, ManagedPrompt};

#[derive(Clone, Copy)]
pub(crate) struct AnimCandidate {
    pub dict: Option<&'static str>,
    pub clip: Option<&'static str>,
    pub dict_hash: u32,
    pub clip_hash: u32,
}

struct State {
    enabled: bool,
    target: Option<InteractionTarget>,
    target_ms: u64,
    pending: Option<PendingCapture>,
}

#[derive(Clone, Copy)]
struct PendingCapture {
    target: InteractionTarget,
    queued_ms: u64,
}

static STATE: Mutex<State> = Mutex::new(State {
    enabled: false,
    target: None,
    target_ms: 0,
    pending: None,
});
/// Debug-only opt-in: no prompt, no log writes, no clip-pointer background map by default.
static DEBUG_ENABLED: AtomicBool = AtomicBool::new(false);
static WORK: AtomicBool = AtomicBool::new(false);
static NEXT_ID: AtomicU64 = AtomicU64::new(1);
static OBSERVATION_TARGET: AtomicUsize = AtomicUsize::new(0);
static OBSERVATION_HANDLE: AtomicU32 = AtomicU32::new(0);
static OBSERVATION_INCOMPLETE: AtomicBool = AtomicBool::new(false);
const MAX_OBSERVED_TASK_TYPES: usize = 64;
const MAX_OBSERVED_SCRIPTED_ANIMS: usize = 16;
/// Global `crClipDict::FindClip` observations are deduplicated before filtering against the
/// actual capture target, so 1024 unique pairs is far more than any one actor can play.
const MAX_OBSERVED_CLIP_LOOKUPS: usize = 1024;
/// The `crClip* -> (dictHash, clipHash)` map is maintained from startup so clips loaded long
/// before a capture can still be resolved from the target director's active clip pointer.
const MAX_CLIP_PTR_MAP: usize = 4096;

static CLIP_LOOKUP_DROPPED: AtomicUsize = AtomicUsize::new(0);
/// Suppresses our own `is_entity_playing_anim_locked` candidate queries from feeding the
/// `FindClip` observation buffer for the next capture.
static CAPTURE_IN_PROGRESS: AtomicBool = AtomicBool::new(false);

struct ClipLookupObservations {
    pairs: Vec<u64>,
    seen: Option<HashSet<u64>>,
    overflow: bool,
}

impl ClipLookupObservations {
    const fn new() -> Self {
        Self {
            pairs: Vec::new(),
            seen: None,
            overflow: false,
        }
    }

    fn record(&mut self, dict_hash: u32, clip_hash: u32) {
        if dict_hash == 0 || clip_hash == 0 {
            return;
        }
        let pair = ((dict_hash as u64) << 32) | (clip_hash as u64);
        let seen = self.seen.get_or_insert_with(|| HashSet::with_capacity(64));
        if !seen.insert(pair) {
            return;
        }
        if self.pairs.len() == MAX_OBSERVED_CLIP_LOOKUPS {
            if let Some(oldest) = self.pairs.first().copied() {
                seen.remove(&oldest);
            }
            self.pairs.remove(0);
            self.overflow = true;
        }
        self.pairs.push(pair);
    }

    fn snapshot(&self) -> (Vec<(u32, u32)>, bool) {
        let pairs = self
            .pairs
            .iter()
            .map(|&pair| ((pair >> 32) as u32, pair as u32))
            .collect();
        (pairs, self.overflow)
    }
}

static CLIP_LOOKUP_OBSERVATIONS: Mutex<ClipLookupObservations> =
    Mutex::new(ClipLookupObservations::new());

/// Direct playback observations from `fwAnimDirector::PlayClip` (`0x1404A4FAB0`), tagged with
/// the `fwAnimDirector*` so they can be attributed to the exact capture target.
struct PlayClipObservations {
    entries: Vec<(usize, u32, u32)>,
    overflow: bool,
}

impl PlayClipObservations {
    const fn new() -> Self {
        Self {
            entries: Vec::new(),
            overflow: false,
        }
    }

    fn record(&mut self, anim_dir: usize, dict_hash: u32, clip_hash: u32) {
        if dict_hash == 0 || clip_hash == 0 || anim_dir == 0 {
            return;
        }
        if self.entries.len() == 256 {
            self.entries.remove(0);
            self.overflow = true;
        }
        if !self.entries.contains(&(anim_dir, dict_hash, clip_hash)) {
            self.entries.push((anim_dir, dict_hash, clip_hash));
        }
    }

    fn for_anim_dir(&self, anim_dir: usize, ped: usize) -> Vec<(u32, u32)> {
        let mut out = Vec::new();
        for &(dir, dict_hash, clip_hash) in &self.entries {
            let owner = unsafe { rva::rd::<usize>(dir) };
            if dir == anim_dir || owner == Some(ped) {
                if !out.contains(&(dict_hash, clip_hash)) {
                    out.push((dict_hash, clip_hash));
                }
            }
        }
        out
    }
}

static PLAY_CLIP_OBSERVATIONS: Mutex<PlayClipObservations> =
    Mutex::new(PlayClipObservations::new());
static PLAY_CLIP_DROPPED: AtomicUsize = AtomicUsize::new(0);

struct ClipPtrMap {
    entries: Vec<(usize, (u32, u32))>,
    seen: Option<HashSet<usize>>,
    overflow: bool,
}

impl ClipPtrMap {
    const fn new() -> Self {
        Self {
            entries: Vec::new(),
            seen: None,
            overflow: false,
        }
    }

    fn record(&mut self, clip_ptr: usize, dict_hash: u32, clip_hash: u32) {
        let seen = self.seen.get_or_insert_with(|| HashSet::with_capacity(64));
        if !seen.insert(clip_ptr) {
            return;
        }
        if self.entries.len() == MAX_CLIP_PTR_MAP {
            if let Some((oldest, _)) = self.entries.first().copied() {
                seen.remove(&oldest);
            }
            self.entries.remove(0);
            self.overflow = true;
        }
        self.entries.push((clip_ptr, (dict_hash, clip_hash)));
    }

    fn resolve(&self, ptrs: &[usize]) -> Vec<(u32, u32)> {
        let mut out = Vec::new();
        for &ptr in ptrs {
            if let Some((_, pair)) = self.entries.iter().find(|(p, _)| *p == ptr) {
                if !out.contains(pair) {
                    out.push(*pair);
                }
            }
        }
        out
    }
}

static CLIP_PTR_MAP: Mutex<ClipPtrMap> = Mutex::new(ClipPtrMap::new());
const MAX_SAMPLED_CLIP_PTRS: usize = 256;
/// A `(dictHash, clipHash)` pair seen this many times in one capture's FindClip buffer is a
/// generic engine clip (e.g. `0x44e21c90`, the default/placeholder clip) rather than a dance.
const GENERIC_CLIP_MIN_COUNT: usize = 3;

/// Samples of `fwAnimDirector::IsPlayingAnim` (`0x1404A503F0`), whose `rcx` is the engine's
/// own `fwAnimDirector*` and `[rcx + 0x00]` is the owning ped. This gives us the target's
/// director even when the `EntityRef16` -> `0x1405C30A10` lookup returns null.
#[derive(Clone, Copy)]
struct AnimDirSample {
    anim_dir: usize,
    owner: usize,
    dict_hash: u32,
    clip_hash: u32,
    current_clip_ptr: usize,
    play_dict_hash: u32,
    play_clip_hash: u32,
}

struct AnimDirObservations {
    entries: Vec<AnimDirSample>,
    overflow: bool,
}

impl AnimDirObservations {
    const fn new() -> Self {
        Self {
            entries: Vec::new(),
            overflow: false,
        }
    }

    fn record(&mut self, sample: AnimDirSample) {
        if let Some(existing) = self
            .entries
            .iter_mut()
            .find(|e| e.anim_dir == sample.anim_dir)
        {
            *existing = sample;
            return;
        }
        if self.entries.len() == 128 {
            self.entries.remove(0);
            self.overflow = true;
        }
        self.entries.push(sample);
    }
}

static ANIM_DIR_OBSERVATIONS: Mutex<AnimDirObservations> = Mutex::new(AnimDirObservations::new());
static ANIM_DIR_DROPPED: AtomicUsize = AtomicUsize::new(0);
static SAMPLED_CLIP_PTRS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

/// Per-owner `fwAnimDirector*` snapshots from `fwAnimDirector::UpdateSecondaryMotion`
/// (`0x04EE_CDC0`), which runs every frame for every animated actor and whose `rcx` is the
/// engine's own director with `[rcx + 0x00] == owner`. This covers peds for which the
/// `EntityRef16` -> `0x05C30A10` lookup returns null, without depending on `IsPlayingAnim`
/// or `PlayClip` firing during the capture window.
#[derive(Clone, Copy)]
struct MotionDirectorSample {
    owner: usize,
    anim_dir: usize,
    current_clip_ptr: usize,
    play_dict_hash: u32,
    play_clip_hash: u32,
}

struct MotionDirectorMap {
    samples: Vec<MotionDirectorSample>,
    overflow: bool,
}

impl MotionDirectorMap {
    const fn new() -> Self {
        Self {
            samples: Vec::new(),
            overflow: false,
        }
    }

    fn record(&mut self, sample: MotionDirectorSample) {
        if let Some(existing) = self.samples.iter_mut().find(|s| s.owner == sample.owner) {
            *existing = sample;
            return;
        }
        if self.samples.len() == 256 {
            self.samples.remove(0);
            self.overflow = true;
        }
        self.samples.push(sample);
    }

    fn for_owner(&self, owner: usize) -> Option<MotionDirectorSample> {
        self.samples.iter().copied().find(|s| s.owner == owner)
    }
}

static MOTION_DIRECTOR_MAP: Mutex<MotionDirectorMap> = Mutex::new(MotionDirectorMap::new());
static MOTION_DIRECTOR_DROPPED: AtomicUsize = AtomicUsize::new(0);

fn sample_clip_ptr(ptr: usize) {
    if let Ok(mut sampled) = SAMPLED_CLIP_PTRS.try_lock() {
        if !sampled.contains(&ptr) {
            if sampled.len() == MAX_SAMPLED_CLIP_PTRS {
                sampled.remove(0);
            }
            sampled.push(ptr);
        }
    }
}

#[derive(Clone, Copy)]
struct TaskObservations {
    ped: usize,
    handle: u32,
    task_types: [u32; MAX_OBSERVED_TASK_TYPES],
    task_type_count: usize,
    scripted_anims: [(u32, u32); MAX_OBSERVED_SCRIPTED_ANIMS],
    scripted_anim_count: usize,
    task_types_overflow: bool,
    scripted_anims_overflow: bool,
}

impl TaskObservations {
    const fn new(ped: usize, handle: u32) -> Self {
        Self {
            ped,
            handle,
            task_types: [0; MAX_OBSERVED_TASK_TYPES],
            task_type_count: 0,
            scripted_anims: [(0, 0); MAX_OBSERVED_SCRIPTED_ANIMS],
            scripted_anim_count: 0,
            task_types_overflow: false,
            scripted_anims_overflow: false,
        }
    }

    fn record_task_type(&mut self, task_type: u32) {
        if self.task_types[..self.task_type_count].contains(&task_type) {
            return;
        }
        if self.task_type_count == self.task_types.len() {
            self.task_types_overflow = true;
            return;
        }
        self.task_types[self.task_type_count] = task_type;
        self.task_type_count += 1;
    }

    fn record_scripted_anim(&mut self, dict_hash: u32, clip_hash: u32) {
        let pair = (dict_hash, clip_hash);
        if self.scripted_anims[..self.scripted_anim_count].contains(&pair) {
            return;
        }
        if self.scripted_anim_count == self.scripted_anims.len() {
            self.scripted_anims_overflow = true;
            return;
        }
        self.scripted_anims[self.scripted_anim_count] = pair;
        self.scripted_anim_count += 1;
    }
}

static TASK_OBSERVATIONS: Mutex<TaskObservations> = Mutex::new(TaskObservations::new(0, 0));

fn target_is_current(target: Option<InteractionTarget>, expected: InteractionTarget) -> bool {
    target == Some(expected)
}

fn animation_status(matched: usize, failed: bool) -> &'static str {
    if failed {
        "incomplete"
    } else if matched == 0 {
        "no_known_match"
    } else {
        "matched"
    }
}

fn format_piece(piece: &crate::people::undress::Piece) -> String {
    format!(
        "Piece {{ item: {:#010x}, variant: {:#010x}, slot: {:#010x} }}",
        piece.item, piece.variant, piece.slot
    )
}

fn append_capture_log(entry: &str) {
    let Some(path) = crate::vise::data_dir().map(|dir| dir.join("captured-persons.log")) else {
        tracing::error!("intimacy[capture]: VISF data directory is not configured");
        return;
    };
    let result = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .and_then(|mut file| file.write_all(entry.as_bytes()));
    if let Err(error) = result {
        tracing::error!(
            "intimacy[capture]: could not append {}: {error}",
            path.display()
        );
    }
}

fn set_observation_target(target: Option<InteractionTarget>) {
    let ped = target.map_or(0, |target| target.ped);
    let handle = target.map_or(0, |target| target.handle);
    if OBSERVATION_TARGET.load(Ordering::Acquire) == ped
        && OBSERVATION_HANDLE.load(Ordering::Acquire) == handle
    {
        return;
    }
    OBSERVATION_TARGET.store(0, Ordering::Release);
    OBSERVATION_HANDLE.store(0, Ordering::Release);
    let mut observations = match TASK_OBSERVATIONS.lock() {
        Ok(observations) => observations,
        Err(poisoned) => {
            tracing::error!(
                "intimacy[capture]: task observation mutex poisoned; resetting observations"
            );
            poisoned.into_inner()
        }
    };
    *observations = TaskObservations::new(ped, handle);
    if let Ok(mut clip_lookups) = CLIP_LOOKUP_OBSERVATIONS.lock() {
        *clip_lookups = ClipLookupObservations::new();
    }
    if let Ok(mut sampled) = SAMPLED_CLIP_PTRS.lock() {
        sampled.clear();
    }
    if let Ok(mut play_clips) = PLAY_CLIP_OBSERVATIONS.lock() {
        *play_clips = PlayClipObservations::new();
    }
    if let Ok(mut anim_dirs) = ANIM_DIR_OBSERVATIONS.lock() {
        *anim_dirs = AnimDirObservations::new();
    }
    if let Ok(mut directors) = MOTION_DIRECTOR_MAP.lock() {
        *directors = MotionDirectorMap::new();
    }
    CLIP_LOOKUP_DROPPED.store(0, Ordering::Release);
    PLAY_CLIP_DROPPED.store(0, Ordering::Release);
    ANIM_DIR_DROPPED.store(0, Ordering::Release);
    MOTION_DIRECTOR_DROPPED.store(0, Ordering::Release);
    OBSERVATION_INCOMPLETE.store(false, Ordering::Release);
    OBSERVATION_HANDLE.store(handle, Ordering::Release);
    OBSERVATION_TARGET.store(ped, Ordering::Release);
}

/// Called from the all-task update detour. The callback never waits on the script thread.
pub(crate) fn observe_task_update(ped: usize, task: usize) {
    let target = OBSERVATION_TARGET.load(Ordering::Acquire);
    let handle = OBSERVATION_HANDLE.load(Ordering::Acquire);
    if target == 0 || target != ped || rva::entity_handle(ped) != Some(handle) {
        return;
    }
    let Some(task_type) = (unsafe { rva::rd::<u32>(task + 0xD0) }).map(|id| id & 0x7FF) else {
        OBSERVATION_INCOMPLETE.store(true, Ordering::Release);
        return;
    };
    let scripted_anim = if task_type == rva::TASK_ID_SCRIPTED_ANIM {
        match unsafe { rva::rd::<u32>(task + 0x70).zip(rva::rd::<u32>(task + 0x74)) } {
            Some((dict_hash, clip_hash)) if dict_hash != 0 && clip_hash != 0 => {
                Some((dict_hash, clip_hash))
            }
            _ => {
                OBSERVATION_INCOMPLETE.store(true, Ordering::Release);
                None
            }
        }
    } else {
        None
    };
    if OBSERVATION_TARGET.load(Ordering::Acquire) != target
        || OBSERVATION_HANDLE.load(Ordering::Acquire) != handle
    {
        return;
    }
    let Ok(mut observations) = TASK_OBSERVATIONS.try_lock() else {
        OBSERVATION_INCOMPLETE.store(true, Ordering::Release);
        return;
    };
    if observations.ped != target
        || observations.handle != handle
        || OBSERVATION_TARGET.load(Ordering::Acquire) != target
        || OBSERVATION_HANDLE.load(Ordering::Acquire) != handle
    {
        return;
    }
    observations.record_task_type(task_type);
    if let Some((dict_hash, clip_hash)) = scripted_anim {
        observations.record_scripted_anim(dict_hash, clip_hash);
    }
}

/// Called from `crClipDict::FindClip(dictHash, clipHash, loadIfMissing)` (`0x141396220`) on any
/// thread. Fast path when no capture target is selected is a single atomic load. Recorded pairs
/// are global (the engine does not pass a ped), so `capture_locked` logs the raw pairs and
/// resolves the target's own active clip via `IS_ENTITY_PLAYING_ANIM` and `[fwAnimDirector+0x4C0]`.
pub(crate) fn observe_clip_lookup(dict_hash: u32, clip_hash: u32) -> bool {
    if OBSERVATION_TARGET.load(Ordering::Acquire) == 0
        || CAPTURE_IN_PROGRESS.load(Ordering::Acquire)
    {
        return false;
    }
    if dict_hash == 0 || clip_hash == 0 {
        return true;
    }
    let Ok(mut clip_lookups) = CLIP_LOOKUP_OBSERVATIONS.try_lock() else {
        CLIP_LOOKUP_DROPPED.fetch_add(1, Ordering::Relaxed);
        return true;
    };
    if OBSERVATION_TARGET.load(Ordering::Acquire) == 0 {
        return false;
    }
    clip_lookups.record(dict_hash, clip_hash);
    true
}

/// Called from `fwAnimDirector::PlayClip` (`0x1404A4FAB0`) on any thread. Tagged with the
/// `fwAnimDirector*` so `capture_locked` can select only the target's own playback hashes.
pub(crate) fn observe_play_clip(anim_dir: usize, dict_hash: u32, clip_hash: u32) {
    if OBSERVATION_TARGET.load(Ordering::Acquire) == 0
        || CAPTURE_IN_PROGRESS.load(Ordering::Acquire)
    {
        return;
    }
    // r8d/r9d are internal clip-request ids in normal play (`0x100`/`0x140`); only
    // 32-bit name hashes are worth observing here.
    if dict_hash < 0x1000 || clip_hash < 0x1000 || !rva::is_valid_ptr(anim_dir) {
        return;
    }
    let Ok(mut play_clips) = PLAY_CLIP_OBSERVATIONS.try_lock() else {
        PLAY_CLIP_DROPPED.fetch_add(1, Ordering::Relaxed);
        return;
    };
    if OBSERVATION_TARGET.load(Ordering::Acquire) == 0 {
        return;
    }
    play_clips.record(anim_dir, dict_hash, clip_hash);
}

/// `PlayClip` installs the `crClip*` resolved by `crClipDict::FindClip` at
/// `[component + 0x4F8]` (`0x1404A4FCD9`). Its r8d/r9d arguments are internal request ids,
/// so this pointer is the reliable bridge back to real `(dictHash, clipHash)` name hashes
/// through the startup-wide `CLIP_PTR_MAP`.
pub(crate) fn observe_play_clip_ptr(clip_ptr: usize) {
    if OBSERVATION_TARGET.load(Ordering::Acquire) == 0
        || CAPTURE_IN_PROGRESS.load(Ordering::Acquire)
    {
        return;
    }
    if clip_ptr == 0 || !rva::is_valid_ptr(clip_ptr) {
        return;
    }
    sample_clip_ptr(clip_ptr);
}

/// Called from `fwAnimDirector::IsPlayingAnim` (`0x1404A503F0`) on any thread. Records the
/// engine-resolved `fwAnimDirector*` together with its owner ped and active clip so
/// `capture_locked` can identify the target's current clip hashes without depending on the
/// `EntityRef16` lookup path or on `FindClip` firing during the capture window.
pub(crate) fn observe_anim_core(anim_dir: usize, dict_hash: u32, clip_hash: u32) {
    if OBSERVATION_TARGET.load(Ordering::Acquire) == 0
        && !CAPTURE_IN_PROGRESS.load(Ordering::Acquire)
    {
        return;
    }
    if !rva::is_valid_ptr(anim_dir) {
        return;
    }
    let owner = unsafe { rva::rd::<usize>(anim_dir) }.unwrap_or(0);
    let current_clip_ptr = unsafe { rva::rd::<usize>(anim_dir + 0x4C0) }.unwrap_or(0);
    // Disassembly: `[anim_dir + 0x1E0/+0x1E4]` are internal clip-request ids (`0x100`/`0x140`),
    // not name hashes. The real `(dictHash, clipHash)` reaching this predicate are its own
    // query arguments, so record those when the engine calls it. Our own candidate queries
    // during a capture (`CAPTURE_IN_PROGRESS`) must not masquerade as engine observations.
    let our_query = CAPTURE_IN_PROGRESS.load(Ordering::Acquire);
    let play_dict_hash = if our_query { 0 } else { dict_hash };
    let play_clip_hash = if our_query { 0 } else { clip_hash };
    let Ok(mut anim_dirs) = ANIM_DIR_OBSERVATIONS.try_lock() else {
        ANIM_DIR_DROPPED.fetch_add(1, Ordering::Relaxed);
        return;
    };
    anim_dirs.record(AnimDirSample {
        anim_dir,
        owner,
        dict_hash,
        clip_hash,
        current_clip_ptr,
        play_dict_hash,
        play_clip_hash,
    });
}

/// Called from `fwAnimDirector::UpdateSecondaryMotion` (`0x1404EECDC0`) on every animated actor.
/// Records the engine-owned director keyed by `[anim_dir + 0x00]`, so `capture_locked` can find
/// the target's active clip and playback hashes even when `EntityRef16` lookups fail.
pub(crate) fn observe_motion_director(anim_dir: usize) {
    if OBSERVATION_TARGET.load(Ordering::Acquire) == 0
        && !CAPTURE_IN_PROGRESS.load(Ordering::Acquire)
    {
        return;
    }
    if !rva::is_valid_ptr(anim_dir) {
        return;
    }
    let owner = unsafe { rva::rd::<usize>(anim_dir) }.unwrap_or(0);
    if !rva::is_valid_ptr(owner) {
        return;
    }
    // Once the observation target is known, only keep that ped's director so the
    // fixed-size cache never overflows on unrelated NPCs and samples_dropped stays 0.
    let target = OBSERVATION_TARGET.load(Ordering::Acquire);
    if target != 0 && owner != target {
        return;
    }
    // `+0x1E0/+0x1E4` are internal clip-request ids (`0x100`/`0x140`); only keep a pair
    // when both look like real 32-bit name hashes.
    let raw_dict =
        unsafe { rva::rd::<u32>(anim_dir + rva::ANIM_DIR_PLAY_DICT_HASH_OFF) }.unwrap_or(0);
    let raw_clip =
        unsafe { rva::rd::<u32>(anim_dir + rva::ANIM_DIR_PLAY_CLIP_HASH_OFF) }.unwrap_or(0);
    let (play_dict_hash, play_clip_hash) = if raw_dict >= 0x1000 && raw_clip >= 0x1000 {
        (raw_dict, raw_clip)
    } else {
        (0, 0)
    };
    let sample = MotionDirectorSample {
        owner,
        anim_dir,
        current_clip_ptr: unsafe { rva::rd::<usize>(anim_dir + rva::ANIM_DIR_CURRENT_CLIP_OFF) }
            .unwrap_or(0),
        play_dict_hash,
        play_clip_hash,
    };
    match MOTION_DIRECTOR_MAP.try_lock() {
        Ok(mut directors) => directors.record(sample),
        Err(_) => {
            MOTION_DIRECTOR_DROPPED.fetch_add(1, Ordering::Relaxed);
        }
    }
}

fn motion_director_for(ped: usize) -> Option<(MotionDirectorSample, bool)> {
    match MOTION_DIRECTOR_MAP.lock() {
        Ok(directors) => directors
            .for_owner(ped)
            .map(|sample| (sample, directors.overflow)),
        Err(poisoned) => {
            let directors = poisoned.into_inner();
            directors
                .for_owner(ped)
                .map(|sample| (sample, directors.overflow || true))
        }
    }
}

pub(crate) fn record_clip_ptr(clip_ptr: usize, dict_hash: u32, clip_hash: u32) {
    if !enabled() {
        return;
    }
    if let Ok(mut ptr_map) = CLIP_PTR_MAP.try_lock() {
        ptr_map.record(clip_ptr, dict_hash, clip_hash);
    }
}

fn clip_lookups_for() -> (Vec<(u32, u32)>, bool, usize) {
    let (pairs, overflow) = match CLIP_LOOKUP_OBSERVATIONS.lock() {
        Ok(clip_lookups) => clip_lookups.snapshot(),
        Err(poisoned) => {
            tracing::error!("intimacy[capture]: clip lookup mutex poisoned during capture");
            poisoned.into_inner().snapshot()
        }
    };
    (pairs, overflow, CLIP_LOOKUP_DROPPED.load(Ordering::Acquire))
}

fn task_observations_for(target: InteractionTarget) -> Option<TaskObservations> {
    let observations = match TASK_OBSERVATIONS.lock() {
        Ok(observations) => observations,
        Err(_) => {
            tracing::error!("intimacy[capture]: task observation mutex poisoned during capture");
            return None;
        }
    };
    (observations.ped == target.ped && observations.handle == target.handle)
        .then_some(*observations)
}

pub(crate) fn enabled() -> bool {
    DEBUG_ENABLED.load(Ordering::Acquire)
}

pub(crate) fn set_enabled(on: bool) {
    DEBUG_ENABLED.store(on, Ordering::Release);
    if !on {
        set_observation_target(None);
    }
    tracing::info!("intimacy[capture]: debug person capture enabled={on}");
}

pub(crate) fn tick_frame(enabled: bool, now: u64) {
    let enabled = enabled && self::enabled();
    let (target, cancelled) = {
        let Ok(mut state) = STATE.lock() else {
            tracing::error!("intimacy[capture]: state mutex poisoned");
            return;
        };
        state.enabled = enabled;
        let cancelled = if !enabled {
            state.target = None;
            state
                .pending
                .take()
                .map(|_| "Capture cancelled: target lost.")
        } else if state
            .pending
            .is_some_and(|p| now.saturating_sub(p.queued_ms) > 1_000)
        {
            state.pending = None;
            Some("Capture timed out. Please try again.")
        } else {
            None
        };
        let target = state
            .target
            .filter(|_| enabled && now.saturating_sub(state.target_ms) <= 500);
        WORK.store(enabled || state.pending.is_some(), Ordering::Release);
        (target, cancelled)
    };
    set_observation_target(target);
    if let Some(target) = target {
        if let Some(clip_ptr) = unsafe { rva::current_anim_clip_ptr_locked(target.ped) } {
            sample_clip_ptr(clip_ptr);
        }
    }
    if let Some(reason) = cancelled {
        append_capture_log(&format!("Capture cancelled: {reason}\n"));
        crate::people::undress::request_toast("PERSON CAPTURE", reason, 3.0);
    }
    if let Err(status) = vise_bridge::set_managed_prompt(
        ManagedPrompt::CapturePerson,
        target.map(|_| "Capture Person Resources"),
    ) {
        tracing::error!("intimacy[capture]: could not update VISE prompt status={status}");
        return;
    }
}

pub(crate) fn on_prompt_pressed(now: u64) {
    if !enabled() || !vise_bridge::take_managed_prompt(ManagedPrompt::CapturePerson) {
        return;
    }
    let Ok(mut state) = STATE.lock() else {
        tracing::error!("intimacy[capture]: cannot queue capture: state mutex poisoned");
        return;
    };
    if state.enabled && now.saturating_sub(state.target_ms) <= 500 {
        if let Some(target) = state.target {
            if state.pending.is_none() {
                state.pending = Some(PendingCapture {
                    target,
                    queued_ms: now,
                });
                WORK.store(true, Ordering::Release);
                return;
            }
        }
    }
    drop(state);
    append_capture_log("Capture cancelled: target unavailable or capture already pending.\n");
    crate::people::undress::request_toast("PERSON CAPTURE", "Capture cancelled: target lost.", 3.0);
}

pub(crate) fn has_script_work() -> bool {
    WORK.load(Ordering::Acquire)
}

/// Called on the existing script-thread pump under the native lock, never from a VISE UI call.
pub(crate) unsafe fn pump_script_thread_locked(now: u64) {
    let (enabled, pending, scan) = {
        let Ok(mut state) = STATE.try_lock() else {
            return;
        };
        let pending = state.pending.take();
        let scan = pending.is_some() || now.saturating_sub(state.target_ms) >= 100;
        (state.enabled, pending, scan)
    };
    if !enabled {
        return;
    }
    if !scan {
        return;
    }
    let target = unsafe { crate::interaction::target::resolve_native_target_locked() };
    let enabled = if let Ok(mut state) = STATE.lock() {
        if state.enabled {
            state.target = target;
            state.target_ms = now;
        }
        state.enabled
    } else {
        tracing::error!("intimacy[capture]: state mutex poisoned while resolving target");
        false
    };
    if let Some(pending) = pending {
        let expected = pending.target;
        if !enabled || !target_is_current(target, expected) {
            append_capture_log(
                "Capture cancelled: target changed or disappeared before capture.\n",
            );
            crate::people::undress::request_toast(
                "PERSON CAPTURE",
                "Capture cancelled: target lost.",
                3.0,
            );
        } else {
            unsafe { capture_locked(expected) };
        }
    }
}

struct CaptureGuard;
impl CaptureGuard {
    fn new() -> Self {
        CAPTURE_IN_PROGRESS.store(true, Ordering::Release);
        Self
    }
}
impl Drop for CaptureGuard {
    fn drop(&mut self) {
        CAPTURE_IN_PROGRESS.store(false, Ordering::Release);
    }
}

/// Tiered FindClip candidates. `IS_ENTITY_PLAYING_ANIM` confirmation is strict: a valid dance
/// clip that is not installed on the target's director at the exact capture instant gets
/// `confirmed=0` and never reaches `active_anim` (this is how `0x66b95c0b/0x53e5c9fa` was
/// initially missed). To avoid losing those, keep pairs whose dictionary already belongs to a
/// known dance move, as long as the clip is not a high-frequency generic engine clip and the
/// pair was not already confirmed. Returns the candidates plus the noise-filtered clip count.
fn findclip_candidates(
    clip_lookups: &[(u32, u32)],
    candidates: &[AnimCandidate],
    active: &[((u32, u32), &'static str)],
) -> (Vec<(u32, u32)>, usize) {
    let dance_dicts: HashSet<u32> = candidates
        .iter()
        .map(|candidate| candidate.dict_hash)
        .collect();
    let mut clip_freq: HashMap<u32, usize> = HashMap::new();
    for &(_, clip) in clip_lookups {
        *clip_freq.entry(clip).or_insert(0) += 1;
    }
    let generic_clips: HashSet<u32> = clip_freq
        .iter()
        .filter(|&(_, &count)| count >= GENERIC_CLIP_MIN_COUNT)
        .map(|(&clip, _)| clip)
        .collect();
    let noise_filtered = generic_clips.len();
    let mut out = Vec::new();
    for &pair in clip_lookups {
        if dance_dicts.contains(&pair.0)
            && !generic_clips.contains(&pair.1)
            && !active.iter().any(|(p, _)| *p == pair)
            && !out.contains(&pair)
        {
            out.push(pair);
        }
    }
    (out, noise_filtered)
}

unsafe fn capture_locked(target: InteractionTarget) {
    let _capture_guard = CaptureGuard::new();
    let ped = target.ped;
    let position =
        rva::entity_world_pos(ped).filter(|p| [p.x, p.y, p.z].iter().all(|v| v.is_finite()));
    let yaw = unsafe {
        rva::rd::<f32>(ped + ENT_RIGHT_OFF + 4)
            .zip(rva::rd::<f32>(ped + ENT_FWD_OFF + 4))
            .filter(|(right, forward)| {
                right.is_finite() && forward.is_finite() && (*right != 0.0 || *forward != 0.0)
            })
            .map(|(right, forward)| right.atan2(forward))
            .filter(|v| v.is_finite())
    };
    let model = rva::ped_model_key64(ped);
    let (pieces, pieces_complete) = crate::people::undress::read_worn_pieces(ped);
    let candidates: Vec<_> = crate::interaction::escort::capture_dance_candidates()
        .chain(crate::interaction::strip_club::capture_dance_candidates())
        .collect();
    let primary_scripted_anims = unsafe { rva::active_scripted_anim_hashes_locked(ped) };
    let task_observations = task_observations_for(target);
    let (clip_lookups, clip_overflow, clip_dropped) = clip_lookups_for();
    let mut active_anims: Vec<((u32, u32), &'static str)> = Vec::new();
    let mut push_active = |pair: (u32, u32), source: &'static str| {
        // Low-bit director bookkeeping values such as (0x100, 0x140) are slot/index
        // placeholders, not clip/dictionary name hashes; ignore them so they never
        // pollute active_anim or candidate confirmation.
        if pair.0 >= 0x1000 && pair.1 >= 0x1000 && !active_anims.iter().any(|(p, _)| *p == pair) {
            active_anims.push((pair, source));
        }
    };
    for pair in primary_scripted_anims.clone().unwrap_or_default() {
        push_active(pair, "primary_scripted_task");
    }
    if let Some(observations) = task_observations {
        for pair in &observations.scripted_anims[..observations.scripted_anim_count] {
            push_active(*pair, "observed_scripted_task");
        }
    }
    let mut matched = Vec::new();
    let mut anim_query_failed = false;
    for candidate in candidates
        .iter()
        .copied()
        .filter(|candidate| candidate.clip_hash != 0)
    {
        match unsafe {
            rva::is_entity_playing_anim_locked(ped, candidate.dict_hash, candidate.clip_hash)
        } {
            Some(true) => {
                matched.push(candidate);
                push_active(
                    (candidate.dict_hash, candidate.clip_hash),
                    "known_dance_candidate",
                );
            }
            Some(false) => {}
            None => anim_query_failed = true,
        }
    }
    // `crClipDict::FindClip` is global across all peds. Verify each observed pair against the
    // target ped's own anim director before logging, so unrelated ambient clips never pollute
    // the capture; any `(dictHash, clipHash)` pair the target is actually playing is kept,
    // regardless of which task type (0x97, AnimScene 0x2e, scenario, ...) started it.
    let mut clip_query_failed = false;
    let mut clip_confirmed = 0usize;
    for pair in &clip_lookups {
        match unsafe { rva::is_entity_playing_anim_locked(ped, pair.0, pair.1) } {
            Some(true) => {
                clip_confirmed += 1;
                push_active(*pair, "clip_lookup");
            }
            Some(false) => {}
            None => clip_query_failed = true,
        }
    }
    // Independent path: read the target's `[fwAnimDirector + 0x4C0]` current `crClip*` and match
    // it against the `(crClip* -> (dictHash, clipHash))` map built by our FindClip detour. This
    // does not depend on `IS_ENTITY_PLAYING_ANIM`'s task flag or on a fresh FindClip call.
    // Per-frame `fwAnimDirector::UpdateSecondaryMotion` snapshot keyed by `[anim_dir + 0x00]`;
    // covers peds whose `EntityRef16` -> `0x05C30A10` director lookup returns null.
    let motion_director = motion_director_for(ped);
    let motion_sample = motion_director.map(|(sample, _)| sample);
    let motion_overflow = motion_director.is_some_and(|(_, overflow)| overflow);
    let motion_dropped = MOTION_DIRECTOR_DROPPED.load(Ordering::Acquire);
    if let Some(ptr) = motion_sample
        .map(|sample| sample.current_clip_ptr)
        .filter(|&ptr| ptr != 0)
    {
        sample_clip_ptr(ptr);
    }
    let current_clip_ptr = unsafe { rva::current_anim_clip_ptr_locked(ped) }.or_else(|| {
        motion_sample
            .map(|sample| sample.current_clip_ptr)
            .filter(|&ptr| ptr != 0)
    });
    if let Some(ptr) = current_clip_ptr {
        sample_clip_ptr(ptr);
    }
    // The per-target `is_entity_playing_anim_locked` queries above ran through
    // `0x1404A503F0`, so its observation buffer now contains the target's own
    // `fwAnimDirector*` (identified by `[anim_dir + 0x00] == ped`). Read both the
    // `[+0x1E0/+0x1E4]` playback hashes and `[+0x4C0]` active clip pointer, then resolve
    // the clip pointer through the startup-wide `crClip* -> (dict, clip)` map.
    let (anim_core_samples, anim_core_overflow) = match ANIM_DIR_OBSERVATIONS.lock() {
        Ok(observations) => {
            let samples: Vec<AnimDirSample> = observations
                .entries
                .iter()
                .copied()
                .filter(|sample| sample.owner == ped)
                .collect();
            (samples, observations.overflow)
        }
        Err(_) => (Vec::new(), true),
    };
    let anim_core_dropped = ANIM_DIR_DROPPED.load(Ordering::Acquire);
    let mut anim_core_pairs: Vec<(u32, u32)> = Vec::new();
    let mut anim_core_dir = None;
    let mut anim_core_clip_ptr = None;
    for sample in &anim_core_samples {
        if anim_core_dir.is_none() {
            anim_core_dir = Some(sample.anim_dir);
        }
        if sample.current_clip_ptr != 0 {
            if anim_core_clip_ptr.is_none() {
                anim_core_clip_ptr = Some(sample.current_clip_ptr);
            }
            sample_clip_ptr(sample.current_clip_ptr);
        }
        if sample.play_dict_hash != 0 && sample.play_clip_hash != 0 {
            let pair = (sample.play_dict_hash, sample.play_clip_hash);
            if !anim_core_pairs.contains(&pair) {
                anim_core_pairs.push(pair);
                push_active(pair, "anim_core_play_hashes");
            }
        }
    }
    let anim_core_clip_pairs = match CLIP_PTR_MAP.lock() {
        Ok(ptr_map) => ptr_map.resolve(
            &anim_core_samples
                .iter()
                .map(|sample| sample.current_clip_ptr)
                .filter(|&ptr| ptr != 0)
                .collect::<Vec<_>>(),
        ),
        Err(_) => Vec::new(),
    };
    for pair in &anim_core_clip_pairs {
        push_active(*pair, "anim_core_current_clip");
    }
    let sampled_ptrs: Vec<usize> = match SAMPLED_CLIP_PTRS.lock() {
        Ok(sampled) => sampled.clone(),
        Err(_) => current_clip_ptr.into_iter().collect(),
    };
    let director_pairs = match CLIP_PTR_MAP.lock() {
        Ok(ptr_map) => ptr_map.resolve(&sampled_ptrs),
        Err(_) => Vec::new(),
    };
    for pair in &director_pairs {
        push_active(*pair, "anim_director_clip");
    }
    // Direct playback hashes from `[fwAnimDirector + 0x1E0/+0x1E4]`, plus per-target
    // `fwAnimDirector::PlayClip` observations. These cover clips loaded before the capture
    // window, which `FindClip` never sees again.
    let target_anim_dir = motion_sample
        .map(|sample| sample.anim_dir)
        .or_else(|| unsafe { rva::anim_dir_for_ped_locked(ped) })
        .or(anim_core_dir);
    let director_play_hashes = unsafe { rva::current_anim_play_hashes_locked(ped) }.or_else(|| {
        motion_sample.and_then(|sample| {
            (sample.play_dict_hash != 0 && sample.play_clip_hash != 0)
                .then_some((sample.play_dict_hash, sample.play_clip_hash))
        })
    });
    let play_clip_pairs = match (target_anim_dir, PLAY_CLIP_OBSERVATIONS.lock()) {
        (Some(dir), Ok(play_clips)) => {
            let mut pairs = play_clips.for_anim_dir(dir, ped);
            if let Some(hash_pair) = director_play_hashes {
                if !pairs.contains(&hash_pair) {
                    pairs.push(hash_pair);
                }
            }
            pairs
        }
        _ => director_play_hashes.into_iter().collect(),
    };
    let play_clip_overflow = PLAY_CLIP_OBSERVATIONS
        .lock()
        .map(|observations| observations.overflow)
        .unwrap_or(true);
    let play_clip_dropped = PLAY_CLIP_DROPPED.load(Ordering::Acquire);
    for pair in &play_clip_pairs {
        push_active(*pair, "play_clip");
    }
    let anim_dir_mem_words: Vec<u32> = target_anim_dir
        .and_then(|dir| {
            (0..16usize)
                .map(|i| unsafe { rva::rd::<u32>(dir + 0x1D0 + i * 4) })
                .collect::<Option<Vec<u32>>>()
        })
        .unwrap_or_default();
    let effective_clip_ptr = current_clip_ptr.or(anim_core_clip_ptr);
    let clip_mem_words: Vec<u32> = effective_clip_ptr
        .and_then(|ptr| {
            (0..16usize)
                .map(|i| unsafe { rva::rd::<u32>(ptr + i * 4) })
                .collect::<Option<Vec<u32>>>()
        })
        .unwrap_or_default();
    if !rva::is_ped_live(ped) || rva::entity_handle(ped) != Some(target.handle) {
        append_capture_log("Capture cancelled: target became invalid during capture.\n");
        crate::people::undress::request_toast(
            "PERSON CAPTURE",
            "Capture cancelled: target lost.",
            3.0,
        );
        return;
    }
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let position = position
        .map(|p| format!("[{}, {}, {}]", p.x, p.y, p.z))
        .unwrap_or_default();
    let yaw = yaw.map(|v| v.to_string()).unwrap_or_default();
    let model = model.map(|v| format!("{v:#018x}")).unwrap_or_default();
    let pieces_status = if pieces_complete {
        "complete"
    } else {
        "incomplete"
    };
    let mut entry = String::new();
    let _ = writeln!(
        entry,
        "id={id} begin position={position} yaw_rad={yaw} model_key={model}"
    );
    let _ = writeln!(
        entry,
        "id={id} pieces_status={pieces_status} count={}",
        pieces.len()
    );
    for piece in &pieces {
        let _ = writeln!(entry, "id={id} {}", format_piece(piece));
    }
    let status = animation_status(matched.len(), anim_query_failed);
    let _ = writeln!(
        entry,
        "id={id} animation_status={status} scope=known_dance_candidates"
    );
    for anim in &matched {
        let _ = writeln!(
            entry,
            "id={id} dict=\"{}\" clip=\"{}\" dict_hash={:#010x} clip_hash={:#010x}",
            anim.dict.unwrap_or(""),
            anim.clip.unwrap_or(""),
            anim.dict_hash,
            anim.clip_hash
        );
    }
    if matched.is_empty() {
        let _ = writeln!(entry, "id={id} dict= clip= dict_hash= clip_hash=");
    }
    let observations_incomplete = OBSERVATION_INCOMPLETE.load(Ordering::Acquire);
    let task_types_status = match task_observations {
        None => "incomplete",
        Some(observations) if observations.task_types_overflow || observations_incomplete => {
            "incomplete"
        }
        Some(observations) if observations.task_type_count == 0 => "none",
        Some(_) => "captured",
    };
    let task_type_count = task_observations.map_or(0, |observations| observations.task_type_count);
    let _ = writeln!(
        entry,
        "id={id} observed_task_types_status={task_types_status} scope=aiTaskTree::UpdateTask count={task_type_count} overflow={} samples_dropped={observations_incomplete}",
        task_observations.is_some_and(|observations| observations.task_types_overflow)
    );
    if let Some(observations) = task_observations {
        for task_type in &observations.task_types[..observations.task_type_count] {
            let _ = writeln!(entry, "id={id} observed_task_type={task_type:#05x}");
        }
    }
    let clip_lookup_incomplete = clip_overflow || clip_dropped > 0 || clip_query_failed;
    let clip_lookup_status = if clip_lookup_incomplete {
        "incomplete"
    } else if clip_lookups.is_empty() {
        "none"
    } else {
        "captured"
    };
    let _ = writeln!(
        entry,
        "id={id} clip_lookup_status={clip_lookup_status} scope=crClipDict::FindClip count={} confirmed={clip_confirmed} director={} overflow={clip_overflow} samples_dropped={clip_dropped}",
        clip_lookups.len(),
        director_pairs.len()
    );
    for (dict_hash, clip_hash) in &clip_lookups {
        let _ = writeln!(
            entry,
            "id={id} observed_clip_hash dict_hash={dict_hash:#010x} clip_hash={clip_hash:#010x}"
        );
    }
    let play_clip_incomplete = play_clip_overflow || play_clip_dropped > 0;
    let play_clip_status = if play_clip_incomplete {
        "incomplete"
    } else if play_clip_pairs.is_empty() {
        "none"
    } else {
        "captured"
    };
    let _ = writeln!(
        entry,
        "id={id} play_clip_status={play_clip_status} scope=fwAnimDirector::PlayClip count={} overflow={play_clip_overflow} samples_dropped={play_clip_dropped}",
        play_clip_pairs.len()
    );
    for (dict_hash, clip_hash) in &play_clip_pairs {
        let _ = writeln!(
            entry,
            "id={id} observed_play_clip_hash dict_hash={dict_hash:#010x} clip_hash={clip_hash:#010x}"
        );
    }
    let anim_core_incomplete = anim_core_overflow || anim_core_dropped > 0;
    let anim_core_status = if anim_core_incomplete {
        "incomplete"
    } else if anim_core_samples.is_empty() {
        "none"
    } else {
        "captured"
    };
    let _ = writeln!(
        entry,
        "id={id} anim_core_status={anim_core_status} scope=fwAnimDirector::IsPlayingAnim count={} overflow={anim_core_overflow} samples_dropped={anim_core_dropped}",
        anim_core_samples.len()
    );
    for sample in &anim_core_samples {
        let _ = writeln!(
            entry,
            "id={id} observed_anim_dir anim_dir={:#018x} owner={:#018x} clip_ptr={} play_dict_hash={} play_clip_hash={} queried_dict_hash={:#010x} queried_clip_hash={:#010x}",
            sample.anim_dir,
            sample.owner,
            if sample.current_clip_ptr != 0 {
                format!("{:#018x}", sample.current_clip_ptr)
            } else {
                String::new()
            },
            if sample.play_dict_hash != 0 {
                format!("{:#010x}", sample.play_dict_hash)
            } else {
                String::new()
            },
            if sample.play_clip_hash != 0 {
                format!("{:#010x}", sample.play_clip_hash)
            } else {
                String::new()
            },
            sample.dict_hash,
            sample.clip_hash
        );
    }
    for (dict_hash, clip_hash) in &anim_core_clip_pairs {
        let _ = writeln!(
            entry,
            "id={id} observed_anim_core_clip_hash dict_hash={dict_hash:#010x} clip_hash={clip_hash:#010x}"
        );
    }
    let motion_dir_status = if motion_overflow || motion_dropped > 0 {
        "incomplete"
    } else if motion_sample.is_none() {
        "none"
    } else {
        "captured"
    };
    let _ = writeln!(
        entry,
        "id={id} motion_dir_status={motion_dir_status} scope=fwAnimDirector::UpdateSecondaryMotion count={} overflow={motion_overflow} samples_dropped={motion_dropped}",
        motion_sample.is_some() as usize
    );
    if let Some(sample) = motion_sample {
        let _ = writeln!(
            entry,
            "id={id} observed_motion_dir anim_dir={:#018x} owner={:#018x} clip_ptr={} play_dict_hash={} play_clip_hash={}",
            sample.anim_dir,
            sample.owner,
            if sample.current_clip_ptr != 0 {
                format!("{:#018x}", sample.current_clip_ptr)
            } else {
                String::new()
            },
            if sample.play_dict_hash != 0 {
                format!("{:#010x}", sample.play_dict_hash)
            } else {
                String::new()
            },
            if sample.play_clip_hash != 0 {
                format!("{:#010x}", sample.play_clip_hash)
            } else {
                String::new()
            }
        );
    }
    let _ = writeln!(
        entry,
        "id={id} anim_director_ptr={} anim_director_play_hashes={}",
        target_anim_dir
            .map(|p| format!("{p:#018x}"))
            .unwrap_or_default(),
        director_play_hashes
            .map(|(d, c)| format!("dict_hash={d:#010x} clip_hash={c:#010x}"))
            .unwrap_or_default()
    );
    if !anim_dir_mem_words.is_empty() {
        let words: Vec<String> = anim_dir_mem_words
            .iter()
            .map(|w| format!("{w:#010x}"))
            .collect();
        let _ = writeln!(entry, "id={id} anim_director_play_mem={}", words.join(","));
    }
    let _ = writeln!(
        entry,
        "id={id} anim_director_clip_ptr={}",
        effective_clip_ptr
            .map(|p| format!("{p:#018x}"))
            .unwrap_or_default()
    );
    if !clip_mem_words.is_empty() {
        let words: Vec<String> = clip_mem_words
            .iter()
            .map(|w| format!("{w:#010x}"))
            .collect();
        let _ = writeln!(entry, "id={id} anim_director_clip_mem={}", words.join(","));
    }
    let active_anim_incomplete = primary_scripted_anims.is_none()
        || task_observations.is_none()
        || task_observations.is_some_and(|observations| observations.scripted_anims_overflow)
        || observations_incomplete
        || clip_lookup_incomplete
        || play_clip_incomplete
        || anim_core_incomplete
        || motion_overflow
        || motion_dropped > 0;
    let active_anim_status = if active_anim_incomplete {
        "incomplete"
    } else if active_anims.is_empty() {
        "none"
    } else {
        "captured"
    };
    let _ = writeln!(
        entry,
        "id={id} active_animation_status={active_anim_status} scope=primary_and_observed_scripted_animation_tasks_and_clip_lookups count={}",
        active_anims.len()
    );
    for ((dict_hash, clip_hash), source) in &active_anims {
        let candidate = candidates.iter().find(|candidate| {
            candidate.dict_hash == *dict_hash && candidate.clip_hash == *clip_hash
        });
        let _ = writeln!(
            entry,
            "id={id} active_anim dict=\"{}\" clip=\"{}\" dict_hash={dict_hash:#010x} clip_hash={clip_hash:#010x} source={source}",
            candidate.and_then(|candidate| candidate.dict).unwrap_or(""),
            candidate.and_then(|candidate| candidate.clip).unwrap_or("")
        );
    }
    let (candidate_anims, noise_filtered) =
        findclip_candidates(&clip_lookups, &candidates, &active_anims);
    let _ = writeln!(
        entry,
        "id={id} findclip_candidate_status=captured scope=crClipDict::FindClip count={} noise_filtered={noise_filtered}",
        candidate_anims.len()
    );
    for (dict_hash, clip_hash) in &candidate_anims {
        let _ = writeln!(
            entry,
            "id={id} candidate_anim dict_hash={dict_hash:#010x} clip_hash={clip_hash:#010x} source=findclip_candidate confirmed=0"
        );
    }
    let _ = writeln!(entry, "id={id} end\n");
    append_capture_log(&entry);
    let partial = position.is_empty()
        || yaw.is_empty()
        || model.is_empty()
        || !pieces_complete
        || anim_query_failed
        || primary_scripted_anims.is_none()
        || task_observations.is_none()
        || observations_incomplete
        || clip_lookup_incomplete
        || matched.is_empty();
    crate::people::undress::request_toast(
        "PERSON CAPTURE",
        if partial {
            "Person recorded; some fields unavailable."
        } else {
            "Person resources recorded to log."
        },
        3.0,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_capture_is_off_by_default() {
        assert!(!enabled());
        set_enabled(true);
        assert!(enabled());
        set_enabled(false);
        assert!(!enabled());
    }

    #[test]
    fn target_switch_or_handle_reuse_cannot_capture_wrong_person() {
        let target = InteractionTarget {
            ped: 0x1234,
            handle: 7,
        };
        assert!(target_is_current(Some(target), target));
        assert!(!target_is_current(None, target));
        assert!(!target_is_current(
            Some(InteractionTarget {
                ped: 0x1234,
                handle: 8
            }),
            target
        ));
        assert!(!target_is_current(
            Some(InteractionTarget {
                ped: 0x5678,
                handle: 7
            }),
            target
        ));
    }

    #[test]
    fn no_known_match_does_not_claim_there_is_no_animation() {
        assert_eq!(animation_status(0, false), "no_known_match");
        assert_eq!(animation_status(1, false), "matched");
        assert_eq!(animation_status(1, true), "incomplete");
    }

    #[test]
    fn outfit_log_uses_reusable_piece_format() {
        let piece = crate::people::undress::Piece {
            item: 1,
            variant: 2,
            slot: 3,
        };
        assert_eq!(
            format_piece(&piece),
            "Piece { item: 0x00000001, variant: 0x00000002, slot: 0x00000003 }"
        );
    }

    #[test]
    fn task_observations_deduplicate_types_and_scripted_animation_hashes() {
        let mut observations = TaskObservations::new(0x1234, 7);
        observations.record_task_type(0x97);
        observations.record_task_type(0x97);
        observations.record_scripted_anim(0x1111, 0x2222);
        observations.record_scripted_anim(0x1111, 0x2222);
        assert_eq!(observations.task_type_count, 1);
        assert_eq!(observations.task_types[0], 0x97);
        assert_eq!(observations.scripted_anim_count, 1);
        assert_eq!(observations.scripted_anims[0], (0x1111, 0x2222));
    }

    #[test]
    fn clip_lookup_observations_deduplicate_zero_pairs_and_overflow() {
        let mut observations = ClipLookupObservations::new();
        observations.record(0, 0);
        observations.record(0xABCD_1234, 0x5566_7788);
        observations.record(0xABCD_1234, 0x5566_7788);
        let (pairs, overflow) = observations.snapshot();
        assert_eq!(pairs, vec![(0xABCD_1234, 0x5566_7788)]);
        assert!(!overflow);
        for i in 0..MAX_OBSERVED_CLIP_LOOKUPS {
            observations.record(0x1000 + i as u32, 0x2000);
        }
        let (pairs, overflow) = observations.snapshot();
        assert_eq!(pairs.len(), MAX_OBSERVED_CLIP_LOOKUPS);
        assert!(overflow);
        assert!(!pairs.contains(&(0xABCD_1234, 0x5566_7788)));
    }

    #[test]
    fn clip_ptr_map_resolves_active_director_pointer() {
        let mut map = ClipPtrMap::new();
        map.record(0xDEAD_BEEF, 0x1111_2222, 0x3333_4444);
        map.record(0xDEAD_BEEF, 0x9999_9999, 0x8888_8888);
        assert_eq!(map.entries.len(), 1);
        assert_eq!(
            map.resolve(&[0xCAFE, 0xDEAD_BEEF]),
            vec![(0x1111_2222, 0x3333_4444)]
        );
    }

    #[test]
    fn motion_director_map_tracks_latest_director_per_owner() {
        let mut map = MotionDirectorMap::new();
        map.record(MotionDirectorSample {
            owner: 0x1000,
            anim_dir: 0x2000,
            current_clip_ptr: 0x3000,
            play_dict_hash: 0x3DD6_1ED6,
            play_clip_hash: 0x7926_28C4,
        });
        map.record(MotionDirectorSample {
            owner: 0x1000,
            anim_dir: 0x2100,
            current_clip_ptr: 0x3100,
            play_dict_hash: 0x3DD6_1ED6,
            play_clip_hash: 0xD045_DEC3,
        });
        assert_eq!(map.samples.len(), 1);
        let sample = map.for_owner(0x1000).unwrap();
        assert_eq!(sample.anim_dir, 0x2100);
        assert_eq!(sample.current_clip_ptr, 0x3100);
        assert_eq!(sample.play_clip_hash, 0xD045_DEC3);
        assert!(map.for_owner(0x9999).is_none());
    }

    #[test]
    fn findclip_candidates_keep_dance_dict_and_drop_generic_clips() {
        let candidates = [AnimCandidate {
            dict: None,
            clip: None,
            dict_hash: 0x66B9_5C0B,
            clip_hash: 0x41C3_B50A,
        }];
        let lookups = vec![
            (0x66B9_5C0B, 0x53E5_C9FA),
            (0x66B9_5C0B, 0x44E2_1C90),
            (0x1111_2222, 0x44E2_1C90),
            (0x3333_4444, 0x44E2_1C90),
            (0xDEAD_BEEF, 0x1234_5678),
            (0x66B9_5C0B, 0x1111_1111),
        ];
        let active = vec![((0x66B9_5C0B, 0x1111_1111), "clip_lookup")];
        let (found, noise_filtered) = findclip_candidates(&lookups, &candidates, &active);
        assert_eq!(found, vec![(0x66B9_5C0B, 0x53E5_C9FA)]);
        assert_eq!(noise_filtered, 1);
    }

    #[test]
    fn findclip_candidates_ignore_unknown_dictionaries() {
        let candidates = [AnimCandidate {
            dict: None,
            clip: None,
            dict_hash: 0x3DD6_1ED6,
            clip_hash: 0x7926_28C4,
        }];
        let lookups = vec![(0x9999_8888, 0xAAAA_BBBB), (0x3DD6_1ED6, 0x7926_28C4)];
        let (found, noise_filtered) = findclip_candidates(&lookups, &candidates, &[]);
        assert_eq!(found, vec![(0x3DD6_1ED6, 0x7926_28C4)]);
        assert_eq!(noise_filtered, 0);
    }

    #[test]
    fn findclip_candidates_keep_dict_only_delights_anchor() {
        // Dictionary-only anchors (clip_hash = 0) are skipped by the ped anim query but still
        // whitelist unconfirmed FindClip pairs from that club.
        let dict = "scripted@businesses@strip_club@delights@big_stage";
        let candidates = [AnimCandidate {
            dict: Some(dict),
            clip: None,
            dict_hash: crate::util::math::joaat32(dict),
            clip_hash: 0,
        }];
        let lookups = vec![
            (candidates[0].dict_hash, 0x1234_5678),
            (0x9999_8888, 0xAAAA_BBBB),
        ];
        let (found, _) = findclip_candidates(&lookups, &candidates, &[]);
        assert_eq!(found, vec![(0xDD9C_7F84, 0x1234_5678)]);
    }
}
