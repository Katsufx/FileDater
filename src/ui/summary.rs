//! Écran de fin de session.

use eframe::egui::{
    self, pos2, vec2, Align, Align2, CentralPanel, Color32, Frame, Layout, Margin, Rect, RichText,
    ScrollArea, Sense, Ui,
};

use crate::contract::{AppView, UiAction};
use crate::core::platform;

use super::icons::{self, Icon};
use super::layout::Metrics;
use super::{theme, toasts, widgets};

pub fn draw(ui: &mut Ui, view: &AppView) -> Option<UiAction> {
    let mut action = None;
    let metrics = Metrics::of(ui.available_rect_before_wrap());

    CentralPanel::default()
        .frame(Frame::none().fill(theme::CONTENT))
        .show_inside(ui, |ui| {
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(if metrics.short { theme::LG } else { theme::XXL });
                    let max = (ui.available_width() - metrics.gutter * 2.0).clamp(240.0, 880.0);
                    widgets::content_column(ui, max, |ui| {
                        headline(ui, view);
                        ui.add_space(theme::XL);
                        stats(ui, view);
                        ui.add_space(theme::LG);

                        if !view.folders.is_empty() {
                            folders_card(ui, view);
                            ui.add_space(theme::LG);
                        }

                        actions_card(ui, view, &mut action);
                        ui.add_space(theme::XXL);
                    });
                });
        });

    toasts::show(ui.ctx(), view, theme::LG);
    action
}

fn headline(ui: &mut Ui, view: &AppView) {
    let lang = view.lang;
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(64.0, 64.0), Sense::hover());
        ui.painter()
            .circle_filled(rect.center(), 32.0, theme::SUCCESS.gamma_multiply(0.16));
        icons::paint(
            ui.painter(),
            Icon::Check,
            rect.center(),
            28.0,
            theme::SUCCESS,
        );

        ui.add_space(theme::SM);
        ui.label(
            RichText::new(lang.pick(
                "Tout est rangé",
                "Everything is sorted",
                "Todo está ordenado",
            ))
            .font(theme::display())
            .color(theme::TEXT),
        );
        ui.label(
            RichText::new(format!(
                "{} {}",
                widgets::count(
                    view.moved + view.kept + view.trashed,
                    lang.pick("fichier traité", "file processed", "archivo procesado"),
                    lang.pick("fichiers traités", "files processed", "archivos procesados")
                ),
                lang.pick("cette session", "this session", "en esta sesión")
            ))
            .font(theme::body())
            .color(theme::TEXT_DIM),
        );
    });
}

fn stats(ui: &mut Ui, view: &AppView) {
    let lang = view.lang;
    let items = [
        (
            view.moved,
            lang.pick("rangés", "filed", "guardados"),
            theme::TEXT,
        ),
        (
            view.kept,
            lang.pick("conservés", "kept", "conservados"),
            theme::TEXT,
        ),
        (
            view.trashed,
            lang.pick("corbeille", "trash", "papelera"),
            theme::TEXT,
        ),
        (
            view.errors,
            lang.pick("erreurs", "errors", "errores"),
            theme::DANGER,
        ),
    ];

    let gap = theme::SM;
    let columns = if ui.available_width() >= 560.0 { 4 } else { 2 };
    let width = ((ui.available_width() - gap * (columns as f32 - 1.0)) / columns as f32).floor();

    for row in items.chunks(columns) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (value, label, color) in row {
                stat_card(ui, width, *value, label, *color);
            }
        });
    }
}

fn stat_card(ui: &mut Ui, width: f32, value: usize, label: &str, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 84.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, theme::R_LG, theme::SURFACE);
    painter.rect_stroke(rect, theme::R_LG, egui::Stroke::new(1.0_f32, theme::BORDER));
    painter.text(
        rect.center() - vec2(0.0, 10.0),
        Align2::CENTER_CENTER,
        value.to_string(),
        theme::semibold(28.0),
        if value == 0 { theme::TEXT_FAINT } else { color },
    );
    painter.text(
        rect.center() + vec2(0.0, 20.0),
        Align2::CENTER_CENTER,
        label,
        theme::small(),
        theme::TEXT_DIM,
    );
}

