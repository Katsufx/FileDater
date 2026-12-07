//! Lecture audio et vidéo intégrée.
//!
//! * Audio : [`rodio`] (MIT/Apache-2.0), décodage via Symphonia (MPL-2.0).
//! * Vidéo : FFmpeg lancé en sous-processus (binaire LGPL 2.1+ fourni séparément).
//!   Les images sont décodées en RGB24, redimensionnées et affichées dans une texture egui.
//! * Le son des vidéos est décodé par rodio quand le codec est supporté.

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use eframe::egui;
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};

use crate::contract::{MediaKind, MediaView, PlaybackState};
use crate::i18n::Language;

pub const VIDEO_W: u32 = 720;
pub const VIDEO_H: u32 = 405;

const TEXT_EXTENSIONS: &[&str] = &[
    "txt", "md", "markdown", "csv", "tsv", "json", "toml", "yaml", "yml", "log", "rs", "py", "js",
    "ts", "jsx", "tsx", "html", "htm", "css", "scss", "ini", "cfg", "conf", "xml", "sql", "sh",
    "bat", "ps1", "c", "h", "cpp", "hpp", "java", "go", "rb", "php", "lua", "tex", "rtf",
];

const AUDIO_EXTENSIONS: &[&str] = &[
    "mp3", "wav", "flac", "ogg", "oga", "m4a", "aac", "wma", "opus", "aiff", "aif", "alac",
];

const VIDEO_EXTENSIONS: &[&str] = &[
    "mp4", "mkv", "avi", "mov", "webm", "wmv", "flv", "m4v", "mpg", "mpeg", "ts", "3gp", "ogv",
];

const IMAGE_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "bmp", "webp", "tif", "tiff", "ico", "avif",
];

fn extension(path: &Path) -> String {
    path.extension()
        .map(|ext| ext.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

pub fn is_text_path(path: &Path) -> bool {
    let ext = extension(path);
    TEXT_EXTENSIONS.contains(&ext.as_str())
}

pub fn kind_of(path: &Path) -> MediaKind {
    let ext = extension(path);
    if IMAGE_EXTENSIONS.contains(&ext.as_str()) {
        MediaKind::Image
    } else if TEXT_EXTENSIONS.contains(&ext.as_str()) {
        MediaKind::Text
    } else if AUDIO_EXTENSIONS.contains(&ext.as_str()) {
        MediaKind::Audio
    } else if VIDEO_EXTENSIONS.contains(&ext.as_str()) {
        MediaKind::Video
    } else {
        MediaKind::Other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_kinds_are_detected_from_extensions() {
        assert_eq!(kind_of(Path::new("photo.JPG")), MediaKind::Image);
        assert_eq!(kind_of(Path::new("notes.md")), MediaKind::Text);
        assert_eq!(kind_of(Path::new("musique.flac")), MediaKind::Audio);
        assert_eq!(kind_of(Path::new("film.mkv")), MediaKind::Video);
        assert_eq!(kind_of(Path::new("archive.zip")), MediaKind::Other);
        assert_eq!(kind_of(Path::new("sans_extension")), MediaKind::Other);
    }

    #[test]
    fn only_audio_and_video_support_playback() {
        assert!(MediaKind::Audio.supports_playback());
        assert!(MediaKind::Video.supports_playback());
        assert!(!MediaKind::Text.supports_playback());
        assert!(!MediaKind::Image.supports_playback());
    }
}

/// Durée via `lofty` ; le repli rodio est fait dans `build_audio` si besoin.
pub fn duration_of(path: &Path) -> Option<f64> {
    use lofty::file::AudioFile;

    lofty::probe::read_from_path(path)
        .ok()
        .map(|file| file.properties().duration().as_secs_f64())
        .filter(|duration| *duration > 0.0)
}

/// Cache de la détection FFmpeg (`None` = pas encore cherché).
static FFMPEG_FOUND: Mutex<Option<Option<PathBuf>>> = Mutex::new(None);

/// Localise un binaire FFmpeg : variable dédiée, installation FileDater, à côté
/// de l'exécutable, puis PATH. Le résultat est mis en cache jusqu'au prochain
/// appel à [`refresh_ffmpeg_path`] (après une installation par exemple).
pub fn ffmpeg_path() -> Option<PathBuf> {
    let mut cache = FFMPEG_FOUND
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if cache.is_none() {
        *cache = Some(find_ffmpeg());
    }
    cache.clone().flatten()
}

/// Oublie le résultat précédent : le prochain [`ffmpeg_path`] refait la recherche.
pub fn refresh_ffmpeg_path() {
    let mut cache = FFMPEG_FOUND
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *cache = None;
}

fn hide_console(command: &mut Command) {
    crate::core::platform::hide_console(command);
}

fn find_ffmpeg() -> Option<PathBuf> {
    use crate::core::platform::FFMPEG_BIN;

    if let Ok(value) = std::env::var("FILEDATER_FFMPEG") {
        let path = PathBuf::from(value);
        if path.is_file() {
            return Some(path);
        }
    }

    if let Some(path) = crate::core::ffmpeg::installed_exe() {
        return Some(path);
    }

    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join(FFMPEG_BIN));
            candidates.push(dir.join("ffmpeg").join(FFMPEG_BIN));
            candidates.push(dir.join("ffmpeg").join("bin").join(FFMPEG_BIN));
        }
    }

    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("dist").join("ffmpeg").join("bin").join(FFMPEG_BIN));
        candidates.push(cwd.join("dist").join("ffmpeg").join(FFMPEG_BIN));
        candidates.push(cwd.join("ffmpeg").join("bin").join(FFMPEG_BIN));
    }

    // Emplacements habituels des paquets Linux, utile quand l'application est
    // lancée depuis un menu graphique avec un PATH réduit.
    #[cfg(all(unix, not(target_os = "macos")))]
    for path in [
        "/usr/bin/ffmpeg",
        "/usr/local/bin/ffmpeg",
        "/snap/bin/ffmpeg",
    ] {
        candidates.push(PathBuf::from(path));
    }

    for candidate in candidates {
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    let mut probe = Command::new(FFMPEG_BIN);
    probe
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    hide_console(&mut probe);
    let probe = probe.status();

    if probe.map(|status| status.success()).unwrap_or(false) {
        return Some(PathBuf::from(FFMPEG_BIN));
    }

    None
}

