//! Installation locale de FFmpeg.
//!
//! Sous Windows, le build LGPL partagé est téléchargé depuis FFmpeg-Builds,
//! vérifié par SHA-256 puis extrait dans `%LOCALAPPDATA%\FileDater\ffmpeg\bin`.
//! Aucun droit administrateur, aucune modification du PATH ni du registre.
//!
//! Sous Linux, FileDater n'installe rien : il utilise le paquet `ffmpeg` de la
//! distribution, trouvé dans le PATH, et se contente d'expliquer l'installation
//! si le binaire manque.

#[cfg(windows)]
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::Arc;
use std::thread;

#[cfg(windows)]
use std::fs::File;
#[cfg(windows)]
use std::io::{Read, Write};
#[cfg(windows)]
use std::path::Path;
#[cfg(windows)]
use std::process::{Command, Stdio};
#[cfg(windows)]
use std::time::Duration;

#[cfg(windows)]
use sha2::{Digest, Sha256};

use crate::contract::FfmpegPhase;
use crate::core::platform;
use crate::i18n::Language;

#[cfg(windows)]
const ASSET: &str = "ffmpeg-master-latest-win64-lgpl-shared.zip";
#[cfg(windows)]
const RELEASE_BASE: &str =
    "https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases/download/latest";
const PAGE_URL: &str = "https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases";
#[cfg(windows)]
const MAX_DOWNLOAD_BYTES: u64 = 200 * 1024 * 1024;

pub struct InstallJob {
    pub receiver: Receiver<InstallEvent>,
    cancel: Arc<AtomicBool>,
}

impl InstallJob {
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

#[derive(Debug)]
#[cfg_attr(not(windows), allow(dead_code))]
pub enum InstallEvent {
    Progress {
        phase: FfmpegPhase,
        fraction: Option<f32>,
        detail: String,
    },
    Finished(Result<PathBuf, String>),
    Cancelled,
}

#[cfg_attr(not(windows), allow(dead_code))]
enum Failure {
    Cancelled,
    Message(String),
}

impl Failure {
    fn message(message: impl Into<String>) -> Self {
        Failure::Message(message.into())
    }
}

#[cfg(windows)]
struct TempGuard(PathBuf);

#[cfg(windows)]
impl Drop for TempGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn install_dir() -> PathBuf {
    let base = dirs::data_local_dir()
        .or_else(dirs::config_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("FileDater").join("ffmpeg")
}

pub fn bin_dir() -> PathBuf {
    install_dir().join("bin")
}

pub fn installed_exe() -> Option<PathBuf> {
    let path = bin_dir().join(platform::FFMPEG_BIN);
    path.is_file().then_some(path)
}

/// Lance l'installation en arrière-plan ; l'UI suit les événements du canal.
pub fn start(lang: Language) -> InstallJob {
    let (sender, receiver) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let thread_cancel = cancel.clone();

    thread::spawn(move || {
        // Une panique ne doit jamais laisser l'interface sans événement terminal.
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run(&sender, &thread_cancel, lang)
        }));

        let event = match outcome {
            Ok(Ok(path)) => InstallEvent::Finished(Ok(path)),
            Ok(Err(Failure::Cancelled)) => InstallEvent::Cancelled,
            Ok(Err(Failure::Message(message))) => InstallEvent::Finished(Err(message)),
            Err(payload) => InstallEvent::Finished(Err(format!(
                "{} : {}",
                lang.pick(
                    "Erreur interne pendant l'installation",
                    "Internal error during installation",
                    "Error interno durante la instalación",
                ),
                panic_message(&payload, lang)
            ))),
        };

        let _ = sender.send(event);
    });

    InstallJob { receiver, cancel }
}

fn panic_message(payload: &(dyn std::any::Any + Send), lang: Language) -> String {
    if let Some(text) = payload.downcast_ref::<&str>() {
        (*text).to_string()
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text.clone()
    } else {
        lang.pick(
            "panique sans message",
            "panic without a message",
            "pánico sin mensaje",
        )
        .to_string()
    }
}

