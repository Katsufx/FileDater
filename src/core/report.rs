//! Rapports d'erreurs et de crash.
//!
//! Tout reste local : `%APPDATA%\FileDater\reports\` sous Windows,
//! `~/.config/FileDater/reports` sous Linux.
//! Aucun contenu de fichier n'est enregistré, uniquement des chemins et des messages.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use chrono::Local;

use crate::i18n::Language;

static ERRORS: Mutex<Vec<String>> = Mutex::new(Vec::new());
static LANGUAGE: Mutex<Language> = Mutex::new(Language::Fr);

/// Mémorise la langue utilisée pour les messages générés hors de l'interface
/// (rapports de crash notamment).
pub fn set_language(lang: Language) {
    if let Ok(mut current) = LANGUAGE.lock() {
        *current = lang;
    }
}

fn language() -> Language {
    LANGUAGE.lock().map(|lang| *lang).unwrap_or_default()
}

pub struct CrashInfo {
    pub file_name: String,
    pub body: String,
}

fn reports_dir() -> PathBuf {
    crate::core::config::app_dir().join("reports")
}

fn ensure_dir() -> Option<PathBuf> {
    let dir = reports_dir();
    fs::create_dir_all(&dir).ok().map(|_| dir)
}

fn stamp() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

pub fn session_started() -> &'static str {
    static STARTED: OnceLock<String> = OnceLock::new();
    STARTED
        .get_or_init(|| Local::now().format("%Y-%m-%d %H:%M:%S").to_string())
        .as_str()
}

/// Enregistre une erreur non fatale dans le journal de session.
pub fn note_error(context: &str, message: &str) {
    let line = format!("[{}] {context} : {message}", stamp());

    if let Ok(mut errors) = ERRORS.lock() {
        errors.push(line.clone());
        // On garde les 200 dernières erreurs en mémoire.
        if errors.len() > 200 {
            let excess = errors.len() - 200;
            errors.drain(0..excess);
        }
    }

    if let Some(dir) = ensure_dir() {
        let path = dir.join("activity.log");
        // Journal borné : au-delà d'1 Mio on repart de zéro.
        const LOG_LIMIT: u64 = 1024 * 1024;
        if fs::metadata(&path)
            .map(|meta| meta.len() > LOG_LIMIT)
            .unwrap_or(false)
        {
            let _ = fs::remove_file(&path);
        }
        if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
            use std::io::Write as _;
            let _ = writeln!(file, "{line}");
        }
    }
}

pub fn recent_errors(limit: usize) -> Vec<String> {
    ERRORS
        .lock()
        .map(|errors| {
            let start = errors.len().saturating_sub(limit);
            errors[start..].to_vec()
        })
        .unwrap_or_default()
}

/// Cherche le dernier rapport de crash non encore acquitté.
pub fn check_crash(last_seen: Option<&str>, lang: Language) -> Option<CrashInfo> {
    let dir = reports_dir();
    let entries = fs::read_dir(dir).ok()?;

    let mut candidates: Vec<(String, PathBuf)> = entries
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("crash-") && name.ends_with(".txt") {
                Some((name, entry.path()))
            } else {
                None
            }
        })
        .collect();

    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    let (file_name, path) = candidates.into_iter().next()?;

    if last_seen == Some(file_name.as_str()) {
        return None;
    }

    let unreadable = lang
        .pick(
            "Rapport illisible.",
            "Report unreadable.",
            "Informe ilegible.",
        )
        .to_string();
    let mut body = fs::read_to_string(path).unwrap_or(unreadable);
    const MAX_CHARS: usize = 16_000;
    if body.chars().count() > MAX_CHARS {
        body = body.chars().take(MAX_CHARS).collect::<String>();
        body.push_str(lang.pick(
            "\n… (rapport tronqué)",
            "\n… (report truncated)",
            "\n… (informe truncado)",
        ));
    }

    Some(CrashInfo { file_name, body })
}

fn write_crash(body: &str) -> Option<PathBuf> {
    let dir = ensure_dir()?;
    // Les millisecondes évitent d'écraser deux plantages dans la même seconde.
    let name = format!("crash-{}.txt", Local::now().format("%Y%m%d-%H%M%S-%3f"));
    let path = dir.join(name);
    let _ = fs::write(&path, body);
    prune_crashes(&dir, 20);
    Some(path)
}

/// Ne conserve que les `keep` rapports les plus récents.
fn prune_crashes(dir: &Path, keep: usize) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().starts_with("crash-"))
                .unwrap_or(false)
        })
        .collect();

    if files.len() <= keep {
        return;
    }
    files.sort();
    for path in &files[..files.len() - keep] {
        let _ = fs::remove_file(path);
    }
}

/// Installe un hook de panique qui écrit un rapport lisible avant de rendre la main.
pub fn install_panic_hook() {
    let previous = std::panic::take_hook();

    std::panic::set_hook(Box::new(move |info| {
        let lang = language();
        let unknown = lang.pick(
            "emplacement inconnu",
            "unknown location",
            "ubicación desconocida",
        );
        let location = info
            .location()
            .map(|location| format!("{}:{}", location.file(), location.line()))
            .unwrap_or_else(|| unknown.to_string());

        let message = if let Some(text) = info.payload().downcast_ref::<&str>() {
            (*text).to_string()
        } else if let Some(text) = info.payload().downcast_ref::<String>() {
            text.clone()
        } else {
            lang.pick(
                "panique sans message",
                "panic without a message",
                "pánico sin mensaje",
            )
            .to_string()
        };

        let backtrace = std::backtrace::Backtrace::force_capture();

        let body = format!(
            "FileDater {version}\n\
             {developed}\n\
             {report} — {stamp}\n\
             {system} : {os} {arch}\n\
             {started_label} : {started}\n\
             {location_label} : {location}\n\
             {message_label} : {message}\n\
             \n\
             --- {trace} ---\n\
             {backtrace}\n",
            version = env!("CARGO_PKG_VERSION"),
            developed = lang.pick(
                "Développé par Katsu",
                "Developed by Katsu",
                "Desarrollado por Katsu"
            ),
            report = lang.pick("Rapport de crash", "Crash report", "Informe de fallo"),
            stamp = Local::now().format("%Y-%m-%d %H:%M:%S"),
            system = lang.pick("Système", "System", "Sistema"),
            os = std::env::consts::OS,
            arch = std::env::consts::ARCH,
            started_label = lang.pick("Début de session", "Session start", "Inicio de sesión"),
            started = session_started(),
            location_label = lang.pick("Emplacement", "Location", "Ubicación"),
            message_label = lang.pick("Message", "Message", "Mensaje"),
            trace = lang.pick("Trace", "Trace", "Traza"),
        );

        let _ = write_crash(&body);
        eprintln!("{body}");
        previous(info);
    }));
}

/// Ouvre le dossier des rapports dans l'Explorateur Windows.
pub fn open_reports_folder() -> bool {
    let dir = match ensure_dir() {
        Some(dir) => dir,
        None => return false,
    };

    crate::core::platform::open_path(&dir)
}
