//! Locale selection and translation lookup for the app, CLI and MCP server.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

use serde_json::Value;

const FALLBACK: &str = "en-US";
const RTL_LANGUAGES: [&str; 4] = ["ar", "he", "fa", "ur"];

/// One locale file.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct LocaleFile {
    /// The language's own name ("Italiano").
    pub original_name: String,
    /// Its English name ("Italian").
    pub eng_name: String,
    pub labels: HashMap<String, String>,
}

impl LocaleFile {
    pub fn from_json(text: &str) -> Option<Self> {
        let Value::Object(o) = serde_json::from_str(text.trim_start_matches('\u{FEFF}')).ok()? else { return None };
        let text = |key: &str| o.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        let labels = match o.get("labels") {
            None | Some(Value::Null) => HashMap::new(),
            Some(Value::Object(l)) => {
                l.iter().map(|(k, v)| v.as_str().map(|v| (k.clone(), v.to_string()))).collect::<Option<_>>()?
            }
            Some(_) => return None,
        };
        Some(Self { original_name: text("originalName"), eng_name: text("engName"), labels })
    }
}

/// The locale in use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedLocale {
    pub code: String,
    pub labels: HashMap<String, String>,
    pub rtl: bool,
}

impl ResolvedLocale {
    /// A label, or the key itself when no file has it.
    pub fn text<'a>(&'a self, key: &'a str) -> &'a str { self.labels.get(key).map_or(key, String::as_str) }

    /// A label with its `{name}` placeholders filled; unknown placeholders stay as written.
    pub fn format(&self, key: &str, vars: &[(&str, &str)]) -> String { fill(self.text(key), vars) }
}

