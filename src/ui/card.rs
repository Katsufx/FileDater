//! Carte du fichier courant : type, nom, emplacement, aperçu et lecteur.

use eframe::egui::{self, vec2, Align, Align2, Layout, Margin, Sense, Ui};

use crate::contract::{FileView, UiAction};
use crate::ui::layout::Metrics;

use super::icons::{self, Icon};
use super::{player, theme, widgets};

fn frame(narrow: bool) -> egui::Frame {
    widgets::card_frame().inner_margin(Margin::same(if narrow { theme::MD } else { theme::LG }))
}

/// Carte qui remplit tout l'espace disponible.
pub fn draw(ui: &mut Ui, file: &FileView, metrics: &Metrics, action: &mut Option<UiAction>) {
    let narrow = metrics.narrow();
    let margin = if narrow { theme::MD } else { theme::LG };
    let outer = ui.available_size();

    frame(narrow).show(ui, |ui| {
        ui.set_min_size(vec2(
            (outer.x - margin * 2.0 - 2.0).max(1.0),
            (outer.y - margin * 2.0 - 2.0).max(1.0),
        ));

        header(ui, file, metrics);
        ui.add_space(theme::SM);

        let playback = file.media.kind.supports_playback();
        let controls_height = if playback { 40.0 + theme::MD } else { 0.0 };
        let preview_height = (ui.available_height() - controls_height).max(80.0);

        player::preview(ui, file, preview_height, action);

        if playback {
            ui.add_space(theme::MD);
            player::controls(ui, file, narrow, action);
        }
    });
}

fn header(ui: &mut Ui, file: &FileView, metrics: &Metrics) {
    ui.horizontal(|ui| {
        widgets::chip(ui, &file.kind_label, player::kind_color(file.media.kind));
        if file.preview_pending {
            ui.add(egui::Spinner::new().size(13.0).color(theme::TEXT_DIM));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            widgets::ellipsis_label(ui, file.meta.clone(), theme::small(), theme::TEXT_DIM);
        });
    });

    ui.add_space(2.0);
    let name = widgets::ellipsis_label(ui, file.name.clone(), theme::title(), theme::TEXT);
    let path = file.path.display().to_string();
    name.on_hover_text(&path);

    if !metrics.short {
        widgets::ellipsis_label(ui, path, theme::tiny(), theme::TEXT_FAINT);
    }
}

/// Carte vide (aucun fichier en cours).
pub fn draw_empty(ui: &mut Ui, metrics: &Metrics, message: &str) {
    let narrow = metrics.narrow();
    let margin = if narrow { theme::MD } else { theme::LG };
    let outer = ui.available_size();

    frame(narrow).show(ui, |ui| {
        let size = vec2(
            (outer.x - margin * 2.0 - 2.0).max(1.0),
            (outer.y - margin * 2.0 - 2.0).max(1.0),
        );
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        icons::paint(
            ui.painter(),
            Icon::File,
            rect.center() - vec2(0.0, 14.0),
            40.0,
            theme::TEXT_FAINT,
        );
        ui.painter().text(
            rect.center() + vec2(0.0, 22.0),
            Align2::CENTER_CENTER,
            message,
            theme::body(),
            theme::TEXT_DIM,
        );
    });
}
