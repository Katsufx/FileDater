use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use eframe::egui;

use crate::contract::{
    AppView, CreateFolderView, DialogKind, FfmpegInstallView, FfmpegPhase, FileView, FolderView,
    MediaView, ScanDepth, Screen, UiAction,
};
use crate::core::history::{ActionKind, History, HistoryEntry};
use crate::core::media::{self, MediaEngine};
use crate::core::{config, ffmpeg, ops, platform, preview, report, scan};
use crate::i18n::Language;

const PAGE_SIZE: usize = 9;
const STATUS_TTL: Duration = Duration::from_millis(4_500);
const STATUS_ERROR_TTL: Duration = Duration::from_millis(7_000);

pub struct FileItem {
    pub path: PathBuf,
    pub name: String,
    pub kind_label: String,
    pub meta: String,
}

impl FileItem {
    pub fn new(path: PathBuf, lang: Language) -> Self {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| path.display().to_string());

        Self {
            kind_label: kind_label(&path, lang),
            meta: meta(&path, lang),
            path,
            name,
        }
    }

    fn refresh_labels(&mut self, lang: Language) {
        self.kind_label = kind_label(&self.path, lang);
        self.meta = meta(&self.path, lang);
    }
}

pub struct FolderState {
    pub path: PathBuf,
    pub name: String,
    pub count: usize,
}

#[derive(Clone, Debug)]
pub struct CreateFolderDraft {
    pub name: String,
    pub parent: Option<PathBuf>,
    pub favorite: bool,
    pub error: Option<String>,
}

pub struct AppState {
    pub lang: Language,
    pub screen: Screen,
    pub pending_files: Vec<PathBuf>,
    pub pending_folder: Option<PathBuf>,
    pub depth: ScanDepth,
    pub favorites: Vec<PathBuf>,
    pub destinations: Vec<PathBuf>,

    queue: VecDeque<FileItem>,
    current: Option<FileItem>,
    history: History,
    folders: Vec<FolderState>,
    folder_page: usize,

    index: usize,
    total: usize,
    moved: usize,
    kept: usize,
    trashed: usize,
    errors: usize,

    status: String,
    status_error: bool,
    status_until: Option<Instant>,
    last_destination: Option<PathBuf>,

    previews: preview::PreviewService,
    media: MediaEngine,
    volume: f32,

    /// Empêche Ctrl+Z de « restaurer » un envoi à la corbeille.
    trash_block_undo: bool,
    create_draft: Option<CreateFolderDraft>,
    dialog: DialogKind,

    report_text: Option<String>,
    crash_notice: Option<String>,
    crash_file: Option<String>,
    last_seen_crash: Option<String>,

    ffmpeg_install: Option<FfmpegInstallView>,
    ffmpeg_job: Option<ffmpeg::InstallJob>,
    ffmpeg_prompt_pending: bool,
    ffmpeg_prompt_dismissed: bool,
}

impl AppState {
    pub fn new(ctx: egui::Context) -> Self {
        let loaded = config::load();
        let lang = loaded.language.unwrap_or_else(Language::detect);
        report::set_language(lang);
        let favorites = loaded.favorites;
        let crash = report::check_crash(loaded.last_seen_crash.as_deref(), lang);
        let ffmpeg_missing = media::ffmpeg_path().is_none();
        let ask_ffmpeg = ffmpeg_missing && !loaded.ffmpeg_prompt_dismissed;
        let ffmpeg_prompt_pending = ask_ffmpeg && crash.is_some();
        let dialog = if ask_ffmpeg && !ffmpeg_prompt_pending {
            DialogKind::FfmpegInstall
        } else {
            DialogKind::None
        };

        Self {
            lang,
            screen: Screen::Welcome,
            pending_files: Vec::new(),
            pending_folder: None,
            depth: ScanDepth::Direct,
            destinations: favorites.clone(),
            favorites,
            queue: VecDeque::new(),
            current: None,
            history: History::default(),
            folders: Vec::new(),
            folder_page: 0,
            index: 0,
            total: 0,
            moved: 0,
            kept: 0,
            trashed: 0,
            errors: 0,
            status: String::new(),
            status_error: false,
            status_until: None,
            last_destination: None,
            previews: preview::PreviewService::new(ctx),
            media: MediaEngine::new(loaded.volume, lang),
            volume: loaded.volume.clamp(0.0, 1.0),
            trash_block_undo: false,
            create_draft: None,
            dialog,
            report_text: None,
            crash_notice: crash.as_ref().map(|crash| crash.body.clone()),
            crash_file: crash.map(|crash| crash.file_name),
            last_seen_crash: loaded.last_seen_crash,
            ffmpeg_install: (dialog == DialogKind::FfmpegInstall)
                .then(|| FfmpegInstallView::initial(false)),
            ffmpeg_job: None,
            ffmpeg_prompt_pending,
            ffmpeg_prompt_dismissed: loaded.ffmpeg_prompt_dismissed,
        }
    }

    pub fn previews_mut(&mut self) -> &mut preview::PreviewService {
        &mut self.previews
    }

    pub fn previews_pending(&self) -> bool {
        self.previews.has_pending()
    }

    pub fn media_active(&self) -> bool {
        self.media.is_active()
    }

    /// Vrai tant qu'un téléchargement/extraction FFmpeg tourne en arrière-plan.
    pub fn ffmpeg_install_active(&self) -> bool {
        self.ffmpeg_job.is_some()
    }

