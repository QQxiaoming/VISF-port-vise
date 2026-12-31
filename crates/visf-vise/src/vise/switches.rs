//! The "Mod Settings" screen's contents: every mod's live switches, sliders and choices, registered
//! by the mods themselves at start. A switch or slider acts at once (the mod's own `set`) and its
//! value is kept in `mods.ini`, read back at the next start. `VISE_MODS_INI` takes precedence, followed
//! by the host data directory when configured, then the launcher's usual location.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};

/// One switch of a mod.
#[derive(Clone, Copy)]
pub struct Switch {
    /// The mod's name: its tab on the screen.
    pub group: &'static str,
    /// Unique key, also its `mods.ini` key (e.g. `free_combat.on`).
    pub key: &'static str,
    pub label: &'static str,
    /// One line of help.
    pub help: &'static str,
    /// The switch's value now.
    pub get: fn() -> bool,
    /// Turns it on or off; the mod reacts at once.
    pub set: fn(bool),
}

#[derive(Clone, Copy)]
pub struct SwitchEntry {
    pub group: &'static str,
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    get_fn: fn() -> bool,
    set_fn: fn(bool),
}

impl SwitchEntry {
    pub fn get(self) -> bool {
        (self.get_fn)()
    }

    pub fn set(self, v: bool) {
        (self.set_fn)(v)
    }
}

static SWITCHES: Mutex<Vec<SwitchEntry>> = Mutex::new(Vec::new());

/// One numeric slider of a mod (a native slider bar, persisted as an integer in `mods.ini`).
#[derive(Clone, Copy)]
pub struct Slider {
    /// The mod's name: its tab on the screen (shared with its switches and choices, if any).
    pub group: &'static str,
    /// Unique key, also its `mods.ini` key.
    pub key: &'static str,
    pub label: &'static str,
    /// One line of help.
    pub help: &'static str,
    pub min: i32,
    pub max: i32,
    pub step: i32,
    /// Maps an older on/off `mods.ini` value (`1` / `on` / `true`) to a slider strength.
    pub legacy_on: Option<i32>,
    /// The slider's value now.
    pub get: fn() -> i32,
    /// Sets the value; the mod reacts at once.
    pub set: fn(i32),
}

#[derive(Clone, Copy)]
pub struct SliderEntry {
    pub group: &'static str,
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub min: i32,
    pub max: i32,
    pub step: i32,
    pub legacy_on: Option<i32>,
    get_fn: fn() -> i32,
    set_fn: fn(i32),
}

impl SliderEntry {
    fn step(self) -> i64 {
        i64::from(self.step.max(1))
    }

    pub(crate) fn max_steps(self) -> usize {
        let span = i64::from(self.max.max(self.min)) - i64::from(self.min);
        (span / self.step()).min(i64::from(i32::MAX)) as usize
    }

    pub fn value_at(self, index: usize) -> i32 {
        (i64::from(self.min) + index.min(self.max_steps()) as i64 * self.step()) as i32
    }

    pub fn index_of(self, value: i32) -> usize {
        let offset = i64::from(value.max(self.min)) - i64::from(self.min);
        let nearest = (offset + self.step() / 2) / self.step();
        (nearest as usize).min(self.max_steps())
    }

    pub fn get(self) -> i32 {
        (self.get_fn)()
    }

    pub fn set(self, value: i32) {
        (self.set_fn)(value)
    }

    fn normalize(self, value: i32) -> i32 {
        self.value_at(self.index_of(value))
    }
}

static SLIDERS: Mutex<Vec<SliderEntry>> = Mutex::new(Vec::new());

/// One multi-value row of a mod (a selector: Left / Right step through `values`). The mod keeps its own value (it is
/// not written to `mods.ini`); the screen reads `values` and `get` each time it is built, so the list may change.
#[derive(Clone, Copy)]
pub struct Choice {
    /// The mod's name: its tab on the screen (shared with its switches, if any).
    pub group: &'static str,
    /// Unique key.
    pub key: &'static str,
    pub label: &'static str,
    /// One line of help.
    pub help: &'static str,
    /// The values shown, in order.
    pub values: fn() -> Vec<String>,
    /// The index of the value now.
    pub get: fn() -> usize,
    /// Sets the value by index; the mod reacts at once.
    pub set: fn(usize),
}

