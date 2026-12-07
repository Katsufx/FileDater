use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::i18n::Language;

#[derive(Serialize, Deserialize, Clone)]
pub struct Config {
    #[serde(default)]
    pub favorites: Vec<PathBuf>,
    #[serde(default = "default_volume")]
    pub volume: f32,
    /// Nom du dernier rapport de crash déjà lu, pour ne pas réafficher le bandeau.
    #[serde(default)]
    pub last_seen_crash: Option<String>,
    /// L'utilisateur ne veut plus voir la proposition d'installer FFmpeg.
    #[serde(default)]
    pub ffmpeg_prompt_dismissed: bool,
    /// Langue choisie. `None` = détection Windows au premier lancement.
    #[serde(default)]
    pub language: Option<Language>,
}

fn default_volume() -> f32 {
    0.8
}

impl Default for Config {
    fn default() -> Self {
        Self {
            favorites: Vec::new(),
            volume: default_volume(),
            last_seen_crash: None,
            ffmpeg_prompt_dismissed: false,
            language: None,
        }
    }
}

/// Dossier de données de l'application (`%APPDATA%\FileDater` sous Windows,
/// `~/.config/FileDater` sous Linux).
pub fn app_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("FileDater")
}

fn config_path() -> PathBuf {
    app_dir().join("config.json")
}

pub fn load() -> Config {
    std::fs::read_to_string(config_path())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save(config: &Config) {
    let path = config_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(text) = serde_json::to_string_pretty(config) {
        // Écriture atomique : un plantage en cours d'écriture ne doit pas
        // laisser un config.json tronqué (load() retomberait sur les défauts).
        // `rename` remplace la destination, y compris sous Windows.
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, text).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_config_without_ffmpeg_flag_still_loads() {
        let config: Config =
            serde_json::from_str(r#"{"favorites":[],"volume":0.5,"last_seen_crash":null}"#)
                .expect("ancienne configuration");

        assert_eq!(config.volume, 0.5);
        assert!(!config.ffmpeg_prompt_dismissed);
    }

    #[test]
    fn ffmpeg_choice_is_persisted() {
        let config = Config {
            ffmpeg_prompt_dismissed: true,
            ..Config::default()
        };
        let text = serde_json::to_string(&config).expect("sérialisation");
        let parsed: Config = serde_json::from_str(&text).expect("relecture");

        assert!(parsed.ffmpeg_prompt_dismissed);
    }
}
