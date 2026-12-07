use serde::{Deserialize, Serialize};

/// Langues proposées par FileDater.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    Fr,
    En,
    Es,
}

impl Language {
    pub const ALL: [Language; 3] = [Language::Fr, Language::En, Language::Es];

    /// Code court utilisé dans l'interface.
    pub fn code(self) -> &'static str {
        match self {
            Language::Fr => "FR",
            Language::En => "EN",
            Language::Es => "ES",
        }
    }

    /// Nom affiché dans le sélecteur.
    pub fn label(self) -> &'static str {
        match self {
            Language::Fr => "Français",
            Language::En => "English",
            Language::Es => "Español",
        }
    }

    /// Choisit la variante correspondant à la langue.
    pub fn pick<'a>(self, fr: &'a str, en: &'a str, es: &'a str) -> &'a str {
        match self {
            Language::Fr => fr,
            Language::En => en,
            Language::Es => es,
        }
    }

    /// Détecte la langue de Windows, avec repli sur la variable `LANG`,
    /// puis sur le français.
    pub fn detect() -> Self {
        #[cfg(windows)]
        if let Some(language) = windows_language() {
            return language;
        }

        if let Some(language) = env_language() {
            return language;
        }

        Language::Fr
    }
}

fn from_locale(locale: &str) -> Option<Language> {
    let locale = locale.trim().to_ascii_lowercase();
    let primary = locale
        .split(['-', '_', '.', ':'])
        .next()
        .unwrap_or_default();

    match primary {
        "fr" => Some(Language::Fr),
        "en" => Some(Language::En),
        "es" => Some(Language::Es),
        _ => None,
    }
}

fn env_language() -> Option<Language> {
    ["LANG", "LC_ALL", "LC_MESSAGES"]
        .iter()
        .find_map(|name| std::env::var(name).ok())
        .and_then(|locale| from_locale(&locale))
}

#[cfg(windows)]
fn windows_language() -> Option<Language> {
    #[link(name = "kernel32")]
    extern "system" {
        /// Langue de l'interface utilisateur définie dans Windows.
        fn GetUserDefaultUILanguage() -> u16;
    }

    // Les 10 bits de poids faible contiennent la langue primaire (LANGID).
    let lang_id = unsafe { GetUserDefaultUILanguage() };
    match lang_id & 0x03ff {
        0x0c => Some(Language::Fr),
        0x09 => Some(Language::En),
        0x0a => Some(Language::Es),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_prefixes_are_recognized() {
        assert_eq!(from_locale("fr-FR"), Some(Language::Fr));
        assert_eq!(from_locale("en_US.UTF-8"), Some(Language::En));
        assert_eq!(from_locale("es-ES"), Some(Language::Es));
        assert_eq!(from_locale("de-DE"), None);
    }

    #[test]
    fn language_picks_the_right_variant() {
        assert_eq!(Language::Fr.pick("oui", "yes", "sí"), "oui");
        assert_eq!(Language::En.pick("oui", "yes", "sí"), "yes");
        assert_eq!(Language::Es.pick("oui", "yes", "sí"), "sí");
    }

    #[test]
    fn language_serializes_as_a_short_code() {
        assert_eq!(serde_json::to_string(&Language::Fr).unwrap(), "\"fr\"");
        assert_eq!(
            serde_json::from_str::<Language>("\"es\"").unwrap(),
            Language::Es
        );
    }
}