#[derive(Clone, Copy)]
pub struct ChoiceEntry {
    pub group: &'static str,
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    values_fn: fn() -> Vec<String>,
    get_fn: fn() -> usize,
    set_fn: fn(usize),
}

impl ChoiceEntry {
    pub fn values(self) -> Vec<String> {
        (self.values_fn)()
    }

    pub fn get(self) -> usize {
        (self.get_fn)()
    }

    pub fn set(self, idx: usize) {
        (self.set_fn)(idx)
    }
}

static CHOICES: Mutex<Vec<ChoiceEntry>> = Mutex::new(Vec::new());
/// Choices whose numeric index is persisted to `mods.ini` alongside switches and sliders.
static PERSISTED_CHOICES: Mutex<Vec<(&'static str, fn() -> &'static str)>> = Mutex::new(Vec::new());
/// The groups (tabs) in the order their first switch or choice was registered.
static ORDER: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

/// Registers a choice whose value should survive a restart in `mods.ini`.
pub(crate) fn register_persisted_choice(key: &'static str, get: fn() -> &'static str) {
    let mut list = PERSISTED_CHOICES.lock().unwrap_or_else(|e| e.into_inner());
    if !list.iter().any(|(k, _)| *k == key) {
        list.push((key, get));
    }
}

fn note_group(group: &'static str) {
    let mut order = ORDER.lock().unwrap_or_else(|e| e.into_inner());
    if !order.contains(&group) {
        order.push(group);
    }
}

/// Registers a mod's multi-value row (call from the mod's install).
pub fn register_choice(choice: Choice) {
    register_choice_entry(ChoiceEntry {
        group: choice.group,
        key: choice.key,
        label: choice.label,
        help: choice.help,
        values_fn: choice.values,
        get_fn: choice.get,
        set_fn: choice.set,
    });
}

fn register_choice_entry(entry: ChoiceEntry) {
    note_group(entry.group);
    let mut list = CHOICES.lock().unwrap_or_else(|e| e.into_inner());
    if !list.iter().any(|c| c.key == entry.key) {
        list.push(entry);
    }
}

/// Every tab: (group, its switches, its choices, its sliders), groups in registration order.
pub fn tabs() -> Vec<(
    &'static str,
    Vec<SwitchEntry>,
    Vec<ChoiceEntry>,
    Vec<SliderEntry>,
)> {
    let order = ORDER.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let switches = switches().clone();
    let choices = CHOICES.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let sliders = SLIDERS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    order
        .into_iter()
        .map(|g| {
            (
                g,
                switches.iter().filter(|s| s.group == g).copied().collect(),
                choices.iter().filter(|c| c.group == g).copied().collect(),
                sliders.iter().filter(|s| s.group == g).copied().collect(),
            )
        })
        .collect()
}

/// Registers a mod's numeric slider (call from the mod's install), applying its `mods.ini` value if any.
pub fn register_slider(slider: Slider) {
    register_slider_entry(SliderEntry {
        group: slider.group,
        key: slider.key,
        label: slider.label,
        help: slider.help,
        min: slider.min,
        max: slider.max,
        step: slider.step,
        legacy_on: slider.legacy_on,
        get_fn: slider.get,
        set_fn: slider.set,
    });
}

fn register_slider_entry(entry: SliderEntry) {
    note_group(entry.group);
    if let Some(raw) = saved_raw_value(entry.key) {
        entry.set(parse_slider_value(&raw, entry));
    }
    let mut list = SLIDERS.lock().unwrap_or_else(|e| e.into_inner());
    if !list.iter().any(|s| s.key == entry.key) {
        list.push(entry);
    }
    drop(list);
    start_saver();
}

/// Sets a slider by key; false for an unknown key. Wakes the deferred `mods.ini` writer.
pub fn set_slider(key: &str, value: i32) -> bool {
    let found = SLIDERS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|s| s.key == key)
        .copied();
    let Some(s) = found else {
        return false;
    };
    let value = s.normalize(value);
    if s.get() != value {
        s.set(value);
        tracing::info!("mod settings: {key} = {value}");
        wake_saver();
    }
    true
}

