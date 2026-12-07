//! Petites différences entre Windows, Linux et macOS.
//!
//! Le reste du code reste portable : ce module centralise le nom du binaire
//! FFmpeg, l'ouverture de fichiers ou d'URL et le masquage de la console.

use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

use crate::i18n::Language;

/// Nom du binaire FFmpeg selon la plateforme.
pub const FFMPEG_BIN: &str = if cfg!(windows) {
    "ffmpeg.exe"
} else {
    "ffmpeg"
};

/// FileDater télécharge FFmpeg uniquement sous Windows.
///
/// Sous Linux, FFmpeg vient du gestionnaire de paquets de la distribution :
/// c'est plus léger, mis à jour avec le système et cohérent avec les paquets
/// natifs.
pub const fn supports_ffmpeg_auto_install() -> bool {
    cfg!(windows)
}

/// Message affiché quand FFmpeg manque et que FileDater ne l'installe pas seul.
pub fn ffmpeg_missing_hint(lang: Language) -> &'static str {
    if supports_ffmpeg_auto_install() {
        lang.pick(
            "FFmpeg n'est pas installé. FileDater peut le télécharger et l'installer pour vous, sans droits administrateur.",
            "FFmpeg is not installed. FileDater can download and install it for you, without administrator rights.",
            "FFmpeg no está instalado. FileDater puede descargarlo e instalarlo por ti, sin permisos de administrador.",
        )
    } else {
        lang.pick(
            "FFmpeg n'est pas installé. Installez-le avec le gestionnaire de paquets de votre distribution (par exemple : sudo apt install ffmpeg), puis vérifiez à nouveau.",
            "FFmpeg is not installed. Install it with your distribution's package manager (for example: sudo apt install ffmpeg), then check again.",
            "FFmpeg no está instalado. Instálalo con el gestor de paquetes de tu distribución (por ejemplo: sudo apt install ffmpeg) y vuelve a comprobarlo.",
        )
    }
}

/// Nom de la corbeille utilisée par le système.
pub fn trash_name(lang: Language) -> &'static str {
    if cfg!(windows) {
        lang.pick(
            "Corbeille Windows",
            "Windows Recycle Bin",
            "Papelera de reciclaje de Windows",
        )
    } else {
        lang.pick("corbeille système", "system trash", "papelera del sistema")
    }
}

/// Ouvre un dossier ou un fichier dans le gestionnaire de fichiers du système.
pub fn open_path(path: &Path) -> bool {
    open_target(path.as_os_str())
}

/// Ouvre une URL dans le navigateur par défaut.
pub fn open_url(url: &str) -> bool {
    open_target(OsStr::new(url))
}

#[cfg(windows)]
fn open_target(target: &OsStr) -> bool {
    Command::new("explorer").arg(target).spawn().is_ok()
}

#[cfg(target_os = "macos")]
fn open_target(target: &OsStr) -> bool {
    Command::new("open").arg(target).spawn().is_ok()
}

#[cfg(all(unix, not(target_os = "macos")))]
fn open_target(target: &OsStr) -> bool {
    // xdg-open est le standard ; gio et kde-open couvrent les systèmes
    // minimalistes où xdg-utils n'est pas installé.
    let mut xdg = Command::new("xdg-open");
    xdg.arg(target);
    if xdg.spawn().is_ok() {
        return true;
    }

    let mut gio = Command::new("gio");
    gio.arg("open").arg(target);
    if gio.spawn().is_ok() {
        return true;
    }

    let mut kde = Command::new("kde-open");
    kde.arg(target);
    kde.spawn().is_ok()
}

/// Masque la console des sous-processus Windows.
///
/// Sans cela, fermer la fenêtre noire tue FFmpeg et interrompt la lecture
/// vidéo. Sous Linux et macOS, il n'y a rien à masquer.
pub fn hide_console(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    {
        let _ = command;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffmpeg_binary_matches_the_platform() {
        if cfg!(windows) {
            assert_eq!(FFMPEG_BIN, "ffmpeg.exe");
            assert!(supports_ffmpeg_auto_install());
        } else {
            assert_eq!(FFMPEG_BIN, "ffmpeg");
            assert!(!supports_ffmpeg_auto_install());
        }
    }

    #[test]
    fn trash_name_is_localized() {
        assert!(trash_name(Language::Fr)
            .to_lowercase()
            .contains("corbeille"));
        assert!(!trash_name(Language::En).is_empty());
        assert!(!trash_name(Language::Es).is_empty());
    }

    #[test]
    fn missing_ffmpeg_hint_is_localized() {
        let french = ffmpeg_missing_hint(Language::Fr);
        let english = ffmpeg_missing_hint(Language::En);
        assert!(french.contains("FFmpeg"));
        assert!(english.contains("FFmpeg"));
        if !supports_ffmpeg_auto_install() {
            assert!(french.contains("gestionnaire de paquets"));
            assert!(english.contains("package manager"));
        }
    }
}