fn folders_card(ui: &mut Ui, view: &AppView) {
    let lang = view.lang;
    widgets::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        widgets::section_title(
            ui,
            lang.pick(
                "Rangement par dossier",
                "Sorting by folder",
                "Clasificación por carpeta",
            ),
            None,
        );
        ui.add_space(theme::MD);

        let max = view
            .folders
            .iter()
            .map(|folder| folder.file_count)
            .max()
            .unwrap_or(1)
            .max(1);

        ui.spacing_mut().item_spacing.y = 2.0;
        for folder in &view.folders {
            let (rect, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
            let painter = ui.painter();

            let count = painter.layout_no_wrap(
                widgets::count(
                    folder.file_count,
                    lang.pick("fichier", "file", "archivo"),
                    lang.pick("fichiers", "files", "archivos"),
                ),
                theme::small(),
                theme::TEXT_DIM,
            );
            let count_width = 92.0_f32.max(count.size().x);

            let name_width = (rect.width() * 0.34)
                .max(80.0)
                .min(rect.width() - count_width - 60.0);
            let name = widgets::truncated_galley(
                painter,
                &folder.name,
                theme::body(),
                theme::TEXT,
                name_width,
            );
            painter.galley(
                pos2(rect.left(), rect.center().y - name.size().y / 2.0),
                name,
                theme::TEXT,
            );

            let bar_left = rect.left() + name_width + theme::MD;
            let bar_right = rect.right() - count_width - theme::MD;
            if bar_right > bar_left + 10.0 {
                let track = Rect::from_min_max(
                    pos2(bar_left, rect.center().y - 3.0),
                    pos2(bar_right, rect.center().y + 3.0),
                );
                painter.rect_filled(track, 3.0, theme::INSET);
                let fraction = folder.file_count as f32 / max as f32;
                if folder.file_count > 0 {
                    // L'accent désigne le dossier le plus rempli ; les autres restent neutres.
                    painter.rect_filled(
                        Rect::from_min_size(
                            track.min,
                            vec2((track.width() * fraction).max(6.0), 6.0),
                        ),
                        3.0,
                        if folder.file_count == max {
                            theme::ACCENT
                        } else {
                            theme::white(56)
                        },
                    );
                }
            }

            painter.galley(
                pos2(
                    rect.right() - count.size().x,
                    rect.center().y - count.size().y / 2.0,
                ),
                count,
                theme::TEXT_DIM,
            );
            response.on_hover_text(folder.path.display().to_string());
        }
    });
}

fn actions_card(ui: &mut Ui, view: &AppView, action: &mut Option<UiAction>) {
    let lang = view.lang;
    widgets::card_frame()
        .inner_margin(Margin::same(theme::LG))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            widgets::button_row(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(theme::SM, theme::SM);

                if widgets::Btn::primary(lang.pick(
                    "Nouvelle session",
                    "New session",
                    "Nueva sesión",
                ))
                .icon(Icon::Back)
                .large()
                .show(ui)
                .clicked()
                {
                    *action = Some(UiAction::BackToWelcome);
                }
                if view.last_destination.is_some()
                    && widgets::Btn::secondary(lang.pick(
                        "Ouvrir le dernier dossier",
                        "Open the last folder",
                        "Abrir la última carpeta",
                    ))
                    .icon(Icon::Folder)
                    .large()
                    .show(ui)
                    .clicked()
                {
                    *action = Some(UiAction::OpenLastDestination);
                }
                if widgets::Btn::ghost(lang.pick(
                    "Rapport d'erreurs",
                    "Error report",
                    "Informe de errores",
                ))
                .icon(Icon::Info)
                .large()
                .show(ui)
                .clicked()
                {
                    *action = Some(UiAction::OpenReport);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::Btn::ghost(lang.pick("Quitter", "Quit", "Salir"))
                        .large()
                        .show(ui)
                        .clicked()
                    {
                        *action = Some(UiAction::Quit);
                    }
                    super::language_selector(ui, lang, action);
                    ui.add_space(theme::SM);
                });
            });

            if view.trashed > 0 {
                ui.add_space(theme::SM);
                let trash = platform::trash_name(lang);
                let pattern = lang.pick(
                    "Les fichiers envoyés à la {} se restaurent depuis la {} \
                     (Ctrl+Z ne les restaure pas ici).",
                    "Files sent to the {} are restored from the {} \
                     (Ctrl+Z does not restore them here).",
                    "Los archivos enviados a la {} se restauran desde la {} \
                     (Ctrl+Z no los restaura aquí).",
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(pattern.replace("{}", trash))
                            .font(theme::tiny())
                            .color(theme::WARN),
                    )
                    .wrap(),
                );
            }
        });
}
