//! Tests de rendu sans fenêtre : chaque écran et chaque modale sont dessinés à
//! plusieurs formats (paysage, carré, portrait, très étroit) pour vérifier
//! l'absence de plantage et de débordement horizontal.

use std::path::PathBuf;

use eframe::egui::{self, Color32, ColorImage, Pos2, Rect, TextureOptions, Vec2};

use crate::contract::*;
use crate::i18n::Language;

use super::{draw_root, theme};

const SIZES: [(f32, f32); 11] = [
    (1920.0, 1080.0),
    (1280.0, 820.0),
    (1024.0, 768.0),
    (1000.0, 420.0),
    (900.0, 1200.0),
    (800.0, 600.0),
    (720.0, 720.0),
    (560.0, 900.0),
    (480.0, 640.0),
    (420.0, 520.0),
    (360.0, 700.0),
];

fn folder(name: &str, count: usize) -> FolderView {
    FolderView {
        name: name.to_string(),
        path: PathBuf::from(format!("C:\\Photos\\{name}")),
        file_count: count,
    }
}

fn file(ctx: &egui::Context, kind: MediaKind) -> FileView {
    let mut media = MediaView::empty();
    media.kind = kind;
    match kind {
        MediaKind::Image | MediaKind::Video => {
            media.texture = Some(ctx.load_texture(
                "test",
                ColorImage::new([160, 100], Color32::from_rgb(90, 120, 160)),
                TextureOptions::LINEAR,
            ));
        }
        MediaKind::Text => media.text = Some("Bonjour\nceci est un texte.\n".repeat(40)),
        MediaKind::Audio => {
            media.duration = Some(215.0);
            media.position = 42.0;
            media.state = PlaybackState::Playing;
            media.note =
                Some("Lecture audio indisponible : démonstration d'une note longue.".into());
        }
        MediaKind::Other => {}
    }
    if kind == MediaKind::Video {
        media.duration = Some(95.0);
        media.position = 12.0;
    }
    FileView {
        lang: Language::Fr,
        name: "Vacances été 2025 — une photo avec un nom vraiment très long.jpg".into(),
        path: PathBuf::from("C:\\Users\\Moi\\Images\\Vacances\\IMG_2025.jpg"),
        kind_label: "Image JPEG".into(),
        meta: "3,2 Mo · 12/03/2026".into(),
        media,
        preview_pending: false,
    }
}

fn base(screen: Screen) -> AppView {
    AppView {
        lang: Language::Fr,
        screen,
        current: None,
        folders: (1..=23)
            .map(|i| folder(&format!("Dossier numéro {i}"), i * 3))
            .collect(),
        index: 12,
        total: 140,
        moved: 9,
        kept: 2,
        trashed: 1,
        errors: 1,
        can_undo: true,
        status: "Fichier déplacé vers « Dossier numéro 3 ».".into(),
        status_error: false,
        status_until: Some(std::time::Instant::now() + std::time::Duration::from_secs(30)),
        selected_depth: ScanDepth::Direct,
        favorite_paths: vec![PathBuf::from("C:\\Photos\\Favori")],
        destination_paths: vec![
            PathBuf::from("C:\\Photos\\Favori"),
            PathBuf::from("C:\\Documents\\Un chemin particulièrement long\\Sous-dossier\\Encore"),
        ],
        pending_files: (0..5)
            .map(|i| PathBuf::from(format!("C:\\tmp\\fichier{i}.jpg")))
            .collect(),
        pending_folder: Some(PathBuf::from("C:\\Users\\Moi\\Images\\À trier")),
        last_destination: Some(PathBuf::from("C:\\Photos")),
        folder_page: 1,
        folder_pages: 3,
        dialog: DialogKind::None,
        create_folder: None,
        report_text: Some("FileDater 0.2.1 — rapport\nErreurs : 2\n".repeat(30)),
        crash_notice: None,
        ffmpeg_install: None,
        video_ready: false,
        audio_ready: true,
    }
}