    /// Fait avancer l'installation FFmpeg et met à jour la modale.
    pub fn poll_ffmpeg_install(&mut self) {
        let events = match &self.ffmpeg_job {
            Some(job) => ffmpeg::drain(&job.receiver, self.lang),
            None => Vec::new(),
        };

        let mut terminal = None;
        let mut cancelled = false;

        for event in events {
            match event {
                ffmpeg::InstallEvent::Progress {
                    phase,
                    fraction,
                    detail,
                } => {
                    if terminal.is_none() && !cancelled {
                        if let Some(view) = &mut self.ffmpeg_install {
                            view.phase = phase;
                            view.fraction = fraction;
                            view.detail = detail;
                        }
                    }
                }
                ffmpeg::InstallEvent::Finished(result) => {
                    // Le premier événement terminal fait foi : un échec ne doit
                    // jamais écraser un succès déjà reçu dans le même cycle.
                    if terminal.is_none() && !cancelled {
                        terminal = Some(result);
                    }
                }
                ffmpeg::InstallEvent::Cancelled => cancelled = true,
            }
        }

        if !cancelled && terminal.is_none() {
            return;
        }

        self.ffmpeg_job = None;
        media::refresh_ffmpeg_path();

        // Le disque est la source de vérité : si ffmpeg.exe a été installé juste
        // avant une annulation ou un échec signalé, l'installation a réussi.
        if let Some(path) = ffmpeg::installed_exe() {
            self.media.refresh_ffmpeg();
            if let Some(view) = &mut self.ffmpeg_install {
                view.phase = FfmpegPhase::Ready;
                view.fraction = Some(1.0);
                view.detail = format!(
                    "{} {}",
                    self.lang
                        .pick("Installé dans", "Installed in", "Instalado en"),
                    path.display()
                );
            }
            self.set_status(
                self.lang.pick(
                    "FFmpeg installé — lecture vidéo activée.",
                    "FFmpeg installed — video playback enabled.",
                    "FFmpeg instalado — reproducción de vídeo activada.",
                ),
                false,
            );
            return;
        }

        if cancelled {
            if let Some(view) = &mut self.ffmpeg_install {
                let never_ask = view.never_ask;
                *view = FfmpegInstallView::initial(never_ask);
            }
            self.set_status(
                self.lang.pick(
                    "Installation de FFmpeg annulée.",
                    "FFmpeg installation cancelled.",
                    "Instalación de FFmpeg cancelada.",
                ),
                false,
            );
            return;
        }

        match terminal {
            Some(Ok(path)) => {
                self.media.refresh_ffmpeg();
                if let Some(view) = &mut self.ffmpeg_install {
                    view.phase = FfmpegPhase::Ready;
                    view.fraction = Some(1.0);
                    view.detail = format!(
                        "{} {}",
                        self.lang
                            .pick("Installé dans", "Installed in", "Instalado en"),
                        path.display()
                    );
                }
                self.set_status(
                    self.lang.pick(
                        "FFmpeg installé — lecture vidéo activée.",
                        "FFmpeg installed — video playback enabled.",
                        "FFmpeg instalado — reproducción de vídeo activada.",
                    ),
                    false,
                );
            }
            Some(Err(error)) => {
                report::note_error(
                    self.lang.pick(
                        "Installation FFmpeg",
                        "FFmpeg installation",
                        "Instalación de FFmpeg",
                    ),
                    &error,
                );
                if let Some(view) = &mut self.ffmpeg_install {
                    view.phase = FfmpegPhase::Failed;
                    view.fraction = None;
                    view.detail = error;
                }
                self.set_status(
                    self.lang.pick(
                        "Installation de FFmpeg impossible.",
                        "FFmpeg installation failed.",
                        "No se pudo instalar FFmpeg.",
                    ),
                    true,
                );
            }
            None => {}
        }
    }

    fn open_ffmpeg_install(&mut self) {
        if media::ffmpeg_path().is_none() && ffmpeg::installed_exe().is_some() {
            media::refresh_ffmpeg_path();
        }

        if media::ffmpeg_path().is_some() {
            self.set_status(
                self.lang.pick(
                    "FFmpeg est déjà disponible.",
                    "FFmpeg is already available.",
                    "FFmpeg ya está disponible.",
                ),
                false,
            );
            return;
        }

        self.dialog = DialogKind::FfmpegInstall;
        if self.ffmpeg_install.is_none() {
            self.ffmpeg_install = Some(FfmpegInstallView::initial(false));
        }
    }

    fn start_ffmpeg_install(&mut self) {
        if self.ffmpeg_job.is_some() {
            return;
        }

        // Vérifie le disque, pas seulement le cache : évite de retélécharger
        // 83 Mo si ffmpeg.exe a déjà été installé.
        if media::ffmpeg_path().is_none() && ffmpeg::installed_exe().is_some() {
            media::refresh_ffmpeg_path();
        }

        if media::ffmpeg_path().is_some() {
            if let Some(view) = &mut self.ffmpeg_install {
                view.phase = FfmpegPhase::Ready;
                view.fraction = Some(1.0);
                view.detail = self
                    .lang
                    .pick(
                        "FFmpeg est déjà disponible.",
                        "FFmpeg is already available.",
                        "FFmpeg ya está disponible.",
                    )
                    .to_string();
            }
            self.set_status(
                self.lang.pick(
                    "FFmpeg est déjà disponible.",
                    "FFmpeg is already available.",
                    "FFmpeg ya está disponible.",
                ),
                false,
            );
            return;
        }

        if !platform::supports_ffmpeg_auto_install() {
            if let Some(view) = &mut self.ffmpeg_install {
                view.phase = FfmpegPhase::Failed;
                view.fraction = None;
                view.detail = platform::ffmpeg_missing_hint(self.lang).to_string();
            }
            self.set_status(
                self.lang.pick(
                    "FFmpeg reste introuvable. Installez-le avec votre gestionnaire de paquets.",
                    "FFmpeg is still missing. Install it with your package manager.",
                    "FFmpeg sigue sin encontrarse. Instálalo con tu gestor de paquetes.",
                ),
                true,
            );
            return;
        }

        let never_ask = self
            .ffmpeg_install
            .as_ref()
            .map(|view| view.never_ask)
            .unwrap_or(false);

        self.dialog = DialogKind::FfmpegInstall;
        self.ffmpeg_install = Some(FfmpegInstallView {
            phase: FfmpegPhase::Downloading,
            fraction: Some(0.0),
            detail: self
                .lang
                .pick(
                    "Préparation du téléchargement…",
                    "Preparing download…",
                    "Preparando la descarga…",
                )
                .to_string(),
            never_ask,
        });
        self.ffmpeg_job = Some(ffmpeg::start(self.lang));
        self.set_status(
            self.lang.pick(
                "Installation de FFmpeg en cours…",
                "FFmpeg installation in progress…",
                "Instalación de FFmpeg en curso…",
            ),
            false,
        );
    }

