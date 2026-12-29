//! Deferred model/outfit request queue serviced on the script thread.
//!
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

const REQUEST: u64 = 0x5649_5345_4D4F_5231;
const LOADED: u64 = 0xFCB8_DFE9_6657_55DB;
const RELEASE: u64 = 0x73D9_CF64_D856_1193;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Pending { model: u64, outfit: u32 },
    Loading([u64; 2]),
    Ready([u64; 2]),
    Failed(Option<[u64; 2]>),
}

#[derive(Clone, Copy)]
struct Job {
    state: State,
    cancelled: bool,
    in_flight: bool,
}

static NEXT_ID: AtomicU64 = AtomicU64::new(1);
static JOBS: Mutex<BTreeMap<u64, Job>> = Mutex::new(BTreeMap::new());

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outfit_request_waits_for_loading_and_releases_on_cancel_or_failure() {
        let mut look = [0; 12];
        look[..4].copy_from_slice(&0x1234_u32.to_le_bytes());
        let id = request(42, look).unwrap();
        let mut calls = Vec::new();
        pump(|hash, args| {
            calls.push((hash, args.to_vec()));
            Ok([7, 8, 0, 0])
        });
        assert_eq!(calls, [(REQUEST, vec![42, 0x1234])]);
        assert_eq!(ready(id), Ok(false));
        pump(|hash, _| {
            assert_eq!(hash, LOADED);
            Ok([0; 4])
        });
        assert_eq!(ready(id), Ok(false));
        pump(|hash, _| {
            assert_eq!(hash, LOADED);
            Ok([1, 0, 0, 0])
        });
        assert_eq!(ready(id), Ok(true));
        cancel(id);
        pump(|hash, args| {
            assert_eq!((hash, args), (RELEASE, &[7, 8][..]));
            Ok([0; 4])
        });
        assert!(ready(id).is_err());
        let id = request(42, look).unwrap();
        pump(|_, _| {
            cancel(id);
            Ok([7, 8, 0, 0])
        });
        pump(|hash, args| {
            assert_eq!((hash, args), (RELEASE, &[7, 8][..]));
            Ok([0; 4])
        });
        assert!(ready(id).is_err());
        let id = request(42, look).unwrap();
        pump(|_, _| Ok([7, 8, 0, 0]));
        pump(|_, _| Err(7));
        assert!(ready(id).is_err());
        cancel(id);
        pump(|hash, args| {
            assert_eq!((hash, args), (RELEASE, &[7, 8][..]));
            Ok([0; 4])
        });
        assert!(ready(id).is_err());
    }
}

pub fn request(model: u64, look: [u8; 12]) -> Option<u64> {
    let outfit = u32::from_le_bytes(look[..4].try_into().ok()?);
    if model == 0 || outfit == 0 {
        return None;
    }
    let mut jobs = JOBS.lock().ok()?;
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    jobs.insert(
        id,
        Job {
            state: State::Pending { model, outfit },
            cancelled: false,
            in_flight: false,
        },
    );
    Some(id)
}

pub fn ready(id: u64) -> Result<bool, &'static str> {
    let jobs = JOBS.lock().map_err(|_| "outfit request mutex poisoned")?;
    match jobs.get(&id).map(|job| job.state) {
        Some(State::Ready(_)) => Ok(true),
        Some(State::Pending { .. } | State::Loading(_)) => Ok(false),
        Some(State::Failed(_)) => Err("VISE outfit request failed"),
        None => Err("outfit request missing"),
    }
}

pub fn cancel(id: u64) {
    match JOBS.lock() {
        Ok(mut jobs) => {
            if let Some(job) = jobs.get_mut(&id) {
                job.cancelled = true;
            }
        }
        Err(_) => tracing::error!("intimacy[outfit]: request mutex poisoned during cancellation"),
    }
}

/// Called only on VISE's script tick, without holding the request mutex across native calls.
pub fn pump(mut invoke: impl FnMut(u64, &[u64]) -> Result<[u64; 4], i32>) {
    let ids: Vec<_> = match JOBS.lock() {
        Ok(jobs) => jobs.keys().copied().collect(),
        Err(_) => {
            tracing::error!("intimacy[outfit]: request mutex poisoned");
            return;
        }
    };
    for id in ids {
        let job = match JOBS.lock() {
            Ok(mut jobs) => match jobs.get_mut(&id) {
                Some(job) if !job.in_flight => {
                    job.in_flight = true;
                    *job
                }
                _ => continue,
            },
            Err(_) => {
                tracing::error!("intimacy[outfit]: request mutex poisoned");
                return;
            }
        };
        let mut remove = false;
        let state = match (job.cancelled, job.state) {
            (true, State::Pending { .. } | State::Failed(None)) => {
                remove = true;
                job.state
            }
            (true, State::Loading(handle) | State::Ready(handle) | State::Failed(Some(handle))) => {
                match invoke(RELEASE, &handle) {
                    Ok(_) => remove = true,
                    Err(status) => {
                        tracing::warn!("intimacy[outfit]: release failed id={id} status={status}")
                    }
                }
                job.state
            }
            (false, State::Pending { model, outfit }) => {
                match invoke(REQUEST, &[model, u64::from(outfit)]) {
                    Ok(ret) if ret[0] != 0 => {
                        tracing::info!(
                            "intimacy[outfit]: requested model={model:#018x} look={outfit:#010x}"
                        );
                        State::Loading([ret[0], ret[1]])
                    }
                    Ok(_) => {
                        tracing::error!(
                            "intimacy[outfit]: request refused model={model:#018x} look={outfit:#010x}"
                        );
                        State::Failed(None)
                    }
                    Err(status) => {
                        tracing::error!(
                            "intimacy[outfit]: request failed model={model:#018x} look={outfit:#010x} status={status}"
                        );
                        State::Failed(None)
                    }
                }
            }
            (false, State::Loading(handle)) => match invoke(LOADED, &handle) {
                Ok(ret) if ret[0] != 0 => {
                    tracing::info!("intimacy[outfit]: request loaded id={id}");
                    State::Ready(handle)
                }
                Ok(_) => job.state,
                Err(status) => {
                    tracing::error!("intimacy[outfit]: poll failed id={id} status={status}");
                    State::Failed(Some(handle))
                }
            },
            (false, State::Ready(_) | State::Failed(_)) => job.state,
        };
        match JOBS.lock() {
            Ok(mut jobs) => {
                if remove {
                    jobs.remove(&id);
                } else if let Some(current) = jobs.get_mut(&id) {
                    current.state = state;
                    current.in_flight = false;
                }
            }

            Err(_) => {
                tracing::error!("intimacy[outfit]: request mutex poisoned after native call");
                return;
            }
        }
    }
}
