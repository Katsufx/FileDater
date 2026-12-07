#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod contract;
mod core;
mod i18n;
mod ui;

use eframe::egui;

struct FileDaterApp {
    state: core::model::AppState,
}

impl FileDaterApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        ui::theme::apply(&cc.egui_ctx);
        Self {
            state: core::model::AppState::new(cc.egui_ctx.clone()),
        }
    }
}

impl eframe::App for FileDaterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.state.handle_dropped(ctx);
        self.state.previews_mut().poll();
        self.state.poll_ffmpeg_install();

        let view = self.state.build_view(ctx);
        let mut action = None;

        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(ui::theme::BG))
            .show(ctx, |ui| {
                // Fond uni de la fenêtre (le volet de contenu est un cran plus sombre).
                ui::theme::paint_background(ui.painter(), ui.max_rect());
                action = ui::draw_root(ui, &view);
            });

        if let Some(action) = action {
            self.state.apply(action, ctx);
        }

        if let Some(until) = view.status_until {
            // Fait disparaître la pastille d'état même sans interaction.
            let remaining = until.saturating_duration_since(std::time::Instant::now());
            ctx.request_repaint_after(remaining);
        }
        if self.state.previews_pending() {
            ctx.request_repaint_after(std::time::Duration::from_millis(90));
        }
        if self.state.media_active() {
            // La vidéo est décodée à 30 images/s et l'audio avance : on rafraîchit en continu.
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
        if self.state.ffmpeg_install_active() {
            // Suit la progression du téléchargement et de l'extraction.
            ctx.request_repaint_after(std::time::Duration::from_millis(90));
        }

        // La croix de la fenêtre ne passe pas par le bouton Quitter : on
        // persiste ici pour ne pas perdre le volume et les préférences.
        if ctx.input(|input| input.viewport().close_requested()) {
            self.state.save_now();
        }
    }
}

fn app_icon() -> egui::IconData {
    let image = image::load_from_memory(include_bytes!("../assets/filedater.png"))
        .expect("icône FileDater invalide")
        .to_rgba8();
    let (width, height) = image.dimensions();
    egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    }
}

fn main() -> eframe::Result<()> {
    // Fige l'heure de démarrage avant tout rapport (sinon le premier rapport
    // afficherait l'heure de sa propre génération).
    core::report::session_started();
    core::report::install_panic_hook();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([420.0, 520.0])
            .with_title("FileDater")
            .with_icon(app_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "FileDater",
        options,
        Box::new(|cc| Ok(Box::new(FileDaterApp::new(cc)))),
    )
}