    fn cancel_ffmpeg_install(&mut self) {
        if let Some(job) = &self.ffmpeg_job {
            job.cancel();
            if let Some(view) = &mut self.ffmpeg_install {
                view.detail = self
                    .lang
                    .pick("Annulation…", "Cancelling…", "Cancelando…")
                    .to_string();
            }
        } else if let Some(view) = &mut self.ffmpeg_install {
            let never_ask = view.never_ask;
            *view = FfmpegInstallView::initial(never_ask);
        }
    }

    fn dismiss_ffmpeg_prompt(&mut self, never: bool) {
        if let Some(job) = self.ffmpeg_job.take() {
            job.cancel();
        }

        self.dialog = DialogKind::None;
        self.ffmpeg_install = None;

        if never && !self.ffmpeg_prompt_dismissed {
            self.ffmpeg_prompt_dismissed = true;
            self.save_config();
            self.set_status(
                self.lang.pick(
                    "FFmpeg ne sera plus proposé au démarrage.",
                    "FFmpeg will no longer be offered at startup.",
                    "FFmpeg ya no se ofrecerá al iniciar.",
                ),
                false,
            );
        } else {
            self.set_status(
                self.lang.pick(
                    "Installation de FFmpeg reportée.",
                    "FFmpeg installation postponed.",
                    "Instalación de FFmpeg aplazada.",
                ),
                false,
            );
        }
    }

    fn close_dialog(&mut self) {
        if self.dialog == DialogKind::FfmpegInstall {
            if let Some(job) = self.ffmpeg_job.take() {
                job.cancel();
            }
            self.ffmpeg_install = None;
        }

        self.dialog = DialogKind::None;
        self.create_draft = None;
        self.report_text = None;
    }

    pub fn handle_dropped(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|input| input.raw.dropped_files.clone());
        if dropped.is_empty() {
            return;
        }

        if self.screen != Screen::Welcome {
            self.reset_session();
        }

        let mut added = 0usize;
        for file in dropped {
            let Some(path) = file.path else { continue };
            if path.is_dir() {
                if self.pending_folder.is_none() {
                    self.pending_folder = Some(path);
                }
            } else if path.is_file() && !self.pending_files.contains(&path) {
                self.pending_files.push(path);
                added += 1;
            }
        }

