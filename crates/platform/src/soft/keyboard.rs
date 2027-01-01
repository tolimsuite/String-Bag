use crate::Post;
use smooth_core::keyboard::{label, Layout};
use std::sync::mpsc::{channel, Sender};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Now {
    pub window: isize,
    pub layouts: Vec<Layout>,
    pub id: isize,
    pub sign: Option<&'static str>,
    pub refused: bool,
}

impl Now {
    pub fn layout(&self) -> Option<&Layout> {
        self.layouts.iter().find(|l| l.id == self.id)
    }
}

#[derive(Clone, Debug)]
pub enum Ask {
    Look(isize),
    Choose(isize, isize),
    Next(isize, i32),
}

fn language_id(language: &str) -> isize {
    match language {
        "en" => 0x0409,
        "zh" => 0x0804,
        "ja" => 0x0411,
        "ko" => 0x0412,
        "de" => 0x0407,
        "fr" => 0x040c,
        "es" => 0x0c0a,
        "ru" => 0x0419,
        "pl" => 0x0415,
        "pt" => 0x0416,
        "it" => 0x0410,
        "nl" => 0x0413,
        "tr" => 0x041f,
        "ar" => 0x0401,
        _ => 0x0409,
    }
}

fn locale_info() -> (String, String, String) {
    let raw = [std::env::var("LC_ALL"), std::env::var("LC_MESSAGES"), std::env::var("LANG")].into_iter().find_map(Result::ok).filter(|v| !v.is_empty()).unwrap_or_else(|| "en_US.UTF-8".into());
    let clean = raw.split('.').next().unwrap_or("en_US").split('@').next().unwrap_or("en_US").replace('-', "_");
    let mut parts = clean.split('_');
    let language = parts.next().unwrap_or("en").to_ascii_lowercase();
    let region = parts.next().unwrap_or("US").to_ascii_uppercase();
    let id = language_id(&language);
    (language, region, format!("{id:#x}"))
}

fn fallback_layouts() -> Vec<Layout> {
    let (language, region, _) = locale_info();
    let id = language_id(&language);
    let mut all = vec![Layout { id, language: language.clone(), region: region.clone(), name: format!("{language}-{region}"), short: String::new() }];
    label(&mut all);
    all
}

#[cfg(target_os = "macos")]
mod discover {
    use super::{label, language_id, Layout};
    use crate::soft::common::output;
    use std::collections::BTreeMap;
    use std::sync::{Mutex, OnceLock};

    static DISCOVERED: Mutex<Option<Vec<Layout>>> = Mutex::new(None);
    static LOADER: OnceLock<()> = OnceLock::new();

    pub(super) fn cached() -> Option<Vec<Layout>> {
        if LOADER.get().is_none() {
            LOADER.get_or_init(|| {
                crate::util::thread("keyboard-layouts", || {
                    if let Some((layouts, _)) = load() {
                        store(layouts);
                    }
                });
            });
        }
        DISCOVERED.lock().ok().and_then(|slot| slot.clone())
    }

    pub(super) fn store(layouts: Vec<Layout>) {
        if let Ok(mut slot) = DISCOVERED.lock() {
            *slot = Some(layouts);
        }
    }

    pub(super) fn load() -> Option<(Vec<Layout>, Option<isize>)> {
        let enabled = output("defaults", &["read", "com.apple.HIToolbox", "AppleEnabledInputSources"])?;
        let selected = output("defaults", &["read", "com.apple.HIToolbox", "AppleSelectedInputSources"]).unwrap_or_default();
        parse_hitoolbox(&enabled, &selected)
    }

