//! Runtime log-level control for `visf.log`.
//!
//! VISF installs the process-global `tracing` subscriber, so without a filter every `INFO` line
//! from both VISF and any other `tracing`-using module is formatted and appended on the game's
//! script tick. The default [`LogLevel::Normal`] keeps startup/shutdown, hook status, scene and
//! setting transitions, plus all `WARN`/`ERROR` lines, while suppressing per-frame diagnostics
//! (logged at `DEBUG`) and foreign `INFO` noise. [`LogLevel::Verbose`] restores full diagnostics
//! for troubleshooting, and [`LogLevel::Off`] disables file writes entirely.
//!
//! The setting is exposed as `Intimacy: Log Level` and persisted in `mods.ini` under
//! `intimacy.log_level`. Changing it takes effect immediately without a restart.

use std::fs::OpenOptions;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering};

use tracing::level_filters::LevelFilter;
use tracing::{Level, Metadata, Subscriber};
use tracing_subscriber::layer::{Context, Layer, SubscriberExt};
use tracing_subscriber::util::SubscriberInitExt;

/// Persisted `mods.ini` key (also the native Settings row key).
const SETTINGS_KEY: &str = "intimacy.log_level";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum LogLevel {
    /// Normal operation: VISF `INFO`, all `WARN`/`ERROR`, no `DEBUG`/foreign `INFO`.
    Normal = 0,
    /// Full diagnostics: every `DEBUG`/`INFO`/`WARN`/`ERROR` from any target.
    Verbose = 1,
    /// Silent: no `visf.log` writes (host-level fatal warnings still go to `vise.log`).
    Off = 2,
}

impl LogLevel {
    pub(crate) const LABELS: &'static [&'static str] =
        &["Normal (Default)", "Verbose (Diagnostics)", "Off"];

    fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Verbose,
            2 => Self::Off,
            _ => Self::Normal,
        }
    }

    fn from_ini(raw: &str) -> Option<Self> {
        let raw = raw.trim();
        if raw.eq_ignore_ascii_case("verbose") || raw == "1" {
            Some(Self::Verbose)
        } else if raw.eq_ignore_ascii_case("off") || raw.eq_ignore_ascii_case("none") || raw == "2"
        {
            Some(Self::Off)
        } else if raw.eq_ignore_ascii_case("normal")
            || raw.eq_ignore_ascii_case("default")
            || raw == "0"
        {
            Some(Self::Normal)
        } else {
            raw.parse::<usize>().ok().map(Self::from_index)
        }
    }

    fn ini_value(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Verbose => "verbose",
            Self::Off => "off",
        }
    }
}

static LEVEL: AtomicU8 = AtomicU8::new(LogLevel::Normal as u8);

#[inline]
pub(crate) fn level() -> LogLevel {
    match LEVEL.load(Ordering::Acquire) {
        1 => LogLevel::Verbose,
        2 => LogLevel::Off,
        _ => LogLevel::Normal,
    }
}

/// True when verbose diagnostics are enabled; use to skip building expensive log strings.
#[inline]
pub(crate) fn verbose() -> bool {
    level() == LogLevel::Verbose
}

pub(crate) fn level_idx() -> usize {
    level() as usize
}

pub(crate) fn set_level_idx(index: usize) {
    let next = LogLevel::from_index(index);
    if LEVEL.swap(next as u8, Ordering::AcqRel) != next as u8 {
        tracing::info!(
            "intimacy[log]: level -> {}",
            LogLevel::LABELS[next as usize]
        );
    }
    crate::vise::switches::wake_saver();
}

/// Registers the persisted choice so `mods.ini` stores the user's log level like other settings.
pub(crate) fn register_persisted_choice() {
    crate::vise::switches::register_persisted_choice(SETTINGS_KEY, ini_value);
}

/// True for VISF's own `tracing` targets; other plugins share this global subscriber.
fn is_visf_target(target: &str) -> bool {
    target.starts_with("visf_vise") || target.starts_with("VISF")
}

struct LevelGate;

impl LevelGate {
    fn allows(event_level: Level, target: &str) -> bool {
        match level() {
            LogLevel::Off => false,
            LogLevel::Verbose => true,
            LogLevel::Normal => {
                if event_level <= Level::WARN {
                    true
                } else {
                    event_level == Level::INFO && is_visf_target(target)
                }
            }
        }
    }
}

impl<S: Subscriber> Layer<S> for LevelGate {
    /// Always re-evaluate on each event: `register_callsite` must not cache `Interest::never()`
    /// for a `DEBUG` call that becomes visible after the user switches to Verbose.
    fn register_callsite(&self, _: &'static Metadata<'static>) -> tracing::subscriber::Interest {
        tracing::subscriber::Interest::sometimes()
    }

    fn enabled(&self, metadata: &Metadata<'_>, _: Context<'_, S>) -> bool {
        Self::allows(*metadata.level(), metadata.target())
    }

    /// Keep static `DEBUG` pruning off so the runtime gate alone decides.
    fn max_level_hint(&self) -> Option<LevelFilter> {
        Some(LevelFilter::DEBUG)
    }
}

/// Applies the saved level from `mods.ini` and installs the global `tracing` subscriber.
pub(crate) fn install() -> Result<(), String> {
    if let Some(raw) = crate::vise::switches::saved_raw_value(SETTINGS_KEY)
        && let Some(saved) = LogLevel::from_ini(&raw)
    {
        LEVEL.store(saved as u8, Ordering::Release);
    }
    let log_dir = crate::vise::data_dir().ok_or("VISF data directory is not configured")?;
    std::fs::create_dir_all(log_dir)
        .map_err(|error| format!("cannot create {}: {error}", log_dir.display()))?;
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_dir.join("visf.log"))
        .map_err(|error| format!("cannot open VISF log: {error}"))?;
    tracing_subscriber::registry()
        .with(LevelGate)
        .with(
            tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .with_target(false)
                .with_writer(Mutex::new(file)),
        )
        .try_init()
        .map_err(|error| format!("cannot initialize VISF tracing: {error}"))
}

/// Persists the active level string for `mods.ini` serialization.
pub(crate) fn ini_value() -> &'static str {
    level().ini_value()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_gate_filters_immediately_at_each_level() {
        let previous = level();
        set_level_idx(0);
        assert!(!verbose());
        assert!(LevelGate::allows(Level::ERROR, "foreign_plugin"));
        assert!(LevelGate::allows(Level::WARN, "wenjing_face"));
        assert!(LevelGate::allows(Level::INFO, "visf_vise::lib"));
        assert!(!LevelGate::allows(Level::INFO, "wenjing_face"));
        assert!(!LevelGate::allows(
            Level::DEBUG,
            "visf_vise::animation::face"
        ));
        assert!(!LevelGate::allows(Level::TRACE, "visf_vise::lib"));

        set_level_idx(1);
        assert!(verbose());
        assert!(LevelGate::allows(Level::INFO, "wenjing_face"));
        assert!(LevelGate::allows(
            Level::DEBUG,
            "visf_vise::animation::face"
        ));

        set_level_idx(2);
        assert!(!verbose());
        assert!(!LevelGate::allows(Level::ERROR, "visf_vise::lib"));
        assert!(!LevelGate::allows(Level::WARN, "foreign_plugin"));
        set_level_idx(previous as usize);
    }
}