        if added > 0 {
            let pattern = self.lang.pick(
                "{added} fichier(s) ajouté(s).",
                "{added} file(s) added.",
                "{added} archivo(s) añadido(s).",
            );
            self.set_status(pattern.replace("{added}", &added.to_string()), false);
        } else if self.pending_folder.is_some() {
            self.set_status(
                self.lang.pick(
                    "Dossier ajouté comme source.",
                    "Folder added as a source.",
                    "Carpeta añadida como fuente.",
                ),
                false,
            );
        }
    }

    pub fn build_view(&mut self, ctx: &egui::Context) -> AppView {
        if status_is_expired(self.status_until, Instant::now()) {
            self.status.clear();
            self.status_error = false;
            self.status_until = None;
        }

        let current_meta = self.current.as_ref().map(|item| {
            (
                item.name.clone(),
                item.path.clone(),
                item.kind_label.clone(),
                item.meta.clone(),
            )
        });

        if let Some((_, path, _, _)) = &current_meta {
            self.previews.request(path);
        }

        let preview_pending = current_meta
            .as_ref()
            .map(|(_, path, _, _)| self.previews.is_pending(path))
            .unwrap_or(false);

        let mut media_view = if let Some((_, path, _, _)) = &current_meta {
            self.previews.request(path);
            self.media.prepare(path);
            self.media.view(ctx, path)
        } else {
            MediaView::empty()
        };

        if let Some((_, path, _, _)) = &current_meta {
            if media_view.texture.is_none() {
                media_view.texture = self.previews.texture(ctx, path);
            }
            if let Some((text, truncated)) = self.previews.text(path) {
                media_view.text = Some(text);
                media_view.text_truncated = truncated;
            }
        }

        media_view.volume = self.volume;

        let current = current_meta.map(|(name, path, kind_label, meta)| FileView {
            lang: self.lang,
            name,
            path,
            kind_label,
            meta,
            media: media_view,
            preview_pending,
        });

        let folder_pages = ((self.folders.len() + PAGE_SIZE - 1) / PAGE_SIZE).max(1);
        let folder_page = self.folder_page.min(folder_pages - 1);

        let create_folder = self.create_draft.as_ref().map(|draft| CreateFolderView {
            name: draft.name.clone(),
            parent: draft.parent.clone(),
            favorite: draft.favorite,
            error: draft.error.clone(),
        });

        AppView {
            lang: self.lang,
            screen: self.screen,
            current,
            folders: self
                .folders
                .iter()
                .map(|folder| FolderView {
                    name: folder.name.clone(),
                    path: folder.path.clone(),
                    file_count: folder.count,
                })
                .collect(),
            index: self.index,
            total: self.total,
            moved: self.moved,
            kept: self.kept,
            trashed: self.trashed,
            errors: self.errors,
            can_undo: self.history.can_undo(),
            status: self.status.clone(),
            status_error: self.status_error,
            status_until: self.status_until,
            selected_depth: self.depth,
            favorite_paths: self.favorites.clone(),
            destination_paths: self.destinations.clone(),
            pending_files: self.pending_files.clone(),
            pending_folder: self.pending_folder.clone(),
            last_destination: self.last_destination.clone(),
            folder_page,
            folder_pages,
            dialog: self.dialog,
            create_folder,
            report_text: if self.dialog == DialogKind::Report {
                self.report_text.clone()
            } else {
                None
            },
            crash_notice: self.crash_notice.clone(),
            ffmpeg_install: self.ffmpeg_install.clone(),
            video_ready: self.media.video_ready(),
            audio_ready: self.media.audio_ready(),
        }
    }

    pub fn apply(&mut self, action: UiAction, ctx: &egui::Context) {
        match action {
            UiAction::PickFiles => self.pick_files(),
            UiAction::PickFolder => self.pick_folder(),
            UiAction::AddDestinationFolders => self.pick_destinations(),
            UiAction::ToggleFavorite(path) => self.toggle_favorite(path),
            UiAction::SaveFavorite(path) => self.save_favorite(path),
            UiAction::RemoveFavorite(path) => self.remove_favorite(&path),
            UiAction::RemoveDestination(path) => self.remove_destination(&path),
            UiAction::SetLanguage(lang) => self.set_language(lang),
            UiAction::ClearSources => {
                self.pending_files.clear();
                self.pending_folder = None;
                self.set_status(
                    self.lang
                        .pick("Sources vidées.", "Sources cleared.", "Fuentes vaciadas."),
                    false,
                );
            }
            UiAction::SetDepth(depth) => self.depth = depth,
            UiAction::Start => self.start(),
            UiAction::ChooseFolder(path) => self.choose_folder(path),
            UiAction::KeepCurrent => self.keep_current(),
            UiAction::Undo => self.undo(),
            UiAction::TrashCurrent => self.trash_current(),
            UiAction::PageFolders(delta) => {
                let pages = ((self.folders.len() + PAGE_SIZE - 1) / PAGE_SIZE).max(1);
                let next = self.folder_page as i32 + delta;
                self.folder_page = next.clamp(0, pages as i32 - 1) as usize;
            }
            UiAction::PlayPause => self.media.toggle(),
            UiAction::StopPlayback => self.media.stop(),
            UiAction::Seek(position) => self.media.seek(position),
            UiAction::SetVolume(volume) => {
                self.volume = volume.clamp(0.0, 1.0);
                self.media.set_volume(self.volume);
            }
            UiAction::OpenCreateFolder => self.open_create_folder(),
            UiAction::SetFolderName(name) => {
                if let Some(draft) = &mut self.create_draft {
                    draft.name = name;
                    draft.error = None;
                }
            }
            UiAction::ChooseFolderParent => self.choose_folder_parent(),
            UiAction::SetFolderFavorite(favorite) => {
                if let Some(draft) = &mut self.create_draft {
                    draft.favorite = favorite;
                }
            }
            UiAction::SubmitCreateFolder => self.submit_create_folder(),
            UiAction::CloseDialog => {
                self.close_dialog();
            }
            UiAction::OpenReport => {
                self.report_text = Some(self.build_report());
                self.dialog = DialogKind::Report;
            }
            UiAction::CopyReport => {
                let text = self
                    .report_text
                    .clone()
                    .unwrap_or_else(|| self.build_report());
                ctx.copy_text(text);
                self.set_status(
                    self.lang.pick(
                        "Rapport copié dans le presse-papiers.",
                        "Report copied to the clipboard.",
                        "Informe copiado al portapapeles.",
                    ),
                    false,
                );
            }
            UiAction::OpenReportFolder => {
                if report::open_reports_folder() {
                    self.set_status(
                        self.lang.pick(
                            "Dossier des rapports ouvert.",
                            "Reports folder opened.",
                            "Carpeta de informes abierta.",
                        ),
                        false,
                    );
                } else {
                    self.fail(
                        self.lang.pick("Rapport", "Report", "Informe"),
                        self.lang.pick(
                            "impossible d'ouvrir le dossier des rapports",
                            "could not open the reports folder",
                            "no se pudo abrir la carpeta de informes",
                        ),
                    );
                }
            }
            UiAction::DismissCrashNotice => {
                self.crash_notice = None;
                if let Some(file) = self.crash_file.take() {
                    self.last_seen_crash = Some(file);
                    self.save_config();
                }
                if self.ffmpeg_prompt_pending {
                    self.ffmpeg_prompt_pending = false;
                    if media::ffmpeg_path().is_none() {
                        self.dialog = DialogKind::FfmpegInstall;
                        self.ffmpeg_install = Some(FfmpegInstallView::initial(false));
                    }
                }
            }
            UiAction::OpenFfmpegInstall => self.open_ffmpeg_install(),
            UiAction::InstallFfmpeg | UiAction::RetryFfmpegInstall => self.start_ffmpeg_install(),
            UiAction::CancelFfmpegInstall => self.cancel_ffmpeg_install(),
            UiAction::SetFfmpegNeverAsk(never) => {
                if let Some(view) = &mut self.ffmpeg_install {
                    view.never_ask = never;
                }
            }
            UiAction::DismissFfmpegPrompt(never) => self.dismiss_ffmpeg_prompt(never),
            UiAction::OpenFfmpegPage => {
                if ffmpeg::open_page() {
                    self.set_status(
                        self.lang.pick(
                            "Page de téléchargement de FFmpeg ouverte.",
                            "FFmpeg download page opened.",
                            "Página de descarga de FFmpeg abierta.",
                        ),
                        false,
                    );
                } else {
                    self.fail(
                        "FFmpeg",
                        self.lang.pick(
                            "impossible d'ouvrir la page de téléchargement",
                            "could not open the download page",
                            "no se pudo abrir la página de descarga",
                        ),
                    );
                }
            }
            UiAction::OpenLastDestination => self.open_last_destination(),
            UiAction::BackToWelcome => self.reset_session(),
            UiAction::Quit => {
                self.save_config();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    fn pick_files(&mut self) {
        if let Some(files) = rfd::FileDialog::new()
            .set_title(
                self.lang
                    .pick("Choisir des fichiers", "Choose files", "Elegir archivos"),
            )
            .pick_files()
        {
            for file in files {
                if !self.pending_files.contains(&file) {
                    self.pending_files.push(file);
                }
            }
            let pattern = self.lang.pick(
                "{} fichier(s) sélectionné(s).",
                "{} file(s) selected.",
                "{} archivo(s) seleccionado(s).",
            );
            self.set_status(
                pattern.replace("{}", &self.pending_files.len().to_string()),
                false,
            );
        }
    }

    fn pick_folder(&mut self) {
        if let Some(folder) = rfd::FileDialog::new()
            .set_title(self.lang.pick(
                "Choisir un dossier source",
                "Choose a source folder",
                "Elegir una carpeta de origen",
            ))
            .pick_folder()
        {
            self.pending_folder = Some(folder);
            self.set_status(
                self.lang.pick(
                    "Dossier source sélectionné.",
                    "Source folder selected.",
                    "Carpeta de origen seleccionada.",
                ),
                false,
            );
        }
    }

    fn pick_destinations(&mut self) {
        let Some(folders) = rfd::FileDialog::new()
            .set_title(self.lang.pick(
                "Choisir les dossiers destinations",
                "Choose destination folders",
                "Elegir carpetas de destino",
            ))
            .pick_folders()
        else {
            return;
        };

        let mut added = 0usize;

        for folder in folders {
            if !folder.is_dir() || self.destinations.contains(&folder) {
                continue;
            }

            self.destinations.push(folder.clone());

            if self.screen == Screen::Sorting
                && !self.folders.iter().any(|state| state.path == folder)
            {
                self.folders.push(FolderState {
                    name: folder_name(&folder),
                    count: scan::count_files(&folder),
                    path: folder,
                });
            }

            added += 1;
        }

        if self.screen == Screen::Sorting {
            self.clamp_page();
        }

        if added > 0 {
            let pattern = self.lang.pick(
                "{added} dossier(s) ajouté(s) aux destinations.",
                "{added} folder(s) added to destinations.",
                "{added} carpeta(s) añadida(s) a los destinos.",
            );
            self.set_status(pattern.replace("{added}", &added.to_string()), false);
        } else {
            self.set_status(
                self.lang.pick(
                    "Ces dossiers sont déjà présents.",
                    "These folders are already present.",
                    "Estas carpetas ya están presentes.",
                ),
                false,
            );
        }
    }

    fn toggle_favorite(&mut self, path: PathBuf) {
        if let Some(index) = self.destinations.iter().position(|item| item == &path) {
            self.destinations.remove(index);
        } else {
            self.destinations.push(path);
        }
    }

    fn save_favorite(&mut self, path: PathBuf) {
        if !self.favorites.contains(&path) {
            self.favorites.push(path.clone());
            self.save_config();
        }
        if !self.destinations.contains(&path) {
            self.destinations.push(path);
        }
    }

    fn remove_favorite(&mut self, path: &Path) {
        self.favorites.retain(|item| item != path);
        self.destinations.retain(|item| item != path);
        self.save_config();
    }

    fn remove_destination(&mut self, path: &Path) {
        self.destinations.retain(|item| item != path);
        self.folders.retain(|folder| folder.path != path);
        self.clamp_page();
    }

    fn start(&mut self) {
        let mut files = self.pending_files.clone();

        if let Some(folder) = &self.pending_folder {
            if self
                .destinations
                .iter()
                .any(|dest| folder.starts_with(dest))
            {
                self.set_status(
                    self.lang.pick(
                        "Le dossier source est aussi un dossier destination : choisissez un autre dossier.",
                        "The source folder is also a destination: choose another folder.",
                        "La carpeta de origen también es una carpeta de destino: elige otra carpeta.",
                    ),
                    true,
                );
                return;
            }

            let scanned = scan::scan_folder(folder, self.depth, &self.destinations);
            if scanned.len() > scan::MAX_SCAN_FILES {
                self.set_status(
                    self.lang.pick(
                        "Trop de fichiers (plus de 50 000) : choisissez un dossier plus précis.",
                        "Too many files (over 50,000): choose a narrower folder.",
                        "Demasiados archivos (más de 50 000): elige una carpeta más concreta.",
                    ),
                    true,
                );
                return;
            }
            files.extend(scanned);
        }

        if files.is_empty() {
            self.set_status(
                self.lang.pick(
                    "Choisissez des fichiers ou un dossier source.",
                    "Choose files or a source folder.",
                    "Elige archivos o una carpeta de origen.",
                ),
                true,
            );
            return;
        }

        files.retain(|path| path.is_file());
        files.sort();
        files.dedup();

        if files.is_empty() {
            self.set_status(
                self.lang.pick(
                    "Aucun fichier à trier dans cette source.",
                    "No files to sort in this source.",
                    "No hay archivos para clasificar en esta fuente.",
                ),
                true,
            );
            return;
        }

        self.media.stop();

        self.folders = self
            .destinations
            .iter()
            .map(|path| FolderState {
                name: folder_name(path),
                path: path.clone(),
                count: scan::count_files(path),
            })
            .collect();

        self.queue = files
            .into_iter()
            .map(|path| FileItem::new(path, self.lang))
            .collect();
        // Les sources ne servent plus pendant le tri : on libère la liste pour
        // éviter de la cloner à chaque image de l'aperçu vidéo.
        self.pending_files.clear();
        self.pending_folder = None;
        self.total = self.queue.len();
        self.current = None;
        self.history.clear();
        self.folder_page = 0;
        self.index = 0;
        self.moved = 0;
        self.kept = 0;
        self.trashed = 0;
        self.errors = 0;
        self.last_destination = None;
        self.trash_block_undo = false;
        self.screen = Screen::Sorting;

        self.advance_to_next();

        if self.current.is_none() {
            self.screen = Screen::Summary;
        }

        self.set_status(String::new(), false);
        self.refresh_previews();
    }

    fn choose_folder(&mut self, destination: PathBuf) {
        let Some(item) = self.current.take() else {
            return;
        };

        self.media.stop();

        match ops::move_to_destination(&item.path, &destination, self.lang) {
            Ok(outcome) => {
                if let Some(folder) = self.folders.iter_mut().find(|f| f.path == destination) {
                    folder.count += 1;
                }
                self.history.push(HistoryEntry::moved(
                    item.path.clone(),
                    outcome.final_path,
                    destination.clone(),
                ));
                self.moved += 1;
                self.trash_block_undo = false;
                self.last_destination = Some(destination.clone());
                let pattern = self.lang.pick(
                    "« {name} » rangé dans « {dest} ».",
                    "\"{name}\" filed into \"{dest}\".",
                    "«{name}» guardado en «{dest}».",
                );
                self.set_status(
                    pattern
                        .replace("{dest}", &folder_name(&destination))
                        .replace("{name}", &item.name),
                    false,
                );
                self.advance_after_decision();
            }
            Err(error) => {
                self.current = Some(item);
                self.errors += 1;
                self.fail(self.lang.pick("Déplacement", "Move", "Movimiento"), error);
            }
        }
    }

    fn keep_current(&mut self) {
        let Some(item) = self.current.take() else {
            return;
        };

        self.media.stop();
        self.history.push(HistoryEntry::kept(item.path.clone()));
        self.kept += 1;
        self.trash_block_undo = false;
        let pattern = self
            .lang
            .pick("« {} » conservé.", "\"{}\" kept.", "«{}» conservado.");
        self.set_status(pattern.replace("{}", &item.name), false);
        self.advance_after_decision();
    }

    fn trash_current(&mut self) {
        let Some(item) = self.current.take() else {
            return;
        };

        self.media.stop();

        match ops::to_trash(&item.path, self.lang) {
            Ok(()) => {
                self.trashed += 1;
                self.trash_block_undo = true;
                self.advance_after_decision();
                let trash = platform::trash_name(self.lang);
                let pattern = self.lang.pick(
                    "« {name} » envoyé à la {trash} — restaurez-le depuis la {trash}.",
                    "\"{name}\" moved to the {trash} — restore it from the {trash}.",
                    "«{name}» enviado a la {trash} — restáuralo desde la {trash}.",
                );
                self.set_status(
                    pattern
                        .replace("{trash}", trash)
                        .replace("{name}", &item.name),
                    false,
                );
            }
            Err(error) => {
                self.current = Some(item);
                self.errors += 1;
                self.fail(self.lang.pick("Corbeille", "Trash", "Papelera"), error);
            }
        }
    }

    fn advance_after_decision(&mut self) {
        self.advance_to_next();
        if self.current.is_none() {
            self.index = self.total;
            self.screen = Screen::Summary;
        }
        self.refresh_previews();
    }

    fn advance_to_next(&mut self) {
        self.media.stop();
        self.current = self.queue.pop_front();

        if let Some(item) = &self.current {
            self.index += 1;
            self.previews.request(&item.path);
            self.media.prepare(&item.path);
        }
    }

    fn undo(&mut self) {
        if self.trash_block_undo {
            self.trash_block_undo = false;
            let trash = platform::trash_name(self.lang);
            let pattern = self.lang.pick(
                "La {} ne s'annule pas ici : restaurez le fichier depuis la {}.",
                "The {} cannot be undone here: restore the file from the {}.",
                "La {} no se puede deshacer aquí: restaura el archivo desde la {}.",
            );
            self.set_status(pattern.replace("{}", trash), true);
            return;
        }

        let Some(entry) = self.history.pop() else {
            self.set_status(
                self.lang.pick(
                    "Rien à annuler.",
                    "Nothing to undo.",
                    "No hay nada que deshacer.",
                ),
                true,
            );
            return;
        };

        self.media.stop();

        match entry.kind.clone() {
            ActionKind::Kept => {
                self.kept = self.kept.saturating_sub(1);
                self.requeue_current();
                self.current = Some(FileItem::new(entry.before, self.lang));
                self.set_status(
                    self.lang.pick(
                        "Conservation annulée.",
                        "Keep undone.",
                        "Conservación deshecha.",
                    ),
                    false,
                );
            }
            ActionKind::Moved { to_dir } => match ops::undo(&entry, self.lang) {
                Ok(restored) => {
                    self.moved = self.moved.saturating_sub(1);
                    if let Some(folder) = self.folders.iter_mut().find(|f| f.path == to_dir) {
                        folder.count = folder.count.saturating_sub(1);
                    }
                    self.requeue_current();
                    self.current = Some(FileItem::new(restored, self.lang));
                    self.set_status(
                        self.lang.pick(
                            "Déplacement annulé.",
                            "Move undone.",
                            "Movimiento deshecho.",
                        ),
                        false,
                    );
                }
                Err(error) => {
                    self.history.push(entry);
                    self.errors += 1;
                    self.fail(self.lang.pick("Annulation", "Undo", "Deshacer"), error);
                    return;
                }
            },
        }

        self.screen = Screen::Sorting;
        self.index = self.index.saturating_sub(1).max(1);
        if let Some(item) = &self.current {
            self.previews.request(&item.path);
            self.media.prepare(&item.path);
        }
        self.refresh_previews();
    }

    fn requeue_current(&mut self) {
        if let Some(item) = self.current.take() {
            self.queue.push_front(item);
        }
    }

    fn refresh_previews(&mut self) {
        let mut keep = HashSet::new();

        if let Some(item) = &self.current {
            keep.insert(item.path.clone());
            self.previews.request(&item.path);
        }

        for item in self.queue.iter().take(4) {
            keep.insert(item.path.clone());
            self.previews.request(&item.path);
        }

        self.previews.trim(&keep);
    }

    fn open_create_folder(&mut self) {
        let parent = self
            .current
            .as_ref()
            .and_then(|item| item.path.parent().map(|parent| parent.to_path_buf()))
            .or_else(|| self.pending_folder.clone())
            .or_else(|| self.destinations.first().cloned());

        self.create_draft = Some(CreateFolderDraft {
            name: String::new(),
            parent,
            favorite: true,
            error: None,
        });
        self.dialog = DialogKind::CreateFolder;
    }

    fn choose_folder_parent(&mut self) {
        let start = self
            .create_draft
            .as_ref()
            .and_then(|draft| draft.parent.clone());

        let mut dialog = rfd::FileDialog::new().set_title(self.lang.pick(
            "Dossier parent du nouveau dossier",
            "Parent folder for the new folder",
            "Carpeta principal de la nueva carpeta",
        ));
        if let Some(start) = start {
            dialog = dialog.set_directory(start);
        }

        if let Some(folder) = dialog.pick_folder() {
            if let Some(draft) = &mut self.create_draft {
                draft.parent = Some(folder);
                draft.error = None;
            }
        }
    }

    fn submit_create_folder(&mut self) {
        let Some(draft) = self.create_draft.clone() else {
            return;
        };

        let Some(parent) = draft.parent.clone() else {
            if let Some(draft) = &mut self.create_draft {
                draft.error = Some(
                    self.lang
                        .pick(
                            "Choisissez un dossier parent.",
                            "Choose a parent folder.",
                            "Elige una carpeta principal.",
                        )
                        .to_string(),
                );
            }
            return;
        };

        match ops::create_folder(&parent, &draft.name, self.lang) {
            Ok(path) => {
                if !self.destinations.contains(&path) {
                    self.destinations.push(path.clone());
                }
                if draft.favorite && !self.favorites.contains(&path) {
                    self.favorites.push(path.clone());
                    self.save_config();
                }
                if self.screen == Screen::Sorting
                    && !self.folders.iter().any(|folder| folder.path == path)
                {
                    self.folders.push(FolderState {
                        name: folder_name(&path),
                        path: path.clone(),
                        count: 0,
                    });
                    self.clamp_page();
                }

                self.create_draft = None;
                self.dialog = DialogKind::None;
                let pattern = self.lang.pick(
                    "Dossier « {} » créé.",
                    "Folder \"{}\" created.",
                    "Carpeta «{}» creada.",
                );
                self.set_status(pattern.replace("{}", &folder_name(&path)), false);

                if self.current.is_some() {
                    self.choose_folder(path);
                }
            }
            Err(error) => {
                report::note_error(
                    self.lang.pick(
                        "Création de dossier",
                        "Folder creation",
                        "Creación de carpeta",
                    ),
                    &error,
                );
                if let Some(draft) = &mut self.create_draft {
                    draft.error = Some(error);
                }
            }
        }
    }

    fn clamp_page(&mut self) {
        let pages = ((self.folders.len() + PAGE_SIZE - 1) / PAGE_SIZE).max(1);
        self.folder_page = self.folder_page.min(pages - 1);
    }

    fn reset_session(&mut self) {
        self.save_config();
        self.media.stop();
        if let Some(job) = self.ffmpeg_job.take() {
            job.cancel();
        }
        self.ffmpeg_install = None;
        self.screen = Screen::Welcome;
        self.queue.clear();
        self.current = None;
        self.history.clear();
        self.folders.clear();
        self.pending_files.clear();
        self.pending_folder = None;
        self.folder_page = 0;
        self.index = 0;
        self.total = 0;
        self.moved = 0;
        self.kept = 0;
        self.trashed = 0;
        self.errors = 0;
        self.last_destination = None;
        self.trash_block_undo = false;
        self.create_draft = None;
        self.dialog = DialogKind::None;
        self.set_status(
            self.lang
                .pick("Nouvelle session.", "New session.", "Nueva sesión."),
            false,
        );
    }

    fn open_last_destination(&mut self) {
        let Some(path) = &self.last_destination else {
            self.set_status(
                self.lang.pick(
                    "Aucun dossier à ouvrir.",
                    "No folder to open.",
                    "No hay ninguna carpeta que abrir.",
                ),
                true,
            );
            return;
        };

        if !platform::open_path(path) {
            self.fail(
                self.lang.pick("Ouverture", "Open", "Abrir"),
                self.lang.pick(
                    "impossible d'ouvrir le dossier",
                    "could not open the folder",
                    "no se pudo abrir la carpeta",
                ),
            );
        }
    }

    fn set_language(&mut self, lang: Language) {
        self.lang = lang;

        if let Some(item) = &mut self.current {
            item.refresh_labels(lang);
        }
        for item in &mut self.queue {
            item.refresh_labels(lang);
        }

        self.media.set_language(lang);
        self.previews.set_language(lang);
        report::set_language(lang);
        self.save_config();

        let message = match lang {
            Language::Fr => "Langue : français.",
            Language::En => "Language: English.",
            Language::Es => "Idioma: español.",
        };
        self.set_status(message, false);
    }

    /// Construit le rapport affiché dans la fenêtre « Rapport ».
    pub fn build_report(&self) -> String {
        let mut text = String::new();
        let title = match self.lang {
            Language::Fr => "rapport d'erreurs",
            Language::En => "error report",
            Language::Es => "informe de errores",
        };
        let developed = match self.lang {
            Language::Fr => "Développé par Katsu",
            Language::En => "Developed by Katsu",
            Language::Es => "Desarrollado por Katsu",
        };
        let generated = match self.lang {
            Language::Fr => "Généré le",
            Language::En => "Generated on",
            Language::Es => "Generado el",
        };
        let session = match self.lang {
            Language::Fr => "Session démarrée le",
            Language::En => "Session started on",
            Language::Es => "Sesión iniciada el",
        };
        let system = match self.lang {
            Language::Fr => "Système",
            Language::En => "System",
            Language::Es => "Sistema",
        };

        text.push_str(&format!(
            "FileDater {} — {title}\n{developed}\n{generated} {}\n{session} {}\n{system} : {} {}\n\n",
            env!("CARGO_PKG_VERSION"),
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
            report::session_started(),
            std::env::consts::OS,
            std::env::consts::ARCH,
        ));

        let screen = match self.lang {
            Language::Fr => "Écran",
            Language::En => "Screen",
            Language::Es => "Pantalla",
        };
        let file = match self.lang {
            Language::Fr => "fichier",
            Language::En => "file",
            Language::Es => "archivo",
        };
        let moved = match self.lang {
            Language::Fr => "Déplacés",
            Language::En => "Moved",
            Language::Es => "Movidos",
        };
        let kept = match self.lang {
            Language::Fr => "Conservés",
            Language::En => "Kept",
            Language::Es => "Conservados",
        };
        let trash = match self.lang {
            Language::Fr => "Corbeille",
            Language::En => "Trash",
            Language::Es => "Papelera",
        };
        let errors_label = match self.lang {
            Language::Fr => "Erreurs",
            Language::En => "Errors",
            Language::Es => "Errores",
        };
        let destinations = match self.lang {
            Language::Fr => "Dossiers destinations",
            Language::En => "Destination folders",
            Language::Es => "Carpetas de destino",
        };
        let playback = match self.lang {
            Language::Fr => "Lecture vidéo (FFmpeg)",
            Language::En => "Video playback (FFmpeg)",
            Language::Es => "Reproducción de vídeo (FFmpeg)",
        };
        let available = match self.lang {
            Language::Fr => "disponible",
            Language::En => "available",
            Language::Es => "disponible",
        };
        let unavailable = match self.lang {
            Language::Fr => "indisponible",
            Language::En => "unavailable",
            Language::Es => "no disponible",
        };
        let logs = match self.lang {
            Language::Fr => "Erreurs journalisées",
            Language::En => "Logged errors",
            Language::Es => "Errores registrados",
        };
        let last_crash = match self.lang {
            Language::Fr => "Dernier rapport de crash",
            Language::En => "Last crash report",
            Language::Es => "Último informe de fallo",
        };

        text.push_str(&format!(
            "{screen} : {:?} — {file} {} / {}\n\
             {moved} : {} · {kept} : {} · {trash} : {} · {errors_label} : {}\n\
             {destinations} : {}\n\
             {playback} : {}\n\n",
            self.screen,
            self.index,
            self.total,
            self.moved,
            self.kept,
            self.trashed,
            self.errors,
            self.destinations.len(),
            if media::ffmpeg_path().is_some() {
                available
            } else {
                unavailable
            },
        ));

        let errors = report::recent_errors(50);
        text.push_str(&format!("{logs} : {}\n", errors.len()));
        for line in &errors {
            text.push_str(&format!("  - {line}\n"));
        }

        if let Some(crash) = &self.crash_notice {
            text.push_str(&format!("\n--- {last_crash} ---\n"));
            text.push_str(crash);
        }

        text
    }

    /// Sauvegarde l'état persistant (appelé à la fermeture de la fenêtre).
    pub fn save_now(&mut self) {
        self.save_config();
    }

    fn save_config(&mut self) {
        config::save(&config::Config {
            favorites: self.favorites.clone(),
            volume: self.volume,
            last_seen_crash: self.last_seen_crash.clone(),
            ffmpeg_prompt_dismissed: self.ffmpeg_prompt_dismissed,
            language: Some(self.lang),
        });
    }

    fn fail(&mut self, context: &str, message: impl Into<String>) {
        let message = message.into();
        report::note_error(context, &message);
        self.set_status(message, true);
    }

    fn set_status(&mut self, message: impl Into<String>, is_error: bool) {
        let message = message.into();
        self.status_error = is_error && !message.is_empty();
        self.status_until = if message.is_empty() {
            None
        } else {
            Some(Instant::now() + status_ttl(is_error))
        };
        self.status = message;
    }
}

fn status_ttl(is_error: bool) -> Duration {
    if is_error {
        STATUS_ERROR_TTL
    } else {
        STATUS_TTL
    }
}

fn status_is_expired(until: Option<Instant>, now: Instant) -> bool {
    until.is_some_and(|deadline| now >= deadline)
}

fn folder_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| path.display().to_string())
}

