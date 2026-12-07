//! Frontière entre le design (src/ui) et la logique (src/core).
//! L'interface lit `AppView` et renvoie des `UiAction` ; elle ne touche jamais au disque.

use std::path::PathBuf;
use std::time::Instant;

use eframe::egui;

use crate::i18n::Language;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Welcome,
    Sorting,
    Summary,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ScanDepth {
    #[default]
    Direct,
    Recursive,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MediaKind {
    Image,
    Text,
    Audio,
    Video,
    Other,
}

impl MediaKind {
    pub fn supports_playback(self) -> bool {
        matches!(self, MediaKind::Audio | MediaKind::Video)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum PlaybackState {
    Idle,
    Playing,
    Paused,
    Ended,
    Unavailable,
}

impl PlaybackState {
    pub fn is_playing(&self) -> bool {
        matches!(self, PlaybackState::Playing)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(not(windows), allow(dead_code))]
pub enum FfmpegPhase {
    Idle,
    Downloading,
    Verifying,
    Extracting,
    Ready,
    Failed,
}

impl FfmpegPhase {
    pub fn is_busy(self) -> bool {
        matches!(
            self,
            FfmpegPhase::Downloading | FfmpegPhase::Verifying | FfmpegPhase::Extracting
        )
    }
}

#[derive(Clone, Debug)]
pub struct FfmpegInstallView {
    pub phase: FfmpegPhase,
    pub fraction: Option<f32>,
    pub detail: String,
    pub never_ask: bool,
}

impl FfmpegInstallView {
    pub fn initial(never_ask: bool) -> Self {
        Self {
            phase: FfmpegPhase::Idle,
            fraction: None,
            detail: String::new(),
            never_ask,
        }
    }
}

#[derive(Clone)]
pub struct MediaView {
    pub kind: MediaKind,
    pub texture: Option<egui::TextureHandle>,
    pub text: Option<String>,
    pub text_truncated: bool,
    pub state: PlaybackState,
    pub position: f64,
    pub duration: Option<f64>,
    pub volume: f32,
    /// Explication affichée quand la lecture n'est pas possible (FFmpeg absent…).
    pub note: Option<String>,
}

impl MediaView {
    pub fn empty() -> Self {
        Self {
            kind: MediaKind::Other,
            texture: None,
            text: None,
            text_truncated: false,
            state: PlaybackState::Idle,
            position: 0.0,
            duration: None,
            volume: 0.8,
            note: None,
        }
    }
}

#[derive(Clone)]
pub struct FileView {
    pub lang: Language,
    pub name: String,
    pub path: PathBuf,
    pub kind_label: String,
    pub meta: String,
    pub media: MediaView,
    pub preview_pending: bool,
}

#[derive(Clone, Debug)]
pub struct FolderView {
    pub name: String,
    pub path: PathBuf,
    pub file_count: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DialogKind {
    None,
    CreateFolder,
    Report,
    FfmpegInstall,
}

#[derive(Clone, Debug)]
pub struct CreateFolderView {
    pub name: String,
    pub parent: Option<PathBuf>,
    pub favorite: bool,
    pub error: Option<String>,
}

#[derive(Clone)]
pub struct AppView {
    pub lang: Language,
    pub screen: Screen,
    pub current: Option<FileView>,
    pub folders: Vec<FolderView>,
    pub index: usize,
    pub total: usize,
    pub moved: usize,
    pub kept: usize,
    pub trashed: usize,
    pub errors: usize,
    pub can_undo: bool,
    pub status: String,
    pub status_error: bool,
    /// Instant après lequel la pastille d'état doit disparaître.
    pub status_until: Option<Instant>,
    pub selected_depth: ScanDepth,
    pub favorite_paths: Vec<PathBuf>,
    pub destination_paths: Vec<PathBuf>,
    pub pending_files: Vec<PathBuf>,
    pub pending_folder: Option<PathBuf>,
    pub last_destination: Option<PathBuf>,
    pub folder_page: usize,
    pub folder_pages: usize,
    pub dialog: DialogKind,
    pub create_folder: Option<CreateFolderView>,
    pub report_text: Option<String>,
    pub crash_notice: Option<String>,
    pub ffmpeg_install: Option<FfmpegInstallView>,
    pub video_ready: bool,
    pub audio_ready: bool,
}

#[derive(Clone, Debug)]
pub enum UiAction {
    // Accueil / sources
    PickFiles,
    PickFolder,
    AddDestinationFolders,
    ToggleFavorite(PathBuf),
    SaveFavorite(PathBuf),
    RemoveFavorite(PathBuf),
    RemoveDestination(PathBuf),
    ClearSources,
    SetDepth(ScanDepth),
    Start,

    // Tri
    ChooseFolder(PathBuf),
    KeepCurrent,
    Undo,
    TrashCurrent,
    PageFolders(i32),

    // Lecture intégrée
    PlayPause,
    StopPlayback,
    Seek(f64),
    SetVolume(f32),

    // Création de dossier
    OpenCreateFolder,
    SetFolderName(String),
    ChooseFolderParent,
    SetFolderFavorite(bool),
    SubmitCreateFolder,
    CloseDialog,

    // Rapport / crash
    OpenReport,
    CopyReport,
    OpenReportFolder,
    DismissCrashNotice,

    // Installation de FFmpeg
    OpenFfmpegInstall,
    InstallFfmpeg,
    RetryFfmpegInstall,
    CancelFfmpegInstall,
    SetFfmpegNeverAsk(bool),
    DismissFfmpegPrompt(bool),
    OpenFfmpegPage,

    // Langue
    SetLanguage(Language),

    // Navigation
    OpenLastDestination,
    BackToWelcome,
    Quit,
}