/// Récupère sans bloquer les événements en attente.
///
/// Un événement terminal clôt la lecture : le canal reste ensuite déconnecté,
/// ce qui ne doit pas être confondu avec une interruption. Si le canal se ferme
/// sans événement terminal, un échec explicite est ajouté.
pub fn drain(receiver: &Receiver<InstallEvent>, lang: Language) -> Vec<InstallEvent> {
    let mut events = Vec::new();

    loop {
        match receiver.try_recv() {
            Ok(event) => {
                let terminal = matches!(event, InstallEvent::Finished(_) | InstallEvent::Cancelled);
                events.push(event);
                if terminal {
                    break;
                }
            }
            Err(TryRecvError::Empty) => break,
            Err(TryRecvError::Disconnected) => {
                events.push(InstallEvent::Finished(Err(lang
                    .pick(
                        "L'installation de FFmpeg s'est interrompue.",
                        "The FFmpeg installation was interrupted.",
                        "La instalación de FFmpeg se interrumpió.",
                    )
                    .to_string())));
                break;
            }
        }
    }

    events
}

pub fn open_page() -> bool {
    platform::open_url(PAGE_URL)
}

#[cfg(not(windows))]
fn run(
    _sender: &Sender<InstallEvent>,
    _cancel: &AtomicBool,
    lang: Language,
) -> Result<PathBuf, Failure> {
    // Sous Linux, FFmpeg est fourni par la distribution. On ne télécharge pas
    // un binaire Windows : le message explique quoi installer et le bouton de
    // la fenêtre relance une simple détection après l'installation.
    Err(Failure::message(lang.pick(
        "FFmpeg est fourni par votre distribution. Installez-le avec votre gestionnaire de paquets (par exemple : sudo apt install ffmpeg), puis cliquez sur « Vérifier à nouveau ».",
        "FFmpeg is provided by your distribution. Install it with your package manager (for example: sudo apt install ffmpeg), then click “Check again”.",
        "FFmpeg lo proporciona tu distribución. Instálalo con tu gestor de paquetes (por ejemplo: sudo apt install ffmpeg) y pulsa «Comprobar de nuevo».",
    )))
}

