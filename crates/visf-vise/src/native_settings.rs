//! Native Settings Pages bridge (VISE v1.2.0 / ABI 1.11).
//!
//! Registers every switch, choice and slider from `switches::tabs()` onto GTA VI's own
//! Settings screen via `vise_gameui_api_v1::settings_page_*`, then polls changed rows on
//! the VISE script tick and applies them through the same `set_fn` / `mods.ini` writer as
//! the old `vise-menu` extension path. Unlike that extension ABI (which only carried
//! toggles and lists), native rows also expose the numeric sliders, so all 21 VISF
//! sliders are now adjustable in-game.
//!
//! This module intentionally replaces — rather than coexists with — the vise-menu
//! extension: VISF targets VISE 1.2.0 and carries no legacy compatibility burden.

use std::ffi::{CStr, CString, c_void};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::ui::vise_bridge::{self, SettingsPagesApi};
use crate::vise::{i18n, pause_entries, switches};

/// Page ID of the registered native Settings page, read by the Pause Menu entry callback
/// without taking `STATE`'s mutex (the callback runs on the game UI thread).
static PAUSE_PAGE_ID: AtomicU32 = AtomicU32::new(0);

/// Pause Menu rows are injected through the game's TextHook path, whose Scaleform font
/// renders CJK codepoints as `?` (`VISF 设置` -> `VISF ??`). Keep only this row label ASCII;
/// the native Settings page opened by it uses VISE's CJK glyph atlas and stays localized.
const PAUSE_ENTRY_LABEL: &CStr = c"VISF Settings";