struct AudioTrack {
    path: PathBuf,
    player: Player,
    duration: Option<f64>,
    state: PlaybackState,
}

struct VideoTrack {
    path: PathBuf,
    child: Child,
    frames: Receiver<Vec<u8>>,
    stop: Arc<AtomicBool>,
    duration: Option<f64>,
    offset: f64,
    started: Instant,
    paused_at: Option<f64>,
    texture: Option<egui::TextureHandle>,
    ended: bool,
    audio: Option<Player>,
}

impl VideoTrack {
    fn position(&self) -> f64 {
        match self.paused_at {
            Some(paused) => paused,
            None => self.offset + self.started.elapsed().as_secs_f64(),
        }
    }

    fn playing(&self) -> bool {
        self.paused_at.is_none() && !self.ended
    }

    fn shutdown(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(audio) = &self.audio {
            audio.stop();
        }
        self.audio = None;
    }
}

impl Drop for VideoTrack {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub struct MediaEngine {
    device: Option<MixerDeviceSink>,
    device_error: Option<String>,
    audio_probe: Option<bool>,
    volume: f32,
    lang: Language,
    prepared: Option<PathBuf>,
    kind: MediaKind,
    duration: Option<f64>,
    audio: Option<AudioTrack>,
    video: Option<VideoTrack>,
    note: Option<String>,
}

impl MediaEngine {
    pub fn new(volume: f32, lang: Language) -> Self {
        Self {
            device: None,
            device_error: None,
            audio_probe: None,
            volume: volume.clamp(0.0, 1.0),
            lang,
            prepared: None,
            kind: MediaKind::Other,
            duration: None,
            audio: None,
            video: None,
            note: None,
        }
    }

    /// Change la langue des notes affichées ; elles sont régénérées à la demande.
    pub fn set_language(&mut self, lang: Language) {
        if self.lang == lang {
            return;
        }
        self.lang = lang;

        if self.note.is_some() {
            if let Some(path) = self.prepared.clone() {
                self.note = None;
                self.prepared = None;
                self.prepare(&path);
            }
        }
    }

    pub fn video_ready(&self) -> bool {
        ffmpeg_path().is_some()
    }

    pub fn audio_ready(&mut self) -> bool {
        // Sonde une seule fois, sans garder la sortie ouverte : la pastille
        // « Audio prêt » ne doit ni mentir ni bloquer le périphérique au repos.
        if let Some(ready) = self.audio_probe {
            return ready;
        }

        // Échec de sonde non mémorisé dans device_error : seule une vraie
        // tentative de lecture doit bloquer la sortie.
        let ready = DeviceSinkBuilder::open_default_sink().is_ok();
        self.audio_probe = Some(ready);
        ready
    }