/// Sets a choice by key; false for an unknown key or index.
pub fn set_choice(key: &str, index: usize) -> bool {
    let found = CHOICES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|c| c.key == key)
        .copied();
    let Some(c) = found else {
        return false;
    };
    if index >= c.values().len() {
        return false;
    }
    if c.get() != index {
        c.set(index);
        tracing::info!("mod settings: {key} = {index}");
    }
    true
}

fn switches() -> std::sync::MutexGuard<'static, Vec<SwitchEntry>> {
    SWITCHES.lock().unwrap_or_else(|e| e.into_inner())
}

/// Registers a mod's switch (call from the mod's install), applying its `mods.ini` value if any.
pub fn register(switch: Switch) {
    register_entry(SwitchEntry {
        group: switch.group,
        key: switch.key,
        label: switch.label,
        help: switch.help,
        get_fn: switch.get,
        set_fn: switch.set,
    });
}

fn register_entry(entry: SwitchEntry) {
    note_group(entry.group);
    if let Some(on) = saved_value(entry.key) {
        entry.set(on);
    }
    let mut list = switches();
    if !list.iter().any(|s| s.key == entry.key) {
        list.push(entry);
    }
    start_saver();
}

/// Sets a switch by key; false for an unknown key. Cheap: the file is written later, off this thread.
pub fn set(key: &str, on: bool) -> bool {
    let found = switches().iter().find(|s| s.key == key).copied();
    let Some(s) = found else {
        return false;
    };
    if s.get() != on {
        s.set(on);
        tracing::info!("mod settings: {key} = {}", if on { "on" } else { "off" });
        wake_saver();
    }
    true
}

fn launcher_root_from_exe(exe: &std::path::Path) -> Option<PathBuf> {
    let dir = exe.parent()?;
    if dir
        .file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case("bin"))
    {
        dir.parent()
            .map(PathBuf::from)
            .or_else(|| Some(dir.to_path_buf()))
    } else {
        Some(dir.to_path_buf())
    }
}

fn launcher_root() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    launcher_root_from_exe(&exe)
}

fn ini_path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("VISE_MODS_INI").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(p));
    }
    if let Some(dir) = crate::vise::data_dir() {
        return Some(dir.join("mods.ini"));
    }
    Some(launcher_root()?.join("mods.ini"))
}

/// Returns the resolved `mods.ini` path used to load and save Mod Settings switches.
pub fn resolved_ini_path() -> Option<PathBuf> {
    ini_path()
}

pub(crate) fn saved_raw_value(key: &str) -> Option<String> {
    let text = std::fs::read_to_string(ini_path()?).ok()?;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=')
            && k.trim() == key
        {
            return Some(v.trim().to_owned());
        }
    }
    None
}

fn saved_value(key: &str) -> Option<bool> {
    let v = saved_raw_value(key)?;
    Some(v == "1" || v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("true"))
}

fn parse_slider_value(raw: &str, entry: SliderEntry) -> i32 {
    let raw = raw.trim();
    if let Some(legacy_on) = entry.legacy_on {
        if raw == "1" || raw.eq_ignore_ascii_case("on") || raw.eq_ignore_ascii_case("true") {
            return entry.normalize(legacy_on);
        }
        if raw == "0" || raw.eq_ignore_ascii_case("off") || raw.eq_ignore_ascii_case("false") {
            return entry.normalize(entry.min);
        }
    }
    raw.parse::<i32>()
        .map(|v| entry.normalize(v))
        .unwrap_or_else(|_| entry.normalize(entry.get()))
}

fn text() -> String {
    let mut out = String::from(
        "; Mod Settings (pause menu > Mod Settings). Switches use 1 = on, 0 = off. Sliders store numbers. Written by the game.\n",
    );
    for (group, list, _choices, sliders) in tabs() {
        if list.is_empty() && sliders.is_empty() {
            continue;
        }
        out.push_str(&format!("\n; {group}\n"));
        for s in list {
            out.push_str(&format!("{} = {}\n", s.key, u8::from(s.get())));
        }
        for s in sliders {
            out.push_str(&format!("{} = {}\n", s.key, s.get()));
        }
    }
    let persisted = PERSISTED_CHOICES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    if !persisted.is_empty() {
        out.push_str("\n; Preferences\n");
        for (key, get) in persisted {
            out.push_str(&format!("{} = {}\n", key, get()));
        }
    }
    out
}

