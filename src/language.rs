use std::sync::OnceLock;

#[path = "translations.rs"]
mod translations;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Language {
    Auto,
    German,
    English,
    Spanish,
    French,
}

thread_local! {
    static CHOICE: std::cell::Cell<Language> = const { std::cell::Cell::new(Language::Auto) };
}

impl Language {
    pub const ALL: [Self; 5] = [
        Self::Auto,
        Self::German,
        Self::English,
        Self::French,
        Self::Spanish,
    ];

    fn resolved(self) -> Self {
        static SYSTEM: OnceLock<Language> = OnceLock::new();
        if self == Self::Auto {
            *SYSTEM.get_or_init(system_language)
        } else {
            self
        }
    }

    pub fn preference() -> Self {
        CHOICE.get()
    }

    pub fn activate(self) {
        CHOICE.set(self);
    }

    pub fn label(self) -> String {
        match self {
            Self::Auto => format!(
                "{} · {}",
                tr("Automatic", "Automatisch"),
                self.resolved().label()
            ),
            Self::German => "Deutsch".into(),
            Self::English => "English".into(),
            Self::French => "Français".into(),
            Self::Spanish => "Español".into(),
        }
    }
}

fn system_language() -> Language {
    let locale =
        std::fs::read_to_string(crate::look::config().join("plasma-localerc")).unwrap_or_default();
    let setting = |key| {
        locale
            .lines()
            .find_map(|line| line.strip_prefix(key))
            .unwrap_or("")
    };
    let env = |key| std::env::var(key).unwrap_or_default();
    preferred_language([
        env("LANGUAGE").as_str(),
        env("LC_ALL").as_str(),
        env("LC_MESSAGES").as_str(),
        setting("LANGUAGE="),
        env("LANG").as_str(),
        setting("LANG="),
    ])
}

pub(crate) fn preferred_language<'a>(locales: impl IntoIterator<Item = &'a str>) -> Language {
    for value in locales {
        for locale in value.split(':') {
            let code = locale
                .trim()
                .split(['_', '-', '.', '@'])
                .next()
                .unwrap_or_default();
            match code.to_ascii_lowercase().as_str() {
                "de" => return Language::German,
                "en" => return Language::English,
                "es" => return Language::Spanish,
                "fr" => return Language::French,
                "c" | "posix" | "" => continue,
                _ if value.contains(':') => continue,
                _ => return Language::English,
            }
        }
        if value.contains(':') {
            break;
        }
    }
    Language::English
}

pub(crate) fn tr(en: &'static str, de: &'static str) -> &'static str {
    match Language::preference().resolved() {
        Language::German => de,
        Language::French => translations::translation(en).map_or(en, |t| t.0),
        Language::Spanish => translations::translation(en).map_or(en, |t| t.1),
        _ => en,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interface_has_french_and_spanish_translations() {
        for key in [
            "Settings",
            "Language",
            "Automatic",
            "Apply layout…",
            "With icon gap",
            "Icon gap",
            "Mosaic",
            "Back to editor",
            "Check again",
            "KZones verification failed",
            "Install Tily_VLE",
        ] {
            let (fr, es) = translations::translation(key)
                .unwrap_or_else(|| panic!("Missing translation for {key}"));
            assert!(!fr.is_empty() && !es.is_empty());
        }
    }
}