    fn ensure_device(&mut self) {
        // Réessaie à chaque lecture : un périphérique branché après un échec
        // doit servir sans redémarrer l'application.
        if self.device.is_none() {
            match DeviceSinkBuilder::open_default_sink() {
                Ok(device) => {
                    // La sortie fonctionne : la pastille ne doit plus mentir.
                    self.audio_probe = Some(true);
                    self.device_error = None;
                    self.device = Some(device);
                }
                Err(error) => self.device_error = Some(error.to_string()),
            }
        }
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        if let Some(track) = &self.audio {
            track.player.set_volume(self.volume);
        }
        if let Some(video) = &self.video {
            if let Some(audio) = &video.audio {
                audio.set_volume(self.volume);
            }
        }
    }

    /// Prépare le média courant (décodeur audio, note sur FFmpeg).
    pub fn prepare(&mut self, path: &Path) {
        if self.prepared.as_deref() == Some(path) {
            return;
        }

        self.stop_all();
        self.prepared = Some(path.to_path_buf());
        self.kind = kind_of(path);
        // lofty ne lit que l'audio : inutile de sonder images, textes et Office.
        self.duration = match self.kind {
            MediaKind::Audio | MediaKind::Video => duration_of(path),
            _ => None,
        };
        self.note = None;

        match self.kind {
            MediaKind::Audio => self.build_audio(path, 0.0, false),
            MediaKind::Video => {
                if ffmpeg_path().is_none() {
                    self.note = Some(
                        self.lang
                            .pick(
                                "FFmpeg est introuvable : la vidéo s'affiche en miniature. \
                                 Voir « Lecture vidéo » dans le README.",
                                "FFmpeg is missing: the video is shown as a thumbnail. \
                                 See \"Video playback\" in the README.",
                                "No se encuentra FFmpeg: el vídeo se muestra como miniatura. \
                                 Consulta «Reproducción de vídeo» en el README.",
                            )
                            .to_string(),
                    );
                }
            }
            _ => {}
        }
    }

    pub fn stop(&mut self) {
        if let Some(track) = &self.audio {
            track.player.stop();
        }
        self.audio = None;
        if let Some(video) = &mut self.video {
            video.shutdown();
        }
        self.video = None;
    }

    pub fn stop_all(&mut self) {
        self.stop();
    }

    /// Force la préparation du média courant après l'installation de FFmpeg.
    pub fn refresh_ffmpeg(&mut self) {
        if self.kind == MediaKind::Video {
            self.stop();
            self.prepared = None;
        }
    }

    pub fn toggle(&mut self) {
        match self.kind {
            MediaKind::Audio => self.toggle_audio(),
            MediaKind::Video => self.toggle_video(),
            _ => {}
        }
    }

    pub fn seek(&mut self, position: f64) {
        if self.kind == MediaKind::Audio {
            if let Some(track) = &self.audio {
                let _ = track
                    .player
                    .try_seek(Duration::from_secs_f64(position.max(0.0)));
            }
        } else if self.kind == MediaKind::Video {
            let was_playing = self
                .video
                .as_ref()
                .map(|video| video.playing())
                .unwrap_or(false);
            let path = self
                .video
                .as_ref()
                .map(|video| video.path.clone())
                .or_else(|| self.prepared.clone());

            if let Some(path) = path {
                if was_playing {
                    self.start_video(&path, position.max(0.0));
                } else if let Some(video) = &mut self.video {
                    video.paused_at = Some(position.max(0.0));
                }
            }
        }
    }

    /// Indique si l'interface doit demander des repaints réguliers.
    pub fn is_active(&self) -> bool {
        let audio_playing = self
            .audio
            .as_ref()
            .map(|track| !track.player.is_paused() && !track.player.empty())
            .unwrap_or(false);

        let video_playing = self
            .video
            .as_ref()
            .map(|video| video.playing())
            .unwrap_or(false);

        audio_playing || video_playing
    }