#[derive(Clone, Copy)]
enum Binding {
    Switch(&'static str),
    Choice(&'static str),
    Slider(&'static str),
}

impl Binding {
    fn key(self) -> &'static str {
        match self {
            Binding::Switch(key) | Binding::Choice(key) | Binding::Slider(key) => key,
        }
    }
}

struct NativeSettings {
    api: SettingsPagesApi,
    page_id: u32,
    pause_entry: crate::vise::Handle,
    rows: Vec<(u32, Binding)>,
}

static STATE: Mutex<Option<NativeSettings>> = Mutex::new(None);

/// Pause Menu -> VISE Plugins -> "VISF Settings": opens our native Settings page inside
/// the game's own Settings screen. Returning 1 consumes the selection.
unsafe extern "C" fn on_pause_select(_user: *mut c_void, _entry: u64) -> i32 {
    let page_id = PAUSE_PAGE_ID.load(Ordering::Acquire);
    if page_id == 0 {
        return 0;
    }
    let Some(ok) = vise_bridge::settings_pages().map(|api| api.open(page_id)) else {
        return 0;
    };
    tracing::info!("VISF: native Settings page open requested (page_id={page_id}, ok={ok})");
    i32::from(ok)
}

fn cstr(text: &str, max_bytes: usize) -> Option<CString> {
    CString::new(i18n::truncate_utf8(text, max_bytes)).ok()
}

fn label(group: &str, text: &str) -> Option<CString> {
    cstr(
        &format!("{}: {}", i18n::translate(group), i18n::translate(text)),
        96,
    )
}

/// `(dependent_key, controller_key)` pairs for VISE v1.2.1 conditional row visibility:
/// a dependent row is shown only while its controller switch is On (`bool` int value 1).
/// Only unambiguous feature/parameter pairs are listed; on hosts older than 1.2.1 the
/// capability is absent and all rows remain visible, exactly as before.
const VISIBLE_WHEN_ON: &[(&str, &str)] = &[
    ("intimacy.butt_smack_strength", "intimacy.butt_smack"),
    ("intimacy.butt_smack_volume", "intimacy.butt_smack"),
    ("intimacy.suck_volume_v2", "intimacy.suck_sound"),
];

/// Applies VISE v1.2.1 visibility rules using the `key -> row_id` map built during `attach`.
/// Returns the number of rules applied (0 on older hosts or when keys are missing).
fn apply_visibility_rules(api: &SettingsPagesApi, rows: &[(u32, Binding)]) -> usize {
    let mut applied = 0;
    for &(dependent, controller) in VISIBLE_WHEN_ON {
        let Some((dep_id, _)) = rows.iter().find(|(_, b)| b.key() == dependent) else {
            continue;
        };
        let Some((ctrl_id, _)) = rows.iter().find(|(_, b)| b.key() == controller) else {
            continue;
        };
        if api.row_set_visible_when(*dep_id, *ctrl_id, 1, 1) {
            applied += 1;
        }
    }
    applied
}

/// Registers VISF's native Settings page. Retried on the VISE tick until the title's
/// Settings screen symbols are ready (`settings_pages_require_ready`).
pub(crate) fn attach() {
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if state.is_some() {
        return;
    }
    let Some(api) = vise_bridge::settings_pages() else {
        return;
    };
    let Some(title) = cstr(&i18n::translate("VISF"), 96) else {
        return;
    };
    let Some(page_id) = api.create(&title) else {
        return;
    };

    let mut rows = Vec::new();
    let mut ok = true;
    'groups: for (group, switches_list, choices_list, sliders_list) in switches::tabs() {
        let Some(tab_label) = cstr(&i18n::translate(group), 96) else {
            ok = false;
            break;
        };
        let Some(tab_id) = api.tab_add(page_id, &tab_label) else {
            ok = false;
            break;
        };
        let Some(section_label) = cstr(&i18n::translate(group), 96) else {
            ok = false;
            break;
        };
        let Some(section_id) = api.section_add(tab_id, &section_label) else {
            ok = false;
            break;
        };

        for entry in switches_list {
            let (Some(lbl), Some(help)) = (
                label(group, entry.label),
                cstr(&i18n::translate(entry.help), 240),
            ) else {
                ok = false;
                break 'groups;
            };
            let desc = vise_bridge::bool_row(&lbl, &help, entry.get());
            let Some(row_id) = api.row_add(section_id, &desc) else {
                ok = false;
                break 'groups;
            };
            rows.push((row_id, Binding::Switch(entry.key)));
        }

        for entry in choices_list {
            let options = entry.values();
            if options.is_empty() || options.len() > 128 {
                ok = false;
                break 'groups;
            }
            let (Some(lbl), Some(help)) = (
                label(group, entry.label),
                cstr(&i18n::translate(entry.help), 240),
            ) else {
                ok = false;
                break 'groups;
            };
            let opt_cstrs: Option<Vec<CString>> = options
                .iter()
                .map(|option| cstr(&i18n::translate_owned(option), 96))
                .collect();
            let Some(opt_cstrs) = opt_cstrs else {
                ok = false;
                break 'groups;
            };
            let opt_ptrs: Vec<*const i8> = opt_cstrs.iter().map(|s| s.as_ptr()).collect();
            let desc = vise_bridge::list_row(&lbl, &help, entry.get(), &opt_ptrs);
            let Some(row_id) = api.row_add(section_id, &desc) else {
                ok = false;
                break 'groups;
            };
            rows.push((row_id, Binding::Choice(entry.key)));
        }

        for entry in sliders_list {
            let (Some(lbl), Some(help)) = (
                label(group, entry.label),
                cstr(&i18n::translate(entry.help), 240),
            ) else {
                ok = false;
                break 'groups;
            };
            let desc =
                vise_bridge::int_row(&lbl, &help, entry.get(), entry.min, entry.max, entry.step);
            let Some(row_id) = api.row_add(section_id, &desc) else {
                ok = false;
                break 'groups;
            };
            rows.push((row_id, Binding::Slider(entry.key)));
        }
    }

    if !ok {
        api.destroy(page_id);
        tracing::warn!("VISF: failed to register all native Settings rows; will retry");
        return;
    }
    let Some(pause_entry) = pause_entries::register_pause_entry(PAUSE_ENTRY_LABEL, on_pause_select)
    else {
        api.destroy(page_id);
        tracing::warn!("VISF: failed to register native Settings pause entry; will retry");
        return;
    };
    let count = rows.len();
    let visibility_rules = apply_visibility_rules(&api, &rows);
    PAUSE_PAGE_ID.store(page_id, Ordering::Release);
    *state = Some(NativeSettings {
        api,
        page_id,
        pause_entry,
        rows,
    });
    tracing::info!(
        "VISF: registered {count} native Settings rows (including sliders) and Pause Menu entry ({visibility_rules} conditional visibility rules)"
    );
}

/// Polls native Settings rows for user changes and applies them. Called on the VISE tick.
pub(crate) fn poll() {
    let state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(state) = state.as_ref() else {
        return;
    };
    for &(row_id, binding) in &state.rows {
        let Some((value, changed)) = state.api.row_poll(row_id) else {
            continue;
        };
        if !changed {
            continue;
        }
        match binding {
            Binding::Switch(key) => {
                switches::set(key, value != 0);
            }
            Binding::Choice(key) => {
                switches::set_choice(key, value.max(0) as usize);
            }
            Binding::Slider(key) => {
                switches::set_slider(key, value);
            }
        }
    }
}

pub(crate) fn shutdown() {
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(state) = state.take() {
        pause_entries::unregister_pause_entry(state.pause_entry);
        PAUSE_PAGE_ID.store(0, Ordering::Release);
        state.api.destroy(state.page_id);
    }
}

/// Registers non-Latin UI text with VISE's supplemental CJK glyph atlas so localized
/// Settings labels and prompts render crisply on v1.2.0 hosts.
pub(crate) fn prime_cjk_glyphs() {
    if !i18n::is_chinese() {
        return;
    }
    vise_bridge::need_text(
        "露西娅杰森拍臀口交音效伴侣三人行裸体旁观者场景围观人群环境性行为舞台表演抽成付费关系小费班次结算脱衣恢复服装钢管笼子天空助兴接受邀约撒钱狂欢",
    );
    for (_, switches_list, choices_list, sliders_list) in switches::tabs() {
        for e in switches_list {
            vise_bridge::need_text(&i18n::translate(e.label));
            vise_bridge::need_text(&i18n::translate(e.help));
        }
        for e in choices_list {
            vise_bridge::need_text(&i18n::translate(e.label));
            vise_bridge::need_text(&i18n::translate(e.help));
            for option in e.values() {
                vise_bridge::need_text(&i18n::translate_owned(&option));
            }
        }
        for e in sliders_list {
            vise_bridge::need_text(&i18n::translate(e.label));
            vise_bridge::need_text(&i18n::translate(e.help));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visibility_rules_reference_registered_rows() {
        // `switches::tabs()` reads the runtime registry populated during lifecycle init,
        // so register the mod's settings before checking that rule keys actually exist.
        crate::settings::register_switches();
        let tabs = switches::tabs();
        let registered: Vec<&'static str> = tabs
            .iter()
            .flat_map(|(_, sw, ch, sl)| {
                sw.iter()
                    .map(|e| e.key)
                    .chain(ch.iter().map(|e| e.key))
                    .chain(sl.iter().map(|e| e.key))
            })
            .collect();
        for &(dependent, controller) in VISIBLE_WHEN_ON {
            assert!(
                registered.contains(&dependent),
                "visibility rule dependent key {dependent} is not a registered setting"
            );
            assert!(
                registered.contains(&controller),
                "visibility rule controller key {controller} is not a registered setting"
            );
        }
    }
}