#[cfg(windows)]
fn run(
    sender: &Sender<InstallEvent>,
    cancel: &AtomicBool,
    lang: Language,
) -> Result<PathBuf, Failure> {
    let install = install_dir();
    fs::create_dir_all(&install).map_err(|error| {
        Failure::message(format!(
            "{} : {error}",
            lang.pick(
                "Dossier d'installation inaccessible",
                "Installation folder inaccessible",
                "Carpeta de instalación inaccesible",
            )
        ))
    })?;
    cleanup_stale(&install);

    let temp_root = install.join(format!(".install-{}", std::process::id()));
    let _guard = TempGuard(temp_root.clone());
    if temp_root.exists() {
        fs::remove_dir_all(&temp_root).map_err(|error| {
            Failure::message(format!(
                "{} : {error}",
                lang.pick(
                    "Nettoyage impossible",
                    "Cleanup failed",
                    "No se pudo limpiar"
                )
            ))
        })?;
    }

    let stage_root = temp_root.join("stage");
    let stage_bin = stage_root.join("bin");
    fs::create_dir_all(&stage_bin).map_err(|error| {
        Failure::message(format!(
            "{} : {error}",
            lang.pick(
                "Dossier temporaire impossible",
                "Could not create the temporary folder",
                "No se pudo crear la carpeta temporal",
            )
        ))
    })?;

    let archive = temp_root.join(ASSET);
    let agent = agent();

    progress(
        sender,
        FfmpegPhase::Verifying,
        None,
        lang.pick(
            "Lecture de la somme de contrôle…",
            "Reading the checksum…",
            "Leyendo la suma de comprobación…",
        ),
    );
    let expected = fetch_checksum(&agent, lang)?;
    check_cancel(cancel)?;

    progress(
        sender,
        FfmpegPhase::Downloading,
        Some(0.0),
        lang.pick(
            "Connexion à FFmpeg-Builds…",
            "Connecting to FFmpeg-Builds…",
            "Conectando con FFmpeg-Builds…",
        ),
    );
    let actual = download(&agent, &archive, sender, cancel, lang)?;
    check_cancel(cancel)?;

    progress(
        sender,
        FfmpegPhase::Verifying,
        None,
        lang.pick(
            "Vérification de l'archive…",
            "Verifying the archive…",
            "Verificando el archivo…",
        ),
    );
    if actual != expected {
        return Err(Failure::message(lang.pick(
            "La somme SHA-256 de l'archive ne correspond pas. Téléchargement annulé par sécurité.",
            "The archive SHA-256 does not match. Download cancelled for safety.",
            "La suma SHA-256 del archivo no coincide. Descarga cancelada por seguridad.",
        )));
    }
    check_cancel(cancel)?;

    progress(
        sender,
        FfmpegPhase::Extracting,
        None,
        lang.pick(
            "Extraction de FFmpeg et de ses bibliothèques…",
            "Extracting FFmpeg and its libraries…",
            "Extrayendo FFmpeg y sus bibliotecas…",
        ),
    );
    extract(&archive, &stage_root, &stage_bin, lang)?;
    check_cancel(cancel)?;

    let staged_exe = stage_bin.join("ffmpeg.exe");
    if !staged_exe.is_file() {
        return Err(Failure::message(lang.pick(
            "L'archive ne contient pas ffmpeg.exe. Installation interrompue.",
            "The archive does not contain ffmpeg.exe. Installation interrupted.",
            "El archivo no contiene ffmpeg.exe. Instalación interrumpida.",
        )));
    }

    run_version(&staged_exe, lang)?;
    check_cancel(cancel)?;

    let target = install.join("bin");
    replace_dir(&stage_bin, &target, lang)?;

    // Les fichiers de licence restent à côté du binaire installé.
    for name in ["LICENSE", "LICENSE.txt", "COPYING", "COPYING.txt"] {
        let source = stage_root.join(name);
        if source.is_file() {
            let _ = fs::copy(&source, install.join(name));
        }
    }

    Ok(target.join("ffmpeg.exe"))
}

#[cfg(windows)]
fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_per_read(Some(Duration::from_secs(45)))
        .build()
        .into()
}

