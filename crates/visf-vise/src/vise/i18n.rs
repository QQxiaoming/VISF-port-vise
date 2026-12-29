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

    #[test]
    fn translations_are_valid_c_strings() {
        let entries = translations();
        assert_eq!(entries["Back"].to_str().unwrap(), "返回");
        assert!(entries.values().all(|value| !value.to_bytes().is_empty()));
        for (source, translated) in entries {
            let tokens = |s: &str| {
                s.split('~')
                    .skip(1)
                    .step_by(2)
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            };
            assert_eq!(
                tokens(source),
                tokens(translated.to_str().unwrap()),
                "markup changed: {source}"
            );
            let translated = translated.to_str().unwrap();
            assert!(
                !translated.contains(['[', ']']),
                "translated value uses ASCII square brackets: {source}"
            );
        }
    }

    #[test]
    fn translates_and_preserves_missing_and_english_text() {
        set_language("zh-CN");
        assert_eq!(translate("Back"), "返回");
        assert_eq!(translate_cstr(c"Back"), c"返回");
        assert_eq!(translate_cstr(c"MOD SETTINGS"), c"模组设置");
        assert_eq!(translate_cstr(c"Mod Settings"), c"模组设置");
        assert_eq!(translate_cstr(c"VISF Settings"), c"VISF 设置");
        assert_eq!(translated_cstr(c"Mandy"), Some(c"曼迪"));
        assert_eq!(translated_cstr(c"untranslated"), None);
        assert_eq!(translate("untranslated"), "untranslated");
        assert_eq!(translate_for("en", "Back"), "Back");
        assert_eq!(translate_for("zh-CN", "Back"), "返回");
        set_language("en");
        assert_eq!(translate("Back"), "Back");
        assert_eq!(translated_cstr(c"Mandy"), None);
        set_language("unrecognized-language");
        assert_eq!(translated_cstr(c"Mandy"), None);
        set_language("en");
    }

    #[test]
    fn truncation_preserves_utf8_boundaries() {
        assert_eq!(truncate_utf8("设置A", 4), "设");
        assert_eq!(truncate_utf8("设置A", 6), "设置");
        assert_eq!(truncate_utf8("设置A", 0), "");
    }

    #[test]
    fn dynamic_templates_keep_required_values() {
        let template =
            "Paid {name} ${amount} — {subject} heading home. Hit {object} up again anytime.";
        let english = translate_for("en", template)
            .replace("{amount}", "300")
            .replace("{subject}", "she's")
            .replace("{object}", "her")
            .replace("{name}", "Mandy");
        assert_eq!(
            english,
            "Paid Mandy $300 — she's heading home. Hit her up again anytime."
        );
        let chinese = translate_for("zh-CN", template)
            .replace("{amount}", "300")
            .replace("{name}", "Mandy");
        assert!(chinese.contains("Mandy") && chinese.contains("$300"));
        assert!(!chinese.contains('{'));
        assert_eq!(
            translate_owned_for("zh-CN", "Custom (Ctrl+E)"),
            "自定义（Ctrl+E）"
        );
        assert_eq!(translate_owned_for("zh-CN", "Jason POV"), "杰森视角");
        assert_eq!(
            translate_owned_for("zh-CN", "Message Valeria on WhatUp!"),
            "在 WhatUp! 上给瓦莱莉娅发消息"
        );
        assert_eq!(
            translate_owned_for(
                "zh-CN",
                "You and Valeria matched on Pester! Use the message prompt to contact them on WhatUp!"
            ),
            "你和瓦莱莉娅在 Pester 上匹配成功！使用消息提示在 WhatUp! 上联系对方。"
        );
        assert_eq!(
            translate_owned_for(
                "zh-CN",
                "Valeria leans in close at your place. How do you want to spend time with her?"
            ),
            "瓦莱莉娅在你家靠了过来。你想如何共度时光？"
        );
        assert_eq!(
            translate_owned_for("zh-CN", "Text Pricilla Pace to Book ($250)"),
            "发消息给普莉希拉·佩斯预约（$250）"
        );
        assert_eq!(translate_for("zh-CN", "Lucia"), "露西娅");
        assert_eq!(translate_for("zh-CN", "Vice City"), "罪恶城");
        assert_eq!(translate_for("zh-CN", "Leonida"), "雷奥奈达");
        assert_eq!(
            translate_for("zh-CN", "Default (Full KB)"),
            "默认（完整键盘）"
        );
        assert_eq!(
            translate_owned_for(
                "zh-CN",
                "Met near Downtown South on 17 Dec 2026. Select Like twice to remove."
            ),
            "于2026年12月17日在市中心南区附近相遇。选择两次“喜欢”可将其移除。"
        );
    }

    #[test]
    fn rebase_companion_and_guest_messages_are_translated() {
        for (source, expected) in [
            (
                "Valeria leans in close. How do you want to spend time with her?",
                "瓦莱莉娅向你靠近。你想如何共度时光？",
            ),
            (
                "Alex leans in close. How do you want to spend time with him?",
                "Alex向你靠近。你想如何共度时光？",
            ),
            (
                "Entertain Valeria (Dance / VIP)",
                "招待瓦莱莉娅（舞蹈 / VIP）",
            ),
        ] {
            assert_eq!(translate_owned_for("zh-CN", source), expected);
            assert_eq!(translate_owned_for("en", source), source);
        }

        for source in [
            "Mandy leans in close. How do you want to spend time with her?",
            "She leans in close. How do you want to spend time with her?",
            "Bring both guests closer and try again.",
            "Could not start with the selected guests.",
            "Could not find a continuous floor under the group.",
            "The group would cross a step or ledge.",
            "A wall, ceiling or object is in the way.",
            "A vehicle is in the way.",
            "TRIO",
            "VIP UPSELL PAYOUT",
            "CLIENT PAYOUT",
        ] {
            assert_ne!(translate_for("zh-CN", source), source, "{source}");
            assert_eq!(translate_for("en", source), source);
        }
    }

    #[test]
    fn translates_formatted_messages_and_preserves_dynamic_details() {
        assert_eq!(translate_owned_for("zh-CN", "17 Dec 2026"), "17 Dec 2026");
        let stage = "Couch Sitting [3/10] (动画包 2/2)";
        assert_eq!(translate_owned_for("zh-CN", stage), stage);
        let error = "Cannot open C:\\Game\\file: permission denied";
        assert_eq!(
            translate_owned_for("zh-CN", error),
            "无法打开 C:\\Game\\file：permission denied"
        );
        assert_eq!(translate_owned_for("en", error), error);
        assert_eq!(
            translate_owned_for("zh-CN", &format!("Installation failed:\n\n{error}")),
            "安装失败：\n\n无法打开 C:\\Game\\file：permission denied"
        );
        assert_eq!(
            translate_owned_for("zh-CN", "Chunk #3403 has codec 0 (expected zlib codec 8)."),
            "区块 #3403 使用编码 0（应为 zlib 编码 8）。"
        );
        assert_eq!(
            translate_owned_for("zh-CN", "Unexpected RDS5 chunk count: 15."),
            "RDS5 区块数量异常：15。"
        );
        assert_eq!(
            translate_owned_for("zh-CN", "Unexpected RDS5 chunk count: 15.0."),
            "RDS5 区块数量异常：15.0。"
        );
        assert_eq!(
            translate_owned_for("zh-CN", "write chunk table: permission denied"),
            "写入区块表失败：permission denied"
        );
        assert_eq!(
            translate_owned_for("zh-CN", "write chunk 3: permission denied"),
            "写入区块 3 失败：permission denied"
        );
    }

    #[test]
    fn formatted_prompts_translate_names_and_keep_untranslated_names() {
        for (source, chinese) in [
            ("Spend Time With Mandy", "与曼迪共度时光"),
            ("Use Bed with Mandy", "与曼迪使用床"),
            (
                "Message Valeria on WhatUp!",
                "在 WhatUp! 上给瓦莱莉娅发消息",
            ),
            (
                "Text Pricilla Pace to Book ($250)",
                "发消息给普莉希拉·佩斯预约（$250）",
            ),
            ("Send Unknown Home", "送 Unknown 回家"),
            (
                "Mandy is waiting outside her place in Key Lento — go pick her up.",
                "曼迪正在伦托礁的家外等候，去接对方吧。",
            ),
            (
                "Mandy just got to your place — she's heading in.",
                "曼迪已到你家，正在进来。",
            ),
            (
                "Mandy just pulled up outside your place — she's heading over.",
                "曼迪已到你家外面，正在走过来。",
            ),
            (
                "Mandy is coming with you — take her back to your place.",
                "曼迪正跟着你，带对方回家吧。",
            ),
            (
                "Paid Mandy $300 — she's heading home. Hit her up again anytime.",
                "已支付曼迪 $300，对方正在回家。随时可以再次联系。",
            ),
            (
                "Mandy is heading home. Hit her up again anytime.",
                "曼迪正在回家。随时可以再次联系。",
            ),
            ("Flirt (The Jack of Hearts)", "搭讪（红心杰克）"),
        ] {
            assert_eq!(translate_owned_for("zh-CN", source), chinese);
            assert_eq!(translate_owned_for("en", source), source);
        }
    }

    #[test]
    fn street_flirt_prompt_and_rejection_are_translated() {
        for (source, chinese) in [("Flirt", "搭讪"), ("REJECTED", "搭讪被拒")] {
            assert_eq!(translate_for("zh-CN", source), chinese);
            assert_eq!(translate_for("en", source), source);
        }
    }

    #[test]
    fn upstream_v0_1_15_gameplay_text_is_translated() {
        for (source, chinese) in [
            (
                "Dancing on the pole! ~INPUT_CONTEXT_Y~ Next Routine, ~INPUT_CONTEXT_X~ Strip, ~INPUT_CONTEXT_B~ Stop | RB+Sticks: Move",
                "正在跳钢管舞！~INPUT_CONTEXT_Y~ 下一组连贯舞，~INPUT_CONTEXT_X~ 脱衣，~INPUT_CONTEXT_B~ 停止 | RB+摇杆：移动",
            ),
            (
                "~INPUT_CONTEXT_Y~ Next Move  |  ~INPUT_CONTEXT_X~ VIP Happy Ending (+$250)  |  ~INPUT_CONTEXT_B~ Finish  |  RB+Sticks: Move",
                "~INPUT_CONTEXT_Y~ 下个动作  |  ~INPUT_CONTEXT_X~ 贵宾亲密服务（+$250）  |  ~INPUT_CONTEXT_B~ 结束  |  RB+摇杆：移动",
            ),
            ("Pole dance position reset", "钢管舞位置已重置"),
            ("Lap dance position reset", "贴身舞位置已重置"),
            ("Actor position reset", "角色位置已重置"),
            ("Dismiss All Followers", "遣散全部跟随者"),
            (
                "Ready (Step Right to Dismiss)",
                "准备就绪（向右选择以遣散）",
            ),
            ("Dismissing All Followers...", "正在遣散全部跟随者……"),
            ("No active followers found.", "未找到正在跟随的角色。"),
            ("Dismissed 1 follower.", "已遣散 1 名跟随者。"),
            ("FOLLOWERS", "跟随者"),
            (
                "Immediately dismiss your active companion and remove ALL NPC followers from the player's group.",
                "立即遣散当前伙伴，并移除玩家小队中的所有 NPC 跟随者。",
            ),
            (
                "Let Lucia/Mandy/Vicki dance on real stripper poles (~INPUT_CONTEXT_X~) and street-twerk on foot (hold RMB + F / LT + Y).",
                "让露西娅、曼迪和维琪在钢管旁按 ~INPUT_CONTEXT_X~ 跳舞，或步行时按住鼠标右键 + F / LT + Y 跳街头舞蹈。",
            ),
            ("Send me a photo ;)", "给我发张照片 ;)"),
        ] {
            assert_eq!(translate_for("zh-CN", source), chinese);
            assert_eq!(translate_for("en", source), source);
        }
        assert_eq!(
            translate_owned_for("zh-CN", "Dismissed 3 followers."),
            "已遣散 3 名跟随者。"
        );
    }

    #[test]
    fn settings_and_club_payout_toast_text_is_translated() {
        for source in [
            "CONTROLLER KEYBINDS",
            "KEYBOARD & MOUSE KEYBINDS",
            "PC Port Settings",
            "Ambient NPC Propositions",
            "Debug: Capture Person Resources",
            "Off by default. Debug tool: while aiming at a person as Lucia, show the 'Capture Person Resources' prompt (INPUT_CONTEXT_B) and append model and animation data to <VISF data dir>/captured-persons.log.",
            "Debug: KB+M: Choice Dialog",
            "Debug only. Legacy KB+M key or combo to open the native Choice Dialog (saved in intimacy-keys.ini); off by default. Gamepads do not support debug binds.",
            "Debug: KB+M: Quick Start",
            "Debug only. Legacy KB+M key, combo, or mouse button to quick-start or replay a scene near Mandy or an escort (saved in intimacy-keys.ini); off by default. Gamepads do not support debug binds.",
            "Free Scene Movement",
            "Jason & Lucia Prompts",
            "Apartment Furniture Prompts",
            "Breast Jiggle Strength",
            "Booty Jiggle Strength",
            "Auto Size & Clip Alignment",
            "Vocal Intensity",
            "Soft (moans only)",
            "Normal (screams build up)",
            "Wild (frequent screams)",
            "Controller Rumble",
            "DualSense HD Haptics",
            "DualSense Adaptive Triggers",
            "Take Paying Clients (Earn Cash)",
            "Hire Male Escorts (Pay Cash)",
            "Standard (L1/LB Actions / R1/RB Move)",
            "Swapped (R1/RB Actions / L1/LB Move)",
            "DANCE TIP",
            "POLE TIP",
            "PRIVATE DANCE PAYOUT",
            "POLE SHOW PAYOUT",
            "AMBIENT OFFER",
            "SHE'S INTERESTED",
            "He walks up to you with an offer. Set your rate.",
            "Play It Smooth — Offer Her a Drink",
            "Be Bold — Invite Her Back to Yours",
            "A guy noticed you and is walking over to talk.",
            "Deal agreed (${rate}, {outfit}). He's following you - find a quiet spot!",
            "Lead the ~COLOR_MISSION_SIDE~client~s~ to a wall, parked car, or quiet spot and press ~INPUT_CONTEXT_Y~.",
            "Invite Client to Follow",
            "Session (Keep Outfit) - $200",
            "Session (Naked) - $350",
            "The client is annoyed and is leaving.",
            "Quiet Spot",
            "Park Here",
            "Butt Smack (Y)",
            "Press Y alone during a scene where one partner is behind the other (doggy, reverse cowgirl, spoon): the one behind smacks the other's butt with a slap sound and glute jiggle.",
            "Butt Smack Strength",
            "How strong the butt smack swing and sound are.",
            "Oral Sounds",
            "Play a random suck*.wav from the sounds folder on each inward stroke during oral stages.",
            "Partner Threesome",
            "With your partner (Lucia/Jason) standing close by on foot, a follower's Spend Time offers Trio with your partner as the second guest; the guest pays you after a finished threesome.",
            "Nude Witnesses",
            "Off by default. Nearby clothed bystanders notice nude people, turn to stare, and some walk away.",
            "Sex Scene Crowd",
            "A crowd of nearby on-foot NPCs gathers around a sex scene and cheers, then disperses when it ends.",
            "Ambient NPC Sex",
            "Off by default. Nude NPC women near the player can be asked for sex by passing men; scenes play in the background while you keep playing. Nude Lucia can accept a man's offer.",
            "Lucia Stage Show (Jason)",
            "Playing Jason in a strip club with Lucia nearby: hold LT and look at a stage pole, the Delights cage or the NINE1NINE sky stage to send her up.",
            "Jason's Cut (Free Scenes)",
            "With Jason Pays off, free finished encounters pay the player this much based on scene length. Escort, club, trio and NPC-asked scenes keep their own payouts.",
            "Jason Pays for Encounters",
            "When on, Jason pays for free encounters, dates and flirt pickups instead of earning Jason's Cut. Off by default.",
            "Next Dance Style",
            "Finish Show",
            "STAGE MODE",
            "How do you want to work the stage tonight?",
            "With Colleagues",
            "My Stage (Clear Stage)",
            "With Colleagues (Recommended)",
            "My Stage (Clear Stage) (Recommended)",
            "Dance with Her or Swap Shift",
            "Swap Shift with Her",
            "Have Lucia Join This Dancer",
            "Have Lucia Swap Shift with Her",
            "STAGE WITH HER",
            "SWAP SHIFT WITH HER",
            "What should Lucia do with this dancer?",
            "Let Lucia take over this dancer's stage spot?",
            "Dance Together",
            "Swap Shift",
            "Dance on Pole for Client",
            "Restore Outfit",
            "Send Home",
            "{name} was added to your phone.",
            "Could not read contacts. Your original file was left alone.",
            "Your list is full. Remove a contact and restart to free space.",
        ] {
            assert_ne!(
                translate_for("zh-CN", source),
                source,
                "missing zh-CN translation: {source}"
            );
            assert_eq!(translate_for("en", source), source);
        }
    }

    #[test]
    fn scene_prompt_labels_are_translated() {
        for (source, expected) in [
            ("Next Stage", "下一阶段"),
            ("Previous Stage", "上一阶段"),
            ("End Scene", "结束场景"),
            ("Skip Animation", "跳过动画"),
        ] {
            assert_eq!(translate_owned_for("zh-CN", source), expected);
            assert_eq!(translate_owned_for("en", source), source);
        }
    }

    #[test]
    fn native_objective_blip_and_dance_text_is_translated() {
        for (source, expected) in [
            ("Client", "客户"),
            ("Ending scene...", "正在结束场景……"),
            (
                "Cumming... (Press Skip Animation)",
                "高潮中……（再按一次跳过动画）",
            ),
            (
                "Scene Finishers (Climax + Recovery)",
                "场景收尾（高潮 + 恢复）",
            ),
            ("Finish Dance", "结束舞蹈"),
            (
                "Jason's Key Lento Safehouse (Main)",
                "杰森的伦托礁藏身处（主区）",
            ),
            ("Vice Beach Quiet Pull-Off", "罪恶海滩僻静停车点"),
            (
                "Give your ~COLOR_MISSION_SIDE~client~s~ a private lap dance — or press ~INPUT_CONTEXT_X~ to upsell a ~COLOR_MONEY~VIP Happy Ending~s~.",
                "给你的~COLOR_MISSION_SIDE~客户~s~表演私人贴身舞，或按 ~INPUT_CONTEXT_X~ 推荐~COLOR_MONEY~VIP 亲密服务~s~。",
            ),
            (
                "Follow the ~COLOR_MISSION_SIDE~client~s~ back to his car and press ~INPUT_CONTEXT_Y~ to get in.",
                "跟随~COLOR_MISSION_SIDE~顾客~s~返回他的车，按 ~INPUT_CONTEXT_Y~ 上车。",
            ),
            (
                "Wait for the ~COLOR_MISSION_SIDE~client~s~ to get in before driving.",
                "等待~COLOR_MISSION_SIDE~顾客~s~上车后再开车。",
            ),
            (
                "Lead the ~COLOR_MISSION_SIDE~client~s~ to the car hood, a wall, or any street spot and press ~INPUT_CONTEXT_Y~.",
                "带~COLOR_MISSION_SIDE~顾客~s~前往车头、墙边或街道，然后按 ~INPUT_CONTEXT_Y~。",
            ),
        ] {
            assert_eq!(translate_owned_for("zh-CN", source), expected);
        }
        assert_eq!(
            translate_owned_for(
                "zh-CN",
                "Dancing for Mateo! ~INPUT_CONTEXT_Y~ Next Move | ~INPUT_CONTEXT_X~ VIP Happy Ending (+$250) / Strip | ~INPUT_CONTEXT_B~ Finish | RB+Sticks: Move",
            ),
            "正在为马特奥表演！~INPUT_CONTEXT_Y~ 下个动作 | ~INPUT_CONTEXT_X~ VIP 亲密服务（+$250）/脱衣 | ~INPUT_CONTEXT_B~ 结束 | RB+摇杆：移动",
        );
    }

    #[test]
    fn kino141_fork_prompts_toasts_and_templates_are_translated() {
        for (source, chinese) in [
            ("Send Lucia to the Pole", "送露西娅上钢管"),
            ("Send Lucia to the Cage", "送露西娅进笼子"),
            ("Send Lucia on Stage", "送露西娅上台"),
            ("Ask Lucia to Clock In", "让露西娅打卡上班"),
            (
                "Have Lucia Perform on Stage Pole",
                "让露西娅在舞台表演钢管舞",
            ),
            ("Have Lucia Dance in Cage", "让露西娅在笼中跳舞"),
            ("Have Lucia Dance on Stage", "让露西娅登台跳舞"),
            ("Have Lucia Join This Dancer", "让露西娅与她同台"),
            ("Have Lucia Swap Shift with Her", "让露西娅与她换班"),
            ("Dance with Her or Swap Shift", "与她双人演出 / 换班"),
            ("Swap Shift with Her", "与她换班"),
            ("STAGE WITH HER", "与她同台"),
            ("SWAP SHIFT WITH HER", "与她换班"),
            (
                "What should Lucia do with this dancer?",
                "露西娅要和这位舞女怎么做？",
            ),
            (
                "Let Lucia take over this dancer's stage spot?",
                "让露西娅接替这位舞女的舞台位置？",
            ),
            ("Dance Together", "配合双人演出"),
            ("Next Cage Dance", "下一个笼子舞姿"),
            ("Next Dance", "下一个舞蹈动作"),
            ("Strip / Restore Outfit", "脱衣 / 恢复服装"),
            ("Ask Lucia to Clock Out", "让露西娅下班"),
            ("Stop Dancing", "停止跳舞"),
            ("STAGE SHOW", "舞台表演"),
            ("SHIFT SUMMARY", "班次结算"),
            ("STAGE TIP (JASON HYPED)", "舞台小费（杰森助兴）"),
            ("Lucia is not here", "露西娅不在这里"),
            ("Accept His Offer", "接受他的邀约"),
            ("Make It Rain", "撒钱狂欢"),
            ("SHE PAID YOU BOTH", "她付了你们俩"),
            ("HE PAID YOU BOTH", "他付了你们俩"),
            ("HE PAID YOU", "他付了你"),
            ("HE PAID LUCIA", "他付了露西娅"),
            ("JASON'S CUT", "杰森的抽成"),
            ("JASON'S TIP", "杰森的小费"),
            ("LUCIA'S TIP", "露西娅的小费"),
            ("PAID", "已付款"),
            ("PAID HER", "已付给她"),
            ("Wallet empty - she left unpaid", "钱包为空，她未收到报酬"),
            ("RELATIONSHIP", "关系"),
            ("Off", "关闭"),
            ("Small ($20-60)", "少（$20-60）"),
            ("Normal ($50-150)", "标准（$50-150）"),
            ("Generous ($120-300)", "丰厚（$120-300）"),
        ] {
            assert_eq!(translate_for("zh-CN", source), chinese);
            assert_eq!(translate_for("en", source), source);
        }
        for (source, chinese) in [
            (
                "Lucia's stage show: no tips",
                "露西娅的舞台表演：没有收到小费",
            ),
            (
                "Lucia's stage show: $120 from 2 tips",
                "露西娅的舞台表演：$120，来自 2 次小费",
            ),
            ("+$75  (hype 50%, 4 watching)", "+$75（助兴 50%，4 人观看）"),
            (
                "A man asks Lucia for sex. Y / E: accept. Walk away to say no.",
                "一名男子向露西娅提出性邀约。按 Y / E 接受，走开表示拒绝。",
            ),
            ("Jason & Lucia +3 (43)", "杰森与露西娅 +3（43）"),
        ] {
            assert_eq!(translate_owned_for("zh-CN", source), chinese);
            assert_eq!(translate_owned_for("en", source), source);
        }
    }

    #[test]
    fn native_settings_slider_labels_and_help_are_translated() {
        for (source, chinese) in [
            ("Butt Smack Volume", "拍臀音量"),
            (
                "Slap sound volume for the Y butt smack (0 = muted, 300 = loud).",
                "按 Y 拍臀时的拍击音量（0 静音，300 最大）。",
            ),
            ("Oral Sound Volume", "口交音效音量"),
            (
                "Volume of the suck*.wav clips played on inward oral strokes (1..100%).",
                "口交内插时播放的 suck*.wav 音量（1..100%）。",
            ),
            ("Thrust Slap Volume", "撞击拍打音量"),
            (
                "Volume of the thrust impact slap mixer (0 = muted, 200 = loud).",
                "撞击拍打混音音量（0 静音，200 最大）。",
            ),
            ("Jason Trio Guest Pay (Min)", "杰森三人行客人付费下限"),
            (
                "Minimum cash the guest pays when Jason and Lucia share a threesome.",
                "杰森与露西娅三人行时客人支付的最低现金。",
            ),
            ("Jason Trio Guest Pay (Max)", "杰森三人行客人付费上限"),
            (
                "Maximum cash the guest pays when Jason and Lucia share a threesome.",
                "杰森与露西娅三人行时客人支付的最高现金。",
            ),
            ("Lucia Trio Guest Pay (Min)", "露西娅三人行客人付费下限"),
            (
                "Minimum cash the guest pays when Lucia and Jason share a threesome.",
                "露西娅与杰森三人行时客人支付的最低现金。",
            ),
            ("Lucia Trio Guest Pay (Max)", "露西娅三人行客人付费上限"),
            (
                "Maximum cash the guest pays when Lucia and Jason share a threesome.",
                "露西娅与杰森三人行时客人支付的最高现金。",
            ),
            ("NPC-Asked Lucia Pay (Min)", "NPC 邀约露西娅付费下限"),
            (
                "Minimum cash a man pays nude Lucia when she accepts his ambient offer.",
                "裸体露西娅接受路人男子邀约时的最低报酬。",
            ),
            ("NPC-Asked Lucia Pay (Max)", "NPC 邀约露西娅付费上限"),
            (
                "Maximum cash a man pays nude Lucia when she accepts his ambient offer.",
                "裸体露西娅接受路人男子邀约时的最高报酬。",
            ),
            ("Stage Prompt Distance", "舞台提示距离"),
            (
                "How close Jason must be to a stage pole, cage or sky stage to send Lucia up (cm).",
                "杰森需离钢管、笼子或天空舞台多近才能送露西娅上台（厘米）。",
            ),
            ("Stage Set Pause", "舞台换招间隔"),
            (
                "How long Lucia holds the stage before changing moves (ms).",
                "露西娅在舞台上换动作前的停留时间（毫秒）。",
            ),
            ("Stage Watching Men", "舞台围观男性上限"),
            (
                "Maximum number of men who gather to watch Lucia dance on stage.",
                "围观露西娅舞台表演的男性最多人数。",
            ),
            ("Stage Tip Interval", "舞台撒钱间隔"),
            (
                "How often patrons throw tips during Lucia's stage show (ms).",
                "露西娅舞台表演期间顾客抛小费的间隔（毫秒）。",
            ),
            ("Stage Tip Amount", "舞台小费金额"),
            (
                "Cash per patron tip during Lucia's stage show ($).",
                "露西娅舞台表演时每位顾客每次抛出的小费金额（美元）。",
            ),
            ("Jason Hype Bonus", "杰森助兴加成"),
            (
                "Extra crowd tip bonus percentage when Jason is watching Lucia dance.",
                "杰森观看露西娅跳舞时观众小费的额外加成百分比。",
            ),
            ("Jason Hype Range", "杰森助兴范围"),
            (
                "How close Jason must be to the stage to earn the hype bonus (m).",
                "杰森需离舞台多近才能获得助兴加成（米）。",
            ),
            ("Relationship Boost", "关系提升幅度"),
            (
                "How much a finished scene raises the Jason/Lucia relationship score.",
                "完成一场场景后杰森与露西娅关系值的提升幅度。",
            ),
            ("Min Scene for Pay", "计酬最短场景"),
            (
                "Shortest finished scene that still earns a reward (seconds).",
                "仍能获得报酬的最短完成场景时长（秒）。",
            ),
            ("Full Pay Scene Duration", "全额报酬场景时长"),
            (
                "Scene length at which the full payout is reached (seconds).",
                "达到全额报酬所需的场景时长（秒）。",
            ),
            ("Breast Physics Strength", "胸部物理强度"),
            (
                "Jiggle strength applied to breast bones during scenes.",
                "场景中施加于胸部骨骼的晃动强度。",
            ),
            ("Butt Physics Strength", "臀部物理强度"),
            (
                "Jiggle strength applied to glute bones during scenes.",
                "场景中施加于臀部骨骼的晃动强度。",
            ),
        ] {
            assert_eq!(translate_for("zh-CN", source), chinese);
            assert_eq!(translate_for("en", source), source);
        }
    }
}