    pub fn view(&mut self, ctx: &egui::Context, _path: &Path) -> MediaView {
        let mut view = MediaView::empty();
        view.kind = self.kind;
        view.volume = self.volume;
        view.note = self.note.clone();

        match self.kind {
            MediaKind::Audio => {
                self.refresh_audio_state();
                if let Some(track) = &self.audio {
                    view.state = track.state.clone();
                    view.position = track.player.get_pos().as_secs_f64();
                    view.duration = track.duration;
                } else if view.note.is_some() {
                    view.state = PlaybackState::Unavailable;
                } else {
                    view.state = PlaybackState::Idle;
                    view.duration = self.duration;
                }
            }
            MediaKind::Video => {
                if let Some(video) = &mut self.video {
                    while let Ok(frame) = video.frames.try_recv() {
                        let image = egui::ColorImage::from_rgb(
                            [VIDEO_W as usize, VIDEO_H as usize],
                            &frame,
                        );
                        match &mut video.texture {
                            Some(texture) => texture.set(image, egui::TextureOptions::LINEAR),
                            None => {
                                video.texture = Some(ctx.load_texture(
                                    "filedater-video-frame",
                                    image,
                                    egui::TextureOptions::LINEAR,
                                ));
                            }
                        }
                    }

                    let position = video.position();

                    // FFmpeg s'arrête seul à la fin du fichier : on clôt la lecture
                    // même quand la durée n'a pas pu être lue par lofty.
                    if video.paused_at.is_none() && !video.ended {
                        if matches!(video.child.try_wait(), Ok(Some(_))) {
                            video.ended = true;
                            video.shutdown();
                        }
                    }

                    if !video.ended
                        && video.playing()
                        && video
                            .duration
                            .map(|duration| position >= duration - 0.15)
                            .unwrap_or(false)
                    {
                        video.ended = true;
                        video.shutdown();
                    }

                    view.texture = video.texture.clone();
                    view.position = position;
                    view.duration = video.duration;
                    view.state = if video.ended {
                        PlaybackState::Ended
                    } else if video.playing() {
                        PlaybackState::Playing
                    } else {
                        PlaybackState::Paused
                    };

                    if !video.playing() && video.texture.is_none() {
                        view.state = PlaybackState::Idle;
                    }
                } else if self.note.is_none() {
                    // Média vidéo préparé mais pas encore lancé.
                    view.duration = self.duration;
                    view.state = PlaybackState::Idle;
                }
            }
            _ => {}
        }

        view
    }

    fn refresh_audio_state(&mut self) {
        if let Some(track) = &mut self.audio {
            if track.player.is_paused() {
                track.state = if track.player.empty() {
                    PlaybackState::Ended
                } else {
                    PlaybackState::Paused
                };
            } else if track.player.empty() {
                track.state = PlaybackState::Ended;
            } else {
                track.state = PlaybackState::Playing;
            }
        }
    }

    fn toggle_audio(&mut self) {
        let prepared = self.prepared.clone();

        let (paused, empty, path) = match &self.audio {
            Some(track) => (
                track.player.is_paused(),
                track.player.empty(),
                Some(track.path.clone()),
            ),
            None => (false, true, prepared),
        };

        if self.audio.is_none() || empty {
            if let Some(path) = path {
                self.build_audio(&path, 0.0, true);
            }
            return;
        }

        if paused {
            if let Some(track) = &mut self.audio {
                track.player.play();
                track.state = PlaybackState::Playing;
            }
        } else {
            if let Some(track) = &mut self.audio {
                track.player.pause();
                track.state = PlaybackState::Paused;
            }
        }
    }

    fn toggle_video(&mut self) {
        let Some(path) = self
            .video
            .as_ref()
            .map(|video| video.path.clone())
            .or_else(|| self.prepared.clone())
        else {
            return;
        };

        let playing = self
            .video
            .as_ref()
            .map(|video| video.playing())
            .unwrap_or(false);

        if playing {
            let position = self
                .video
                .as_ref()
                .map(|video| video.position())
                .unwrap_or(0.0);
            if let Some(video) = &mut self.video {
                video.shutdown();
                video.paused_at = Some(position);
                video.ended = false;
            }
        } else {
            let position = self
                .video
                .as_ref()
                .and_then(|video| video.paused_at)
                .unwrap_or(0.0);
            self.start_video(&path, position);
        }
    }

    fn build_audio(&mut self, path: &Path, position: f64, autoplay: bool) {
        let player = match self.make_audio_player(path, position, autoplay) {
            Some(player) => player,
            None => return,
        };

        // Repli rodio si `prepare` n'a pas pu lire la durée via lofty.
        let duration = self.duration.or_else(|| {
            File::open(path)
                .ok()
                .and_then(|file| Decoder::try_from(file).ok())
                .and_then(|decoder| Source::total_duration(&decoder))
                .map(|duration| duration.as_secs_f64())
        });

        self.audio = Some(AudioTrack {
            path: path.to_path_buf(),
            player,
            duration,
            state: if autoplay {
                PlaybackState::Playing
            } else {
                PlaybackState::Paused
            },
        });
        self.note = None;
    }

