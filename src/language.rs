use std::sync::OnceLock;

pub(crate) fn prefers_german<'a>(locales: impl IntoIterator<Item = &'a str>) -> bool {
    for value in locales {
        for locale in value.split(':') {
            let code = locale
                .trim()
                .split(['_', '-', '.', '@'])
                .next()
                .unwrap_or_default();
            if code.eq_ignore_ascii_case("de") {
                return true;
            }
            if code.eq_ignore_ascii_case("en") {
                return false;
            }
            if !code.is_empty() && code != "C" && code != "POSIX" && !value.contains(':') {
                return false;
            }
        }
        if value.contains(':') {
            return false;
        }
    }
    false
}

pub(crate) fn german() -> bool {
    static GERMAN: OnceLock<bool> = OnceLock::new();
    *GERMAN.get_or_init(|| {
        let locale = std::fs::read_to_string(crate::look::config().join("plasma-localerc"))
            .unwrap_or_default();
        let setting = |key| {
            locale
                .lines()
                .find_map(|line| line.strip_prefix(key))
                .unwrap_or("")
        };
        let env = |key| std::env::var(key).unwrap_or_default();
        prefers_german([
            env("LANGUAGE").as_str(),
            env("LC_ALL").as_str(),
            env("LC_MESSAGES").as_str(),
            setting("LANGUAGE="),
            env("LANG").as_str(),
            setting("LANG="),
        ])
    })
}

pub(crate) fn tr(en: &'static str, de: &'static str) -> &'static str {
    if german() { de } else { en }
}
