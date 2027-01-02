use std::sync::OnceLock;

use wair_core::locale::{LocaleFile, Locales, ResolvedLocale};
use wair_core::settings::SettingsStore;

static LOCALE: OnceLock<ResolvedLocale> = OnceLock::new();

fn bundled_locales() -> Locales {
    let files = [
        ("en-US", include_str!("../../wair-app/locales/en-US.json")),
        ("zh-CN", include_str!("../../wair-app/locales/zh-CN.json")),
        ("zh-TW", include_str!("../../wair-app/locales/zh-TW.json")),
        ("ja-JP", include_str!("../../wair-app/locales/ja-JP.json")),
        ("ko-KR", include_str!("../../wair-app/locales/ko-KR.json")),
        ("de-DE", include_str!("../../wair-app/locales/de-DE.json")),
        ("fr-FR", include_str!("../../wair-app/locales/fr-FR.json")),
        ("es-ES", include_str!("../../wair-app/locales/es-ES.json")),
        ("it-IT", include_str!("../../wair-app/locales/it-IT.json")),
    ];
    Locales::from_files(files.into_iter().map(|(code, json)| {
        (code.to_owned(), LocaleFile::from_json(json).expect("valid bundled locale"))
    }))
    .expect("bundled locales")
}

pub fn init(choice: Option<&str>) {
    LOCALE.get_or_init(|| {
        let language = choice
            .map(str::to_owned)
            .or_else(|| std::env::var("WAIR_LANG").ok().filter(|value| !value.trim().is_empty()))
            .or_else(SettingsStore::preferred_language)
            .unwrap_or_else(|| "system".into());
        bundled_locales().resolve(&language, &wair_win::language::user_ui_language())
    });
}

pub fn t(key: &str) -> String {
    LOCALE.get().map_or(key, |locale| locale.text(key)).to_owned()
}

pub fn tf(key: &str, vars: &[(&str, &str)]) -> String {
    wair_core::locale::fill(&t(key), vars)
}

#[cfg(test)]
mod tests {
    fn fields(text: &str) -> Vec<&str> {
        let mut names: Vec<_> = text.split('{').skip(1).filter_map(|part| part.split_once('}').map(|(name, _)| name)).collect();
        names.sort_unstable();
        names
    }

    #[test]
    fn bundled_locales_cover_the_same_labels() {
        let locales = super::bundled_locales();
        let english = locales.resolve("en", "");
        assert_eq!(locales.files().count(), 9);
        for (code, file) in locales.files() {
            assert_eq!(file.labels.len(), english.labels.len(), "{code}");
            for (key, source) in &english.labels {
                let text = file.labels.get(key).expect("missing translation");
                assert!(!text.trim().is_empty(), "{code}: {key}");
                assert_eq!(fields(text), fields(source), "{code}: {key}");
            }
        }
    }
}