/// Dessine l'écran et renvoie l'abscisse la plus à droite atteinte par du texte ou un
/// rectangle (ombres exclues). `Context::used_rect` ne suffit pas : il ignore ce qui
/// est rogné par une zone de défilement.
fn render(ctx: &egui::Context, view: &AppView, (w, h): (f32, f32)) -> f32 {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h))),
        ..Default::default()
    };

    let mut right = f32::MIN;
    for _ in 0..3 {
        let output = ctx.run(input.clone(), |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::none().fill(theme::BG))
                .show(ctx, |ui| {
                    draw_root(ui, view);
                });
        });

        right = f32::MIN;
        for clipped in &output.shapes {
            match &clipped.shape {
                egui::Shape::Text(_) => {
                    right = right.max(clipped.shape.visual_bounding_rect().right())
                }
                egui::Shape::Rect(rect) if rect.blur_width == 0.0 => {
                    right = right.max(rect.rect.right());
                }
                _ => {}
            }
        }
    }
    right
}

fn check(name: &str, view: &AppView, ctx: &egui::Context) {
    for size in SIZES {
        let right = render(ctx, view, size);
        assert!(
            right <= size.0 + 1.5,
            "{name} déborde à droite à {size:?} (jusqu'à x = {right})"
        );
    }
}

#[test]
fn all_screens_render_at_every_size() {
    let ctx = egui::Context::default();
    theme::apply(&ctx);

    check("accueil", &base(Screen::Welcome), &ctx);

    let mut empty = base(Screen::Welcome);
    empty.pending_files.clear();
    empty.pending_folder = None;
    empty.favorite_paths.clear();
    empty.destination_paths.clear();
    empty.video_ready = true;
    check("accueil vide", &empty, &ctx);

    check("récapitulatif", &base(Screen::Summary), &ctx);

    for kind in [
        MediaKind::Image,
        MediaKind::Video,
        MediaKind::Audio,
        MediaKind::Text,
        MediaKind::Other,
    ] {
        let mut view = base(Screen::Sorting);
        view.current = Some(file(&ctx, kind));
        check(&format!("tri {kind:?}"), &view, &ctx);
    }

    let mut no_folder = base(Screen::Sorting);
    no_folder.folders.clear();
    no_folder.folder_pages = 1;
    check("tri sans dossier", &no_folder, &ctx);

    let mut done = base(Screen::Sorting);
    done.current = None;
    check("tri sans fichier", &done, &ctx);
}

#[test]
fn dialogs_render_at_every_size() {
    let ctx = egui::Context::default();
    theme::apply(&ctx);

    let mut view = base(Screen::Sorting);
    view.current = Some(file(&ctx, MediaKind::Image));

    view.dialog = DialogKind::CreateFolder;
    view.create_folder = Some(CreateFolderView {
        name: "Photos 2026".into(),
        parent: Some(PathBuf::from("C:\\Users\\Moi\\Images\\Un parent très long")),
        favorite: true,
        error: Some("Un dossier portant ce nom existe déjà.".into()),
    });
    check("création de dossier", &view, &ctx);

    view.dialog = DialogKind::Report;
    check("rapport", &view, &ctx);

    view.dialog = DialogKind::FfmpegInstall;
    for (phase, fraction) in [
        (FfmpegPhase::Idle, None),
        (FfmpegPhase::Downloading, Some(0.42)),
        (FfmpegPhase::Verifying, None),
        (FfmpegPhase::Ready, None),
        (FfmpegPhase::Failed, None),
    ] {
        view.ffmpeg_install = Some(FfmpegInstallView {
            phase,
            fraction,
            detail: "Téléchargement de la somme de contrôle impossible : délai dépassé.".into(),
            never_ask: false,
        });
        check(&format!("ffmpeg {phase:?}"), &view, &ctx);
    }

    let mut crash = base(Screen::Welcome);
    crash.crash_notice = Some("Message : panique dans le thread principal\n".into());
    check("bandeau de crash", &crash, &ctx);
}

#[test]
fn screens_render_in_every_language() {
    let ctx = egui::Context::default();
    theme::apply(&ctx);

    for lang in Language::ALL {
        for screen in [Screen::Welcome, Screen::Summary, Screen::Sorting] {
            let mut view = base(screen);
            view.lang = lang;
            if screen == Screen::Sorting {
                view.current = Some(file(&ctx, MediaKind::Image));
            }
            check(&format!("{screen:?} {lang:?}"), &view, &ctx);
        }
    }
}
