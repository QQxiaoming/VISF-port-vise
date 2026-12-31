//! Built-in Simplified Chinese translations for the host's pause-menu entries.
//!
use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

static CHINESE: AtomicBool = AtomicBool::new(false);
static TRANSLATIONS: OnceLock<HashMap<String, CString>> = OnceLock::new();

fn translations() -> &'static HashMap<String, CString> {
    TRANSLATIONS.get_or_init(|| {
        let entries: HashMap<String, String> =
            serde_json::from_str(include_str!("../../../../assets/locales/zh-CN.json"))
                .expect("invalid built-in Simplified Chinese translations");
        entries
            .into_iter()
            .map(|(key, value)| {
                let value = CString::new(value).expect("translation contains a NUL byte");
                (key, value)
            })
            .collect()
    })
}

/// Selects VISF's language once during initialization, before labels are registered.
pub fn set_language(code: &str) {
    let chinese = code.eq_ignore_ascii_case("zh-CN");
    if chinese {
        let _ = translations();
    }
    CHINESE.store(chinese, Ordering::Release);
}

pub fn is_chinese() -> bool {
    CHINESE.load(Ordering::Acquire)
}

/// Reads the language stored by VISE Menu; missing settings use VISE's English default.
pub fn language_from_settings(json: &str) -> Result<String, String> {
    let settings: serde_json::Value =
        serde_json::from_str(json).map_err(|error| format!("invalid VISE settings: {error}"))?;
    if !settings.is_object() {
        return Err("VISE settings must be an object".into());
    }
    let Some(ui) = settings.get("ui") else {
        return Ok("en".to_owned());
    };
    if !ui.is_object() {
        return Err("VISE settings 'ui' must be an object".into());
    }
    match ui.get("language") {
        None => Ok("en".to_owned()),
        Some(value) => {
            let language = value
                .as_str()
                .ok_or_else(|| "VISE settings 'ui.language' must be a string".to_owned())?;
            if language.is_empty() {
                return Err("VISE settings 'ui.language' must not be empty".into());
            }
            Ok(language.to_owned())
        }
    }
}

pub fn translate(text: &str) -> &str {
    if is_chinese() {
        return translate_for("zh-CN", text);
    }
    text
}

pub fn translate_for<'a>(language: &str, text: &'a str) -> &'a str {
    if language.eq_ignore_ascii_case("zh-CN") {
        if let Some(value) = translations().get(text) {
            return value.to_str().expect("translations are UTF-8");
        }
    }
    text
}

pub fn translate_owned(text: &str) -> String {
    translate_owned_for(if is_chinese() { "zh-CN" } else { "en" }, text)
}

pub fn translate_owned_for(language: &str, text: &str) -> String {
    translate_owned_inner(language, text, 0)
}

fn translate_owned_inner(language: &str, text: &str, depth: usize) -> String {
    if !language.eq_ignore_ascii_case("zh-CN") {
        return text.to_owned();
    }
    let entries = translations();
    if let Some(value) = entries.get(text) {
        return value.to_string_lossy().into_owned();
    }
    let best = entries
        .iter()
        .filter(|(template, _)| template.contains('{'))
        .filter_map(|(template, translated)| {
            match_template(template, text).map(|values| (template, translated, values))
        })
        .max_by_key(|(template, _, values)| {
            let literal_bytes =
                template.len() - values.iter().map(|(key, _)| key.len()).sum::<usize>();
            (literal_bytes, std::cmp::Reverse(template.as_str()))
        });
    if let Some((_, translated, values)) = best {
        let mut output = translated.to_string_lossy().into_owned();
        for (placeholder, value) in values {
            let value = if depth < 4 {
                translate_owned_inner(language, &value, depth + 1)
            } else {
                value
            };
            output = output.replace(&placeholder, &value);
        }
        return normalize_cjk_spacing(&output);
    }
    text.to_owned()
}

fn normalize_cjk_spacing(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    chars
        .iter()
        .enumerate()
        .filter_map(|(index, &ch)| {
            let between_cjk = ch == ' '
                && index > 0
                && index + 1 < chars.len()
                && is_cjk(chars[index - 1])
                && is_cjk(chars[index + 1]);
            (!between_cjk).then_some(ch)
        })
        .collect()
}

fn is_cjk(ch: char) -> bool {
    ('\u{3400}'..='\u{9fff}').contains(&ch)
}

fn match_template(template: &str, text: &str) -> Option<Vec<(String, String)>> {
    let mut template_pos = 0;
    let mut text_pos = 0;
    let mut values = Vec::new();
    while let Some(open_rel) = template[template_pos..].find('{') {
        let open = template_pos + open_rel;
        let prefix = &template[template_pos..open];
        let rest = text.get(text_pos..)?;
        if !rest.starts_with(prefix) {
            return None;
        }
        text_pos += prefix.len();
        let close = template[open + 1..].find('}')? + open + 1;
        let key = &template[open..=close];
        let after_placeholder = close + 1;
        let next_open = template[after_placeholder..]
            .find('{')
            .map(|offset| after_placeholder + offset)
            .unwrap_or(template.len());
        let delimiter = &template[after_placeholder..next_open];
        let remainder = text.get(text_pos..)?;
        let (value, consumed) = if delimiter.is_empty() {
            if next_open < template.len() {
                return None;
            }
            (remainder, remainder.len())
        } else if next_open == template.len() {
            let value = remainder.strip_suffix(delimiter)?;
            (value, value.len())
        } else {
            let end = remainder.find(delimiter)?;
            (&remainder[..end], end)
        };
        values.push((key.to_owned(), value.to_owned()));
        text_pos += consumed;
        template_pos = after_placeholder;
    }
    let suffix = &template[template_pos..];
    if !text.get(text_pos..)?.starts_with(suffix) || text_pos + suffix.len() != text.len() {
        return None;
    }
    Some(values)
}

/// Returns a translation only when the active language provides one.
pub fn translated_cstr(text: &'static CStr) -> Option<&'static CStr> {
    if CHINESE.load(Ordering::Acquire) {
        if let Ok(key) = text.to_str() {
            if let Some(value) = translations().get(key) {
                return Some(value.as_c_str());
            }
        }
    }
    None
}

pub fn translate_cstr(text: &'static CStr) -> &'static CStr {
    translated_cstr(text).unwrap_or(text)
}

pub fn truncate_utf8(text: &str, max_bytes: usize) -> &str {
    let mut end = text.len().min(max_bytes);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_vise_language_and_handles_invalid_settings() {
        assert_eq!(
            language_from_settings(r#"{"ui":{"language":"zh-CN"}}"#).unwrap(),
            "zh-CN"
        );
        assert_eq!(
            language_from_settings(r#"{"ui":{"language":"\u007ah-CN"}}"#).unwrap(),
            "zh-CN"
        );
        assert_eq!(language_from_settings("{}").unwrap(), "en");
        assert!(language_from_settings("[]").is_err());
        assert!(language_from_settings(r#"{"ui":{"language":42}}"#).is_err());
        assert!(language_from_settings("{").is_err());
    }
}