/// Supprime les dossiers temporaires laissés par une installation interrompue.
#[cfg(windows)]
fn cleanup_stale(install: &Path) {
    let Ok(entries) = fs::read_dir(install) else {
        return;
    };

    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with(".install-") {
            continue;
        }

        let stale = entry
            .metadata()
            .and_then(|metadata| metadata.modified())
            .ok()
            .and_then(|modified| modified.elapsed().ok())
            .map(|elapsed| elapsed > Duration::from_secs(3600))
            .unwrap_or(false);

        if stale {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

#[cfg(windows)]
fn download_url() -> String {
    format!("{RELEASE_BASE}/{ASSET}")
}

#[cfg(windows)]
fn checksum_url() -> String {
    format!("{RELEASE_BASE}/checksums.sha256")
}

#[cfg(windows)]
fn fetch_checksum(agent: &ureq::Agent, lang: Language) -> Result<String, Failure> {
    let what = lang.pick("somme de contrôle", "checksum", "suma de comprobación");
    let mut response = agent
        .get(&checksum_url())
        .call()
        .map_err(|error| http_failure(what, error, lang))?;

    if !response.status().is_success() {
        let pattern = lang.pick(
            "FFmpeg-Builds a répondu {} pour la somme de contrôle.",
            "FFmpeg-Builds returned {} for the checksum.",
            "FFmpeg-Builds respondió {} para la suma de comprobación.",
        );
        return Err(Failure::message(
            pattern.replace("{}", &response.status().to_string()),
        ));
    }

    let text = response
        .body_mut()
        .with_config()
        .limit(1024 * 1024)
        .read_to_string()
        .map_err(|error| http_failure(what, error, lang))?;

    checksum_for(&text, ASSET).ok_or_else(|| {
        let pattern = lang.pick(
            "La somme SHA-256 de {ASSET} est absente du fichier de vérification.",
            "The SHA-256 for {ASSET} is missing from the checksum file.",
            "Falta la suma SHA-256 de {ASSET} en el archivo de comprobación.",
        );
        Failure::message(pattern.replace("{ASSET}", ASSET))
    })
}

#[cfg(windows)]
fn download(
    agent: &ureq::Agent,
    archive: &Path,
    sender: &Sender<InstallEvent>,
    cancel: &AtomicBool,
    lang: Language,
) -> Result<String, Failure> {
    let what = lang.pick("archive FFmpeg", "FFmpeg archive", "archivo FFmpeg");
    let mut response = agent
        .get(&download_url())
        .call()
        .map_err(|error| http_failure(what, error, lang))?;

    if !response.status().is_success() {
        let pattern = lang.pick(
            "FFmpeg-Builds a répondu {} pour l'archive.",
            "FFmpeg-Builds returned {} for the archive.",
            "FFmpeg-Builds respondió {} para el archivo.",
        );
        return Err(Failure::message(
            pattern.replace("{}", &response.status().to_string()),
        ));
    }

    let total = response.body().content_length();
    let mut reader = response.body_mut().as_reader();
    let mut file = File::create(archive).map_err(|error| {
        Failure::message(format!(
            "{} : {error}",
            lang.pick(
                "Archive temporaire impossible",
                "Could not create the temporary archive",
                "No se pudo crear el archivo temporal",
            )
        ))
    })?;

    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 64 * 1024];
    let mut downloaded = 0u64;
    let mut last_percent = None;

    loop {
        check_cancel(cancel)?;

        let read = reader.read(&mut buffer).map_err(|error| {
            Failure::message(format!(
                "{} : {error}",
                lang.pick(
                    "Téléchargement interrompu",
                    "Download interrupted",
                    "Descarga interrumpida",
                )
            ))
        })?;
        if read == 0 {
            break;
        }

        file.write_all(&buffer[..read]).map_err(|error| {
            Failure::message(format!(
                "{} : {error}",
                lang.pick(
                    "Écriture impossible",
                    "Could not write the file",
                    "No se pudo escribir el archivo",
                )
            ))
        })?;
        hasher.update(&buffer[..read]);
        downloaded += read as u64;

        if downloaded > MAX_DOWNLOAD_BYTES {
            return Err(Failure::message(lang.pick(
                "L'archive dépasse la taille maximale attendue. Installation annulée.",
                "The archive exceeds the maximum expected size. Installation cancelled.",
                "El archivo supera el tamaño máximo esperado. Instalación cancelada.",
            )));
        }

        let percent =
            total.map(|total| ((downloaded.saturating_mul(100) / total.max(1)).min(100)) as u8);
        if percent != last_percent {
            last_percent = percent;
            let fraction = total.map(|total| (downloaded as f32 / total as f32).clamp(0.0, 1.0));
            let detail = match total {
                Some(total) => format!(
                    "{} / {}",
                    human_bytes(downloaded, lang),
                    human_bytes(total, lang)
                ),
                None => human_bytes(downloaded, lang),
            };
            progress(sender, FfmpegPhase::Downloading, fraction, detail);
        }
    }

    file.flush().map_err(|error| {
        Failure::message(format!(
            "{} : {error}",
            lang.pick(
                "Écriture impossible",
                "Could not write the file",
                "No se pudo escribir el archivo",
            )
        ))
    })?;

    if downloaded == 0 {
        return Err(Failure::message(lang.pick(
            "Le téléchargement de FFmpeg n'a reçu aucune donnée.",
            "The FFmpeg download received no data.",
            "La descarga de FFmpeg no recibió ningún dato.",
        )));
    }

    Ok(format!("{:x}", hasher.finalize()))
}

#[cfg(windows)]
fn extract(
    archive: &Path,
    stage_root: &Path,
    stage_bin: &Path,
    lang: Language,
) -> Result<(), Failure> {
    let file = File::open(archive).map_err(|error| {
        Failure::message(format!(
            "{} : {error}",
            lang.pick(
                "Archive inaccessible",
                "Archive inaccessible",
                "Archivo inaccesible",
            )
        ))
    })?;
    let mut zip = zip::ZipArchive::new(file).map_err(|error| {
        Failure::message(format!(
            "{} : {error}",
            lang.pick(
                "Archive FFmpeg illisible",
                "FFmpeg archive unreadable",
                "Archivo FFmpeg ilegible",
            )
        ))
    })?;

    let mut prefix = None;
    for index in 0..zip.len() {
        let name = zip
            .name_for_index(index)
            .and_then(|name| name.ok())
            .map(|name| name.replace('\\', "/"));

        if let Some(name) = name {
            if let Some(found) = name.strip_suffix("bin/ffmpeg.exe") {
                prefix = Some(found.to_string());
                break;
            }
        }
    }

    let prefix = prefix.ok_or_else(|| {
        Failure::message(lang.pick(
            "L'archive FFmpeg ne contient pas de dossier bin/ffmpeg.exe.",
            "The FFmpeg archive does not contain a bin/ffmpeg.exe folder.",
            "El archivo FFmpeg no contiene una carpeta bin/ffmpeg.exe.",
        ))
    })?;

    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).map_err(|error| {
            Failure::message(format!(
                "{} : {error}",
                lang.pick(
                    "Lecture de l'archive impossible",
                    "Could not read the archive",
                    "No se pudo leer el archivo",
                )
            ))
        })?;

        let Some(enclosed) = entry.enclosed_name() else {
            continue;
        };
        let name = enclosed.to_string_lossy().replace('\\', "/");

        if let Some(relative) = name.strip_prefix(&format!("{prefix}bin/")) {
            if relative.is_empty() {
                continue;
            }

            let target = stage_bin.join(relative);
            if entry.is_dir() {
                fs::create_dir_all(&target).map_err(|error| {
                    Failure::message(format!(
                        "{} : {error}",
                        lang.pick(
                            "Extraction impossible",
                            "Extraction failed",
                            "No se pudo extraer",
                        )
                    ))
                })?;
                continue;
            }

            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|error| {
                    Failure::message(format!(
                        "{} : {error}",
                        lang.pick(
                            "Extraction impossible",
                            "Extraction failed",
                            "No se pudo extraer",
                        )
                    ))
                })?;
            }
            write_entry(&mut entry, &target, lang)?;
        } else if let Some(relative) = name.strip_prefix(&prefix) {
            let lower = relative.to_ascii_lowercase();
            if lower.starts_with("license") || lower.starts_with("copying") {
                let target = stage_root.join(relative);
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent).map_err(|error| {
                        Failure::message(format!(
                            "{} : {error}",
                            lang.pick(
                                "Extraction impossible",
                                "Extraction failed",
                                "No se pudo extraer",
                            )
                        ))
                    })?;
                }
                write_entry(&mut entry, &target, lang)?;
            }
        }
    }

    Ok(())
}