fn kind_label(path: &Path, lang: Language) -> String {
    let extension = path
        .extension()
        .map(|ext| ext.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    let label = match extension.as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "tif" | "tiff" | "ico" | "avif" => {
            lang.pick("Image", "Image", "Imagen")
        }
        "mp4" | "mkv" | "avi" | "mov" | "webm" | "wmv" | "flv" | "m4v" | "mpg" | "mpeg" | "ts"
        | "3gp" | "ogv" => lang.pick("Vidéo", "Video", "Vídeo"),
        "mp3" | "wav" | "flac" | "ogg" | "oga" | "m4a" | "aac" | "wma" | "opus" | "aiff"
        | "aif" | "alac" => "Audio",
        "pdf" => "PDF",
        "txt" | "md" | "markdown" | "rs" | "py" | "js" | "jsx" | "tsx" | "html" | "htm" | "css"
        | "json" | "toml" | "yaml" | "yml" | "csv" | "log" | "xml" | "ini" | "cfg" | "conf"
        | "sql" | "sh" | "c" | "h" | "cpp" | "hpp" | "java" | "go" | "rb" | "php" | "lua"
        | "tex" => lang.pick("Texte", "Text", "Texto"),
        "zip" | "rar" | "7z" | "tar" | "gz" | "xz" | "bz2" => {
            lang.pick("Archive", "Archive", "Archivo")
        }
        "doc" | "docx" | "docm" | "dotx" | "dotm" | "odt" | "rtf" => {
            lang.pick("Document", "Document", "Documento")
        }
        "xls" | "xlsx" | "xlsm" | "xltx" | "xltm" | "ods" => {
            lang.pick("Tableur", "Spreadsheet", "Hoja de cálculo")
        }
        "ppt" | "pptx" | "pptm" | "ppsx" | "ppsm" | "potx" | "potm" | "odp" => {
            lang.pick("Présentation", "Presentation", "Presentación")
        }
        "exe" | "msi" | "bat" | "cmd" | "ps1" => {
            lang.pick("Application", "Application", "Aplicación")
        }
        _ => lang.pick("Fichier", "File", "Archivo"),
    };

    label.to_string()
}