    fn unquote(value: &str) -> String {
        let value = value.trim();
        let inner = if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') { &value[1..value.len() - 1] } else { value };
        let mut out = String::new();
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            } else {
                out.push(c);
            }
        }
        out
    }

    fn parse_entries(text: &str) -> Vec<BTreeMap<String, String>> {
        let mut entries = Vec::new();
        let mut current: Option<BTreeMap<String, String>> = None;
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line == "(" || line == ")" || line == ");" {
                continue;
            }
            if line == "{" {
                current = Some(BTreeMap::new());
                continue;
            }
            if line == "}" || line == "}," || line == "};" {
                if let Some(entry) = current.take() {
                    entries.push(entry);
                }
                continue;
            }
            let Some((key, value)) = line.trim_end_matches(';').split_once('=') else {
                continue;
            };
            if let Some(entry) = current.as_mut() {
                entry.insert(unquote(key), unquote(value));
            }
        }
        entries
    }

    fn source_key(entry: &BTreeMap<String, String>) -> Option<String> {
        match entry.get("InputSourceKind").map(String::as_str)? {
            "Keyboard Layout" => entry.get("KeyboardLayout Name").map(|name| format!("layout:{}", name.trim())),
            "Input Mode" => entry.get("Input Mode").or_else(|| entry.get("Bundle ID")).map(|mode| format!("mode:{}", mode.trim())),
            _ => None,
        }
    }

    fn locale_for_layout_name(name: &str) -> Option<(&'static str, &'static str)> {
        let lower = name.trim().to_ascii_lowercase();
        let has = |part: &str| lower.contains(part);
        let locale = if matches!(lower.as_str(), "abc" | "u.s." | "us" | "us international" | "u.s. international" | "dvorak" | "colemak")
            || lower.starts_with("u.s.")
            || lower.starts_with("us ")
            || has("united states")
        {
            ("en", "US")
        } else if has("british") || has("united kingdom") {
            ("en", "GB")
        } else if has("australian") {
            ("en", "AU")
        } else if has("canadian") && has("french") {
            ("fr", "CA")
        } else if has("canadian") {
            ("en", "CA")
        } else if has("swiss german") {
            ("de", "CH")
        } else if has("swiss french") {
            ("fr", "CH")
        } else if has("french") {
            ("fr", "FR")
        } else if has("german") {
            ("de", "DE")
        } else if has("austrian") {
            ("de", "AT")
        } else if has("spanish") || has("latin american") {
            ("es", "ES")
        } else if has("italian") {
            ("it", "IT")
        } else if has("brazilian") {
            ("pt", "BR")
        } else if has("portuguese") {
            ("pt", "PT")
        } else if has("russian") {
            ("ru", "RU")
        } else if has("polish") {
            ("pl", "PL")
        } else if has("dutch") {
            ("nl", "NL")
        } else if has("turkish") {
            ("tr", "TR")
        } else if has("arabic") {
            ("ar", "SA")
        } else if has("pinyin") || has("wubi") || has("shuangpin") || has("stroke") || has("simplified") && has("chinese") || has("chinese") && !has("traditional") {
            ("zh", "CN")
        } else if has("zhuyin") || has("cangjie") || has("traditional") || has("chinese") {
            ("zh", "TW")
        } else if has("japanese") || has("kana") || has("romaji") {
            ("ja", "JP")
        } else if has("korean") || has("2-set") {
            ("ko", "KR")
        } else {
            return None;
        };
        Some(locale)
    }

    fn locale_for_input_mode(bundle: &str, mode: &str) -> Option<(&'static str, &'static str, &'static str)> {
        let all = format!("{bundle} {mode}").to_ascii_lowercase();
        if all.contains("scim") || all.contains("pinyin") || all.contains("wubi") || all.contains("shuangpin") || all.contains("sogou") || all.contains("wetype") {
            Some(("zh", "CN", "Chinese (Simplified)"))
        } else if all.contains("tcim") || all.contains("zhuyin") || all.contains("cangjie") || all.contains("traditional") {
            Some(("zh", "TW", "Chinese (Traditional)"))
        } else if all.contains("japanese") || all.contains("japan") || all.contains("kotoeri") {
            Some(("ja", "JP", "Japanese"))
        } else if all.contains("korean") || all.contains("korea") {
            Some(("ko", "KR", "Korean"))
        } else {
            None
        }
    }

    fn source_layout(entry: &BTreeMap<String, String>, slot: usize) -> Option<(Layout, String)> {
        let kind = entry.get("InputSourceKind").map(String::as_str)?;
        let key = source_key(entry)?;
        let (language, region, name) = match kind {
            "Keyboard Layout" => {
                let name = entry.get("KeyboardLayout Name")?.trim();
                if name.is_empty() {
                    return None;
                }
                let (language, region) = locale_for_layout_name(name)?;
                (language, region, name.to_string())
            }
            "Input Mode" => {
                let mode = entry.get("Input Mode").or_else(|| entry.get("Bundle ID"))?.trim();
                let bundle = entry.get("Bundle ID").map_or("", String::as_str);
                let (language, region, name) = locale_for_input_mode(bundle, mode)?;
                (language, region, name.to_string())
            }
            _ => return None,
        };
        let id = language_id(language) | ((slot as isize) << 16);
        Some((Layout { id, language: language.to_string(), region: region.to_string(), name, short: String::new() }, key))
    }

    pub(super) fn parse_hitoolbox(enabled: &str, selected: &str) -> Option<(Vec<Layout>, Option<isize>)> {
        let mut layouts = Vec::new();
        let mut keys = Vec::new();
        for entry in parse_entries(enabled) {
            let slot = layouts.len();
            if let Some((layout, key)) = source_layout(&entry, slot) {
                layouts.push(layout);
                keys.push(key);
            }
        }
        if layouts.is_empty() {
            return None;
        }
        label(&mut layouts);
        let selected_key = parse_entries(selected).into_iter().find_map(|entry| source_key(&entry));
        let selected = selected_key.and_then(|key| keys.iter().position(|candidate| *candidate == key)).map(|index| layouts[index].id);
        Some((layouts, selected))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const ENABLED: &str = r#"(
        {
        InputSourceKind = "Keyboard Layout";
        "KeyboardLayout ID" = 252;
        "KeyboardLayout Name" = ABC;
    },
        {
        "Bundle ID" = "com.apple.inputmethod.SCIM";
        "Input Mode" = "com.apple.inputmethod.SCIM.ITABC";
        InputSourceKind = "Input Mode";
    },
        {
        "Bundle ID" = "com.apple.CharacterPaletteIM";
        InputSourceKind = "Non Keyboard Input Method";
    },
        {
        InputSourceKind = "Keyboard Layout";
        "KeyboardLayout Name" = "British";
    },
        {
        InputSourceKind = "Keyboard Layout";
        "KeyboardLayout Name" = "Pinyin - Simplified";
    }
)"#;

        #[test]
        fn defaults_entries_are_parsed() {
            let entries = parse_entries(ENABLED);
            assert_eq!(entries.len(), 5);
            assert_eq!(entries[0].get("InputSourceKind").map(String::as_str), Some("Keyboard Layout"));
            assert_eq!(entries[0].get("KeyboardLayout Name").map(String::as_str), Some("ABC"));
            assert_eq!(entries[0].get("KeyboardLayout ID").map(String::as_str), Some("252"));
            assert_eq!(entries[1].get("Input Mode").map(String::as_str), Some("com.apple.inputmethod.SCIM.ITABC"));
        }

        #[test]
        fn input_sources_become_unique_layouts_in_os_order() {
            let selected = r#"(
        {
        "Bundle ID" = "com.apple.inputmethod.SCIM";
        "Input Mode" = "com.apple.inputmethod.SCIM.ITABC";
        InputSourceKind = "Input Mode";
    }
)"#;
            let (layouts, selected) = parse_hitoolbox(ENABLED, selected).unwrap();
            assert_eq!(layouts.len(), 4);
            assert_eq!(layouts.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), ["ABC", "Chinese (Simplified)", "British", "Pinyin - Simplified"]);
            assert_eq!(layouts.iter().map(|l| (l.language.as_str(), l.region.as_str())).collect::<Vec<_>>(), [("en", "US"), ("zh", "CN"), ("en", "GB"), ("zh", "CN")]);
            assert_eq!(layouts[1].id, language_id("zh") | 0x1_0000);
            assert_eq!(layouts[2].id, language_id("en") | 0x2_0000);
            assert_eq!(layouts.iter().map(|l| l.id).collect::<std::collections::HashSet<_>>().len(), 4);
            assert_eq!(selected, Some(layouts[1].id));
            assert_eq!(layouts.iter().map(|l| l.short.as_str()).collect::<Vec<_>>(), ["US", "ZH", "UK", "ZH²"]);
        }

        #[test]
        fn unknown_or_empty_sources_fall_back() {
            assert_eq!(parse_hitoolbox("(\n)", ""), None);
            let only_modes = r#"(
        {
        InputSourceKind = "Keyboard Layout";
        "KeyboardLayout Name" = "Klingon";
    },
        {
        InputSourceKind = "Non Keyboard Input Method";
    }
)"#;
            assert_eq!(parse_hitoolbox(only_modes, ""), None);
            let selected_missing = parse_hitoolbox(ENABLED, "(\n{ InputSourceKind = \"Input Mode\"; \"Input Mode\" = \"com.tencent.inputmethod.wetype.pinyin\"; }\n)").unwrap();
            assert_eq!(selected_missing.1, None);
        }
    }
}