#[cfg(windows)]
fn write_entry<R: Read + ?Sized>(
    entry: &mut zip::read::ZipFile<'_, R>,
    target: &Path,
    lang: Language,
) -> Result<(), Failure> {
    let mut output = File::create(target).map_err(|error| {
        Failure::message(format!(
            "{} : {error}",
            lang.pick(
                "Fichier FFmpeg impossible à écrire",
                "Could not write the FFmpeg file",
                "No se pudo escribir el archivo FFmpeg",
            )
        ))
    })?;
    std::io::copy(entry, &mut output).map_err(|error| {
        Failure::message(format!(
            "{} : {error}",
            lang.pick(
                "Extraction impossible",
                "Extraction failed",
                "No se pudo extraer",
            )
        ))
    })?;
    Ok(())
}

#[cfg(windows)]
fn run_version(exe: &Path, lang: Language) -> Result<(), Failure> {
    let mut command = Command::new(exe);
    command
        .arg("-version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let status = command.status().map_err(|error| {
        Failure::message(format!(
            "{} : {error}",
            lang.pick(
                "FFmpeg ne démarre pas",
                "FFmpeg does not start",
                "FFmpeg no se inicia",
            )
        ))
    })?;

    if status.success() {
        Ok(())
    } else {
        Err(Failure::message(
            lang.pick(
                "FFmpeg a été installé mais ne démarre pas correctement. Réessayez ou utilisez un build manuel.",
                "FFmpeg was installed but does not start correctly. Try again or use a manual build.",
                "FFmpeg se instaló pero no se inicia correctamente. Inténtalo de nuevo o usa una versión manual.",
            ),
        ))
    }
}