fn meta(path: &Path, lang: Language) -> String {
    let size = std::fs::metadata(path)
        .map(|metadata| human_size(metadata.len(), lang))
        .unwrap_or_else(|_| {
            lang.pick("taille inconnue", "unknown size", "tamaño desconocido")
                .to_string()
        });

    let extension = path
        .extension()
        .map(|ext| ext.to_string_lossy().to_uppercase())
        .unwrap_or_default();

    let mut meta = if extension.is_empty() {
        size
    } else {
        format!("{size} · {extension}")
    };

    if media::kind_of(path) == crate::contract::MediaKind::Text {
        meta.push_str(lang.pick(" · texte", " · text", " · texto"));
    }

    meta
}

fn human_size(bytes: u64, lang: Language) -> String {
    let units = match lang {
        Language::Fr => ["o", "Ko", "Mo", "Go", "To"],
        Language::En | Language::Es => ["B", "KB", "MB", "GB", "TB"],
    };

    if bytes < 1024 {
        return format!("{bytes} {}", units[0]);
    }

    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < units.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }

    format!("{value:.1} {}", units[unit])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_expires_at_its_deadline() {
        let now = Instant::now();
        assert!(!status_is_expired(None, now));
        assert!(!status_is_expired(
            Some(now + Duration::from_millis(1)),
            now
        ));
        assert!(status_is_expired(Some(now), now));
    }

    #[test]
    fn errors_stay_visible_longer_than_information() {
        assert_eq!(status_ttl(false), Duration::from_millis(4_500));
        assert_eq!(status_ttl(true), Duration::from_millis(7_000));
    }
}