#[cfg(target_os = "macos")]
fn load_layouts() -> (Vec<Layout>, Option<isize>) {
    let loaded = discover::load();
    if let Some((layouts, selected)) = loaded {
        discover::store(layouts.clone());
        return (layouts, selected);
    }
    (fallback_layouts(), None)
}

#[cfg(not(target_os = "macos"))]
fn load_layouts() -> (Vec<Layout>, Option<isize>) {
    (fallback_layouts(), None)
}

pub fn ids() -> Vec<isize> {
    #[cfg(target_os = "macos")]
    {
        if let Some(layouts) = discover::cached() {
            return layouts.into_iter().map(|l| l.id).collect();
        }
    }
    fallback_layouts().into_iter().map(|l| l.id).collect()
}

fn build(window: isize, layouts: Vec<Layout>, selected: Option<isize>) -> Now {
    let id = selected.filter(|id| layouts.iter().any(|l| l.id == *id)).unwrap_or_else(|| layouts.first().map_or(0, |l| l.id));
    Now { window, layouts, id, sign: None, refused: false }
}

pub fn start(post: Post<Now>) -> Sender<Ask> {
    let (tx, rx) = channel();
    crate::util::thread("keyboard", move || {
        let (layouts, selected) = load_layouts();
        let mut now = build(0, layouts, selected);
        post(now.clone());
        while let Ok(ask) = rx.recv() {
            let mut refused = false;
            match ask {
                Ask::Look(window) => now.window = window,
                Ask::Choose(window, id) => {
                    now.window = window;
                    if now.layouts.iter().any(|l| l.id == id) {
                        now.id = id;
                    }
                    refused = true;
                }
                Ask::Next(window, by) => {
                    now.window = window;
                    let ids: Vec<isize> = now.layouts.iter().map(|l| l.id).collect();
                    if !ids.is_empty() {
                        let at = ids.iter().position(|id| *id == now.id).unwrap_or(0) as i32;
                        let next = (at + by).rem_euclid(ids.len() as i32) as usize;
                        now.id = ids[next];
                    }
                    refused = true;
                }
            }
            now.refused = refused;
            post(now.clone());
        }
    });
    tx
}