#[cfg(windows)]
fn replace_dir(stage: &Path, target: &Path, lang: Language) -> Result<(), Failure> {
    let backup = target.with_extension("old");
    if backup.exists() {
        fs::remove_dir_all(&backup).map_err(|error| {
            Failure::message(format!(
                "{} : {error}",
                lang.pick(
                    "Ancienne installation impossible à nettoyer",
                    "Could not clean up the previous installation",
                    "No se pudo limpiar la instalación anterior",
                )
            ))
        })?;
    }

    if target.exists() {
        fs::rename(target, &backup).map_err(|error| {
            Failure::message(format!(
                "{} : {error}",
                lang.pick(
                    "Ancienne installation impossible à déplacer",
                    "Could not move the previous installation",
                    "No se pudo mover la instalación anterior",
                )
            ))
        })?;
    }

    match fs::rename(stage, target) {
        Ok(()) => {
            if backup.exists() {
                let _ = fs::remove_dir_all(&backup);
            }
            Ok(())
        }
        Err(error) => {
            if backup.exists() {
                let _ = fs::rename(&backup, target);
            }
            Err(Failure::message(format!(
                "{} : {error}",
                lang.pick(
                    "Installation finale impossible",
                    "Final installation failed",
                    "La instalación final falló",
                )
            )))
        }
    }
}

#[cfg(windows)]
fn check_cancel(cancel: &AtomicBool) -> Result<(), Failure> {
    if cancel.load(Ordering::Relaxed) {
        Err(Failure::Cancelled)
    } else {
        Ok(())
    }
}

#[cfg(windows)]
fn progress(
    sender: &Sender<InstallEvent>,
    phase: FfmpegPhase,
    fraction: Option<f32>,
    detail: impl Into<String>,
) {
    let _ = sender.send(InstallEvent::Progress {
        phase,
        fraction,
        detail: detail.into(),
    });
}

#[cfg(windows)]
fn http_failure(what: &str, error: ureq::Error, lang: Language) -> Failure {
    let pattern = lang.pick(
        "Téléchargement de la {} impossible : {error}. Vérifiez votre connexion Internet.",
        "Could not download the {what}: {error}. Check your Internet connection.",
        "No se pudo descargar {}: {error}. Comprueba tu conexión a Internet.",
    );
    Failure::message(
        pattern
            .replace("{}", what)
            .replace("{what}", what)
            .replace("{error}", &error.to_string()),
    )
}

#[cfg(any(windows, test))]
fn checksum_for(text: &str, asset: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?.trim_start_matches('*');
        let name = name.rsplit('/').next().unwrap_or(name);

        if hash.len() == 64 && name.eq_ignore_ascii_case(asset) {
            Some(hash.to_ascii_lowercase())
        } else {
            None
        }
    })
}