/// Replaces `{name}` (name = letters, digits, `_`) with its value from `vars`.
pub fn fill(template: &str, vars: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let name_len = after.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(after.len());
        let name = &after[..name_len];
        match (name.is_empty(), after[name_len..].starts_with('}'), vars.iter().find(|(k, _)| *k == name)) {
            (false, true, Some((_, value))) => {
                out.push_str(value);
                rest = &after[name_len + 1..];
            }
            _ => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Every readable locale file, by code.
#[derive(Clone, Debug)]
pub struct Locales {
    /// Sorted by code, ignoring case (the C# `SortedDictionary` with `OrdinalIgnoreCase`).
    files: Vec<(String, LocaleFile)>,
}

impl Locales {
    /// Loads `dir\*.json`, skipping broken files (returned by name). `None` when none could be read.
    pub fn load(dir: &Path) -> Option<(Self, Vec<String>)> {
        let mut skipped = Vec::new();
        let mut files = BTreeMap::new();
        for entry in fs::read_dir(dir).ok()?.flatten() {
            let path = entry.path();
            if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("json")) {
                continue;
            }
            let Some(code) = path.file_stem().and_then(|s| s.to_str()) else { continue };
            match fs::read_to_string(&path).ok().as_deref().and_then(LocaleFile::from_json) {
                Some(file) => {
                    files.insert(code.to_ascii_lowercase(), (code.to_string(), file));
                }
                None => skipped.push(path.display().to_string()),
            }
        }
        Self::from_files(files.into_values()).map(|l| (l, skipped))
    }

    pub fn from_files(files: impl IntoIterator<Item = (String, LocaleFile)>) -> Option<Self> {
        let mut files: Vec<_> = files.into_iter().collect();
        files.sort_by_key(|(code, _)| code.to_ascii_lowercase());
        files.dedup_by_key(|(code, _)| code.to_ascii_lowercase());
        (!files.is_empty()).then_some(Self { files })
    }

    /// The installed locales, sorted by code.
    pub fn files(&self) -> impl Iterator<Item = (&str, &LocaleFile)> { self.files.iter().map(|(c, f)| (c.as_str(), f)) }

    fn get(&self, code: &str) -> Option<&(String, LocaleFile)> { self.files.iter().find(|(c, _)| c.eq_ignore_ascii_case(code)) }

    /// `choice` is "system" or a code; `system_language` is the Windows display language
    /// ("it-IT"), used for "system".
    pub fn resolve(&self, choice: &str, system_language: &str) -> ResolvedLocale {
        let choice = choice.trim();
        let wanted = if choice.is_empty() || choice.eq_ignore_ascii_case("system") { system_language } else { choice };
        let wanted = wanted.replace('_', "-").to_ascii_lowercase();
        let (code, file) = self.pick(&wanted);
        let mut labels = file.labels.clone();
        for fallback in [primary_locale(&wanted), Some(FALLBACK)].into_iter().flatten() {
            if let Some((_, source)) = self.get(fallback).filter(|_| !code.eq_ignore_ascii_case(fallback)) {
                for (key, value) in &source.labels {
                    labels.entry(key.clone()).or_insert_with(|| value.clone());
                }
            }
        }
        let rtl = RTL_LANGUAGES.iter().any(|l| subtag(code).eq_ignore_ascii_case(l));
        ResolvedLocale { code: code.clone(), labels, rtl }
    }

    fn pick(&self, wanted: &str) -> &(String, LocaleFile) {
        let first_with = |language: &str| self.files.iter().find(|(c, _)| subtag(c).eq_ignore_ascii_case(language));
        (!wanted.is_empty())
            .then(|| self.get(wanted)
                .or_else(|| primary_locale(wanted).and_then(|primary| self.get(primary)))
                .or_else(|| first_with(subtag(wanted))))
            .flatten()
            .or_else(|| self.get(FALLBACK))
            .or_else(|| first_with("en"))
            .unwrap_or(&self.files[0])
    }
}

fn subtag(code: &str) -> &str { code.split_once('-').map_or(code, |(l, _)| l) }

fn primary_locale(code: &str) -> Option<&'static str> {
    let mut parts = code.split('-');
    match parts.next()? {
        "en" => Some("en-US"),
        "es" => Some("es-ES"),
        "fr" => Some("fr-FR"),
        "zh" => match parts.next() {
            Some("hant" | "tw" | "hk" | "mo") => Some("zh-TW"),
            _ => Some("zh-CN"),
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo_locales() -> Locales {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../wair-app/locales");
        let (locales, skipped) = Locales::load(&dir).expect("repo locales");
        assert!(skipped.is_empty(), "{skipped:?}");
        locales
    }

    #[test]
    fn loads_every_repo_locale_sorted() {
        let l = repo_locales();
        let codes: Vec<_> = l.files().map(|(c, _)| c).collect();
        assert_eq!(codes.len(), 54);
        let mut sorted = codes.clone();
        sorted.sort_by_key(|c| c.to_ascii_lowercase());
        assert_eq!(codes, sorted);
        assert_eq!(l.get("it-it").unwrap().1.eng_name, "Italian");
    }

    #[test]
    fn picks_like_the_csharp_app() {
        let l = repo_locales();
        assert_eq!(l.resolve("it-IT", "en-US").code, "it-IT");
        assert_eq!(l.resolve("system", "it-CH").code, "it-IT");
        assert_eq!(l.resolve("system", "de-AT").code, "de-DE");
        assert_eq!(l.resolve("xx-YY", "it-IT").code, "en-US");
        assert_eq!(l.resolve("system", "").code, "en-US");
        assert_eq!(l.resolve("EN-gb", "").code, "en-GB");
        assert!(l.resolve("ar-SA", "").rtl);
        assert!(l.resolve("he-IL", "").rtl);
        assert!(!l.resolve("it-IT", "").rtl);
    }

    #[test]
    fn regional_variants_keep_their_labels_and_fill_gaps_in_the_same_language() {
        let locales = repo_locales();
        for (choice, primary) in [
            ("en", "en-US"), ("zh", "zh-CN"), ("zh-Hans", "zh-CN"), ("zh-Hant-HK", "zh-TW"), ("zh_HK", "zh-TW"),
            ("ja", "ja-JP"), ("ko", "ko-KR"), ("de-AT", "de-DE"), ("fr", "fr-FR"), ("fr-CA", "fr-FR"),
            ("es", "es-ES"), ("es-419", "es-ES"), ("it-CH", "it-IT"),
        ] {
            let resolved = locales.resolve("system", choice);
            let source = &locales.get(primary).unwrap().1;
            for key in ["cli.help.title", "mcp.instructions"] {
                assert_eq!(resolved.text(key), source.labels[key], "{choice}: {key}");
            }
        }
        assert_eq!(locales.resolve("fr-CA", "").code, "fr-CA");
    }

    #[test]
    fn missing_labels_fall_back_to_english_then_the_key() {
        let file = |labels: &[(&str, &str)]| LocaleFile {
            labels: labels.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
            ..LocaleFile::default()
        };
        let l = Locales::from_files([
            ("en-US".to_string(), file(&[("a", "A"), ("b", "B")])),
            ("it-IT".to_string(), file(&[("a", "Ä")])),
        ])
        .unwrap();
        let it = l.resolve("it-IT", "");
        assert_eq!(it.text("a"), "Ä");
        assert_eq!(it.text("b"), "B");
        assert_eq!(it.text("c.missing"), "c.missing");
    }

    #[test]
    fn without_english_falls_back_to_the_first_file() {
        let l = Locales::from_files([("ja-JP".into(), LocaleFile::default()), ("fr-FR".into(), LocaleFile::default())]).unwrap();
        assert_eq!(l.resolve("xx", "").code, "fr-FR");
        let l = Locales::from_files([("ja-JP".into(), LocaleFile::default()), ("en-GB".into(), LocaleFile::default())]).unwrap();
        assert_eq!(l.resolve("xx", "").code, "en-GB");
    }

    #[test]
    fn fills_placeholders() {
        assert_eq!(fill("{name} at {pct}%", &[("name", "Pods"), ("pct", "80")]), "Pods at 80%");
        assert_eq!(fill("{unknown} {x", &[("x", "1")]), "{unknown} {x");
        assert_eq!(fill("{} {{a}}", &[("a", "1")]), "{} {1}");
        assert_eq!(fill("no vars", &[]), "no vars");
    }

    #[test]
    fn rejects_files_that_are_not_locales() {
        assert!(LocaleFile::from_json("[]").is_none());
        assert!(LocaleFile::from_json(r#"{"labels": {"a": 1}}"#).is_none());
        let f = LocaleFile::from_json("\u{FEFF}{\"originalName\":\"Italiano\",\"labels\":{\"a\":\"b\"}}").unwrap();
        assert_eq!(f.original_name, "Italiano");
        assert_eq!(f.labels["a"], "b");
    }
}