    fn make_audio_player(&mut self, path: &Path, position: f64, autoplay: bool) -> Option<Player> {
        self.ensure_device();

        let player = match &self.device {
            Some(device) => Some(Player::connect_new(&device.mixer())),
            None => None,
        };

        let Some(player) = player else {
            let pattern = self.lang.pick(
                "Aucun périphérique audio disponible ({})",
                "No audio device available ({})",
                "No hay ningún dispositivo de audio disponible ({})",
            );
            self.note = Some(pattern.replace("{}", &self.device_error.clone().unwrap_or_default()));
            return None;
        };

        let file = match File::open(path) {
            Ok(file) => file,
            Err(error) => {
                let pattern = self.lang.pick(
                    "Fichier audio illisible : {}",
                    "Audio file unreadable: {}",
                    "Archivo de audio ilegible: {}",
                );
                self.note = Some(pattern.replace("{}", &error.to_string()));
                return None;
            }
        };

        let decoder = match Decoder::try_from(file) {
            Ok(decoder) => decoder,
            Err(error) => {
                let pattern = self.lang.pick(
                    "Codec audio non pris en charge : {}",
                    "Unsupported audio codec: {}",
                    "Códec de audio no compatible: {}",
                );
                self.note = Some(pattern.replace("{}", &error.to_string()));
                return None;
            }
        };

        player.set_volume(self.volume);
        player.append(decoder);

        if position > 0.0 {
            let _ = player.try_seek(Duration::from_secs_f64(position));
        }

        if autoplay {
            player.play();
        } else {
            player.pause();
        }

        Some(player)
    }

    fn start_video(&mut self, path: &Path, start: f64) {
        self.stop();

        let Some(ffmpeg) = ffmpeg_path() else {
            self.note = Some(
                self.lang
                    .pick(
                        "FFmpeg est introuvable : la lecture vidéo est désactivée. \
                         Voir « Lecture vidéo » dans le README.",
                        "FFmpeg is missing: video playback is disabled. \
                         See \"Video playback\" in the README.",
                        "No se encuentra FFmpeg: la reproducción de vídeo está desactivada. \
                         Consulta «Reproducción de vídeo» en el README.",
                    )
                    .to_string(),
            );
            return;
        };

        let (sender, receiver) = sync_channel::<Vec<u8>>(2);
        let stop = Arc::new(AtomicBool::new(false));

        let filter = format!(
            "scale={w}:{h}:force_original_aspect_ratio=decrease,\
             pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:color=black",
            w = VIDEO_W,
            h = VIDEO_H
        );

        let mut command = Command::new(&ffmpeg);
        command
            .arg("-hide_banner")
            .arg("-loglevel")
            .arg("error")
            .arg("-nostdin")
            .arg("-re")
            .arg("-ss")
            .arg(format!("{start:.3}"))
            .arg("-i")
            .arg(path)
            .arg("-an")
            .arg("-vf")
            .arg(filter)
            .arg("-r")
            .arg("30")
            .arg("-f")
            .arg("rawvideo")
            .arg("-pix_fmt")
            .arg("rgb24")
            .arg("-")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        hide_console(&mut command);

        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(error) => {
                let pattern = self.lang.pick(
                    "Impossible de lancer FFmpeg : {}",
                    "Could not start FFmpeg: {}",
                    "No se pudo iniciar FFmpeg: {}",
                );
                self.note = Some(pattern.replace("{}", &error.to_string()));
                return;
            }
        };

        let Some(mut stdout) = child.stdout.take() else {
            let _ = child.kill();
            self.note = Some(
                self.lang
                    .pick(
                        "FFmpeg n'a pas fourni de flux vidéo.",
                        "FFmpeg did not provide a video stream.",
                        "FFmpeg no proporcionó ningún flujo de vídeo.",
                    )
                    .to_string(),
            );
            return;
        };

        let stop_thread = stop.clone();
        thread::spawn(move || {
            let frame_len = (VIDEO_W * VIDEO_H * 3) as usize;
            let mut buffer = vec![0u8; frame_len];

            while !stop_thread.load(Ordering::Relaxed) {
                if stdout.read_exact(&mut buffer).is_err() {
                    break;
                }

                match sender.try_send(buffer) {
                    Ok(()) => buffer = vec![0u8; frame_len],
                    Err(TrySendError::Full(returned)) => buffer = returned,
                    Err(TrySendError::Disconnected(_)) => break,
                }
            }
        });

        // Piste audio de la vidéo, quand le codec est pris en charge.
        let audio = self.make_audio_player(path, start, true);

        self.video = Some(VideoTrack {
            path: path.to_path_buf(),
            child,
            frames: receiver,
            stop,
            duration: self.duration.or_else(|| duration_of(path)),
            offset: start,
            started: Instant::now(),
            paused_at: None,
            texture: None,
            ended: false,
            audio,
        });
        self.note = None;
    }
}