#[cfg(windows)]
fn human_bytes(bytes: u64, lang: Language) -> String {
    let units = match lang {
        Language::Fr => ["o", "Ko", "Mo", "Go", "To"],
        Language::En | Language::Es => ["B", "KB", "MB", "GB", "TB"],
    };

    if bytes < 1024 {
        return format!("{bytes} {}", units[0]);
    }

    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit < units.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }

    format!("{value:.1} {}", units[unit])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(not(windows))]
    use std::path::Path;

    #[test]
    fn checksum_lines_are_parsed() {
        let text = "\
0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef  ffmpeg-master-latest-win64-lgpl-shared.zip
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  autre.zip
";

        assert_eq!(
            checksum_for(text, "ffmpeg-master-latest-win64-lgpl-shared.zip").as_deref(),
            Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")
        );
        assert!(checksum_for(text, "absent.zip").is_none());
    }

    #[test]
    fn checksum_accepts_star_and_folders() {
        let text =
            "ABCDEFABCDEFABCDEFABCDEFABCDEFABCDEFABCDEFABCDEFABCDEFABCDEFABCD *build/FFmpeg.ZIP";
        assert_eq!(
            checksum_for(text, "FFmpeg.ZIP").as_deref(),
            Some("abcdefabcdefabcdefabcdefabcdefabcdefabcdefabcdefabcdefabcdefabcd")
        );
    }

    #[test]
    fn drain_keeps_success_when_channel_closes() {
        let (sender, receiver) = mpsc::channel();
        sender
            .send(InstallEvent::Finished(Ok(PathBuf::from("bin/ffmpeg.exe"))))
            .expect("envoi du succès");
        drop(sender);

        let events = drain(&receiver, Language::Fr);

        assert_eq!(events.len(), 1, "un faux échec a été ajouté : {events:?}");
        assert!(matches!(
            &events[0],
            InstallEvent::Finished(Ok(path)) if path == Path::new("bin/ffmpeg.exe")
        ));
    }

    #[test]
    fn drain_reports_channel_closed_without_terminal() {
        let (sender, receiver) = mpsc::channel::<InstallEvent>();
        drop(sender);

        let events = drain(&receiver, Language::Fr);

        assert_eq!(events.len(), 1);
        assert!(matches!(
            &events[0],
            InstallEvent::Finished(Err(message)) if message.contains("interrompue")
        ));
    }

    #[test]
    fn drain_treats_cancelled_as_terminal() {
        let (sender, receiver) = mpsc::channel();
        sender
            .send(InstallEvent::Cancelled)
            .expect("envoi de l'annulation");
        drop(sender);

        let events = drain(&receiver, Language::Fr);

        assert_eq!(
            events.len(),
            1,
            "un échec a suivi l'annulation : {events:?}"
        );
        assert!(matches!(events[0], InstallEvent::Cancelled));
    }

    #[test]
    fn panic_payloads_are_readable() {
        let borrowed: &str = "boum";
        let owned = String::from("erreur");

        assert_eq!(panic_message(&borrowed, Language::Fr), "boum");
        assert_eq!(panic_message(&owned, Language::Fr), "erreur");
        assert_eq!(panic_message(&42u32, Language::Fr), "panique sans message");
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "télécharge et installe réellement FFmpeg"]
    fn installs_ffmpeg_end_to_end() {
        let job = start(Language::Fr);
        let result = loop {
            match job.receiver.recv_timeout(Duration::from_secs(300)) {
                Ok(InstallEvent::Progress { phase, detail, .. }) => {
                    eprintln!("{phase:?} — {detail}");
                }
                Ok(InstallEvent::Finished(result)) => break result,
                Ok(InstallEvent::Cancelled) => panic!("installation annulée"),
                Err(error) => panic!("installation interrompue : {error}"),
            }
        };

        let path = result.unwrap_or_else(|error| panic!("installation échouée : {error}"));
        assert!(path.is_file(), "ffmpeg.exe absent : {}", path.display());

        let version = Command::new(&path)
            .arg("-version")
            .output()
            .expect("ffmpeg -version");
        assert!(version.status.success());
    }
}