struct Saver {
    dirty: Mutex<bool>,
    wake: Condvar,
    stopping: AtomicBool,
}

static SAVER: OnceLock<&'static Saver> = OnceLock::new();
static SAVER_THREAD: Mutex<Option<std::thread::JoinHandle<()>>> = Mutex::new(None);

fn start_saver() {
    let mut thread = SAVER_THREAD.lock().unwrap_or_else(|e| e.into_inner());
    SAVER.get_or_init(|| {
        let saver: &'static Saver = Box::leak(Box::new(Saver {
            dirty: Mutex::new(false),
            wake: Condvar::new(),
            stopping: AtomicBool::new(false),
        }));
        match std::thread::Builder::new()
            .name("vise-mods-save".into())
            .spawn(move || {
                loop {
                    let mut dirty = saver.dirty.lock().unwrap_or_else(|e| e.into_inner());
                    while !*dirty && !saver.stopping.load(Ordering::Acquire) {
                        dirty = saver.wake.wait(dirty).unwrap_or_else(|e| e.into_inner());
                    }
                    if !*dirty && saver.stopping.load(Ordering::Acquire) {
                        break;
                    }
                    *dirty = false;
                    drop(dirty);
                    // A burst of changes is written once.
                    std::thread::sleep(std::time::Duration::from_millis(300));
                    if let Some(path) = ini_path() {
                        match std::fs::write(&path, text()) {
                            Ok(()) => tracing::info!("mod settings: saved {}", path.display()),
                            Err(e) => {
                                tracing::warn!("mod settings: {} not saved: {e}", path.display())
                            }
                        }
                    }
                }
            }) {
            Ok(handle) => *thread = Some(handle),
            Err(error) => {
                tracing::warn!("mod settings: could not start save thread: {error}");
            }
        }
        saver
    });
}

/// Stops and joins the settings saver before a managed plugin module unloads.
pub fn shutdown_saver() {
    let mut thread = SAVER_THREAD.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(saver) = SAVER.get() {
        saver.stopping.store(true, Ordering::Release);
        saver.wake.notify_all();
    }
    if let Some(thread) = thread.take()
        && thread.join().is_err()
    {
        tracing::warn!("mod settings: save thread panicked during shutdown");
    }
}

pub(crate) fn wake_saver() {
    if let Some(saver) = SAVER.get() {
        *saver.dirty.lock().unwrap_or_else(|e| e.into_inner()) = true;
        saver.wake.notify_one();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slider_roundtrips_steps_and_maps_legacy_bool_settings() {
        fn get() -> i32 {
            100
        }
        fn set(_: i32) {}
        let entry = SliderEntry {
            group: "Test",
            key: "test.jiggle",
            label: "Jiggle",
            help: "Jiggle strength",
            min: 0,
            max: 200,
            step: 5,
            legacy_on: Some(100),
            get_fn: get,
            set_fn: set,
        };
        assert_eq!(entry.max_steps(), 40);
        for index in 0..=40 {
            assert_eq!(entry.value_at(index), index as i32 * 5);
            assert_eq!(entry.index_of(entry.value_at(index)), index);
        }
        assert_eq!(entry.normalize(i32::MIN), 0);
        assert_eq!(entry.normalize(i32::MAX), 200);
        assert_eq!(entry.index_of(100), 20);
        assert_eq!(entry.value_at(20), 100);
        assert_eq!(entry.index_of(57), 11);
        assert_eq!(entry.value_at(999), 200);
        assert_eq!(parse_slider_value("1", entry), 100);
        assert_eq!(parse_slider_value("on", entry), 100);
        assert_eq!(parse_slider_value("true", entry), 100);
        assert_eq!(parse_slider_value("0", entry), 0);
        assert_eq!(parse_slider_value("off", entry), 0);
        assert_eq!(parse_slider_value("150", entry), 150);
        assert_eq!(parse_slider_value("157", entry), 155);
    }
}
