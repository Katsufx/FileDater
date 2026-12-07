//! Écran de tri : barre de progression, carte du fichier, destinations, actions.

use eframe::egui::{
    self, vec2, Align, CentralPanel, CursorIcon, Frame, Key, Layout, Margin, Modifiers, RichText,
    ScrollArea, Sense, SidePanel, Stroke, TopBottomPanel, Ui,
};

use crate::contract::{AppView, DialogKind, FolderView, UiAction};

use super::icons::{self, Icon};
use super::layout::{self, Form, Metrics};
use super::{card, theme, toasts, widgets};

const TOP_BAR_HEIGHT: f32 = 56.0;
const ACTION_BAR_HEIGHT: f32 = 64.0;

pub fn draw(ui: &mut Ui, view: &AppView) -> Option<UiAction> {
    let mut action = shortcuts(ui, view);
    let metrics = Metrics::of(ui.available_rect_before_wrap());

    TopBottomPanel::top("sorter-top")
        .frame(bar_frame(&metrics, 8.0))
        .exact_height(TOP_BAR_HEIGHT)
        .show_inside(ui, |ui| top_bar(ui, view, &metrics, &mut action));

    TopBottomPanel::bottom("sorter-bottom")
        .frame(bar_frame(&metrics, 11.0))
        .exact_height(ACTION_BAR_HEIGHT)
        .show_inside(ui, |ui| action_bar(ui, view, &metrics, &mut action));

    match metrics.form {
        Form::Stacked => stacked(ui, view, &metrics, &mut action),
        Form::Wide | Form::Medium => split(ui, view, &metrics, &mut action),
    }

    toasts::show(ui.ctx(), view, ACTION_BAR_HEIGHT + 12.0);
    action
}

fn bar_frame(metrics: &Metrics, vertical: f32) -> Frame {
    Frame::none()
        .fill(theme::BG)
        .inner_margin(Margin::symmetric(metrics.gutter, vertical))
}

fn shortcuts(ui: &mut Ui, view: &AppView) -> Option<UiAction> {
    if view.dialog != DialogKind::None {
        return None;
    }

    if ui.input_mut(|input| input.consume_key(Modifiers::CTRL, Key::Z)) {
        return Some(UiAction::Undo);
    }

    if view.current.is_some() {
        if ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Enter)) {
            return Some(UiAction::KeepCurrent);
        }
        if ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Space)) {
            return Some(UiAction::PlayPause);
        }
    }

    const KEYS: [Key; 9] = [
        Key::Num1,
        Key::Num2,
        Key::Num3,
        Key::Num4,
        Key::Num5,
        Key::Num6,
        Key::Num7,
        Key::Num8,
        Key::Num9,
    ];

    let page = layout::page_slice(&view.folders, view.folder_page);
    for (index, folder) in page.iter().enumerate() {
        if ui.input_mut(|input| input.consume_key(Modifiers::NONE, KEYS[index])) {
            return Some(UiAction::ChooseFolder(folder.path.clone()));
        }
    }

    let has_keyboard_focus = ui.memory(|memory| memory.focused().is_some());
    if !has_keyboard_focus {
        if ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::ArrowLeft)) {
            return Some(UiAction::PageFolders(-1));
        }
        if ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::ArrowRight)) {
            return Some(UiAction::PageFolders(1));
        }
    }

    if ui.input(|input| input.key_pressed(Key::Escape)) {
        return Some(UiAction::BackToWelcome);
    }

    None
}

// ── Barre du haut ───────────────────────────────────────────────────────────

fn top_bar(ui: &mut Ui, view: &AppView, metrics: &Metrics, action: &mut Option<UiAction>) {
    let lang = view.lang;
    ui.horizontal_centered(|ui| {
        let back = if metrics.narrow() {
            widgets::icon_button(
                ui,
                Icon::Back,
                lang.pick(
                    "Retour à l'accueil (Échap)",
                    "Back to home (Esc)",
                    "Volver al inicio (Esc)",
                ),
            )
        } else {
            widgets::Btn::ghost(lang.pick("Accueil", "Home", "Inicio"))
                .icon(Icon::Back)
                .show(ui)
        };
        if back.clicked() {
            *action = Some(UiAction::BackToWelcome);
        }

        widgets::ink_label(
            ui,
            format!("{} / {}", view.index, view.total),
            theme::heading(),
            theme::TEXT,
        );

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::icon_button(
                ui,
                Icon::Info,
                lang.pick("Rapport d'erreurs", "Error report", "Informe de errores"),
            )
            .clicked()
            {
                *action = Some(UiAction::OpenReport);
            }

            super::language_selector(ui, lang, action);
            ui.add_space(theme::SM);

            let labels = metrics.width >= 940.0;
            if view.errors > 0 {
                widgets::counter(
                    ui,
                    theme::DANGER,
                    view.errors,
                    lang.pick("erreurs", "errors", "errores"),
                    labels,
                );
            }
            if view.trashed > 0 {
                widgets::counter(
                    ui,
                    theme::TEXT_FAINT,
                    view.trashed,
                    lang.pick("corbeille", "trash", "papelera"),
                    labels,
                );
            }
            widgets::counter(
                ui,
                theme::TEXT_DIM,
                view.kept,
                lang.pick("gardés", "kept", "conservados"),
                labels,
            );
            widgets::counter(
                ui,
                theme::SUCCESS,
                view.moved,
                lang.pick("déplacés", "moved", "movidos"),
                labels,
            );

            let fraction = if view.total > 0 {
                view.index as f32 / view.total as f32
            } else {
                0.0
            };
            let width = (ui.available_width() - theme::SM).max(24.0);
            widgets::progress_bar(ui, width, fraction, theme::ACCENT);
        });
    });
}

// ── Barre d'actions ─────────────────────────────────────────────────────────

fn action_bar(ui: &mut Ui, view: &AppView, metrics: &Metrics, action: &mut Option<UiAction>) {
    let lang = view.lang;
    let has_file = view.current.is_some();
    let compact = metrics.form == Form::Stacked || metrics.narrow();
    let icons_visible = metrics.width >= 460.0;

    ui.horizontal_centered(|ui| {
        if compact {
            let gap = theme::SM;
            ui.spacing_mut().item_spacing.x = gap;
            let width = ((ui.available_width() - gap * 2.0) / 3.0).floor();

            let mut keep = widgets::Btn::primary(lang.pick("Garder", "Keep", "Conservar"))
                .large()
                .enabled(has_file)
                .min_width(width);
            let mut undo = widgets::Btn::secondary(lang.pick("Annuler", "Undo", "Deshacer"))
                .large()
                .enabled(view.can_undo)
                .min_width(width);
            let mut trash = widgets::Btn::danger(lang.pick("Corbeille", "Trash", "Papelera"))
                .large()
                .enabled(has_file)
                .min_width(width);
            if icons_visible {
                keep = keep.icon(Icon::Check);
                undo = undo.icon(Icon::Undo);
                trash = trash.icon(Icon::Trash);
            }

            if keep.show(ui).clicked() {
                *action = Some(UiAction::KeepCurrent);
            }
            if undo.show(ui).clicked() {
                *action = Some(UiAction::Undo);
            }
            if trash.show(ui).clicked() {
                *action = Some(UiAction::TrashCurrent);
            }
            return;
        }

        if widgets::Btn::primary(lang.pick("Garder ici", "Keep here", "Conservar aquí"))
            .icon(Icon::Check)
            .kbd(lang.pick("Entrée", "Enter", "Intro"))
            .large()
            .enabled(has_file)
            .show(ui)
            .clicked()
        {
            *action = Some(UiAction::KeepCurrent);
        }
        if widgets::Btn::secondary(lang.pick("Annuler", "Undo", "Deshacer"))
            .icon(Icon::Undo)
            .kbd("Ctrl+Z")
            .large()
            .enabled(view.can_undo)
            .show(ui)
            .clicked()
        {
            *action = Some(UiAction::Undo);
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::Btn::danger(lang.pick("Corbeille", "Trash", "Papelera"))
                .icon(Icon::Trash)
                .large()
                .enabled(has_file)
                .show(ui)
                .clicked()
            {
                *action = Some(UiAction::TrashCurrent);
            }

            if metrics.width >= 1000.0 {
                ui.add_space(theme::SM);
                // Ajoutés de droite à gauche : l'ordre affiché est 1–9, Espace, Échap.
                widgets::key_hint(
                    ui,
                    lang.pick("Échap", "Esc", "Esc"),
                    lang.pick("accueil", "home", "inicio"),
                );
                ui.add_space(theme::XS);
                widgets::key_hint(
                    ui,
                    lang.pick("Espace", "Space", "Espacio"),
                    lang.pick("lecture", "playback", "reproducción"),
                );
                ui.add_space(theme::XS);
                widgets::key_hint(ui, "1–9", lang.pick("dossier", "folder", "carpeta"));
            }
        });
    });
}

// ── Mises en page ───────────────────────────────────────────────────────────

fn current_card(ui: &mut Ui, view: &AppView, metrics: &Metrics, action: &mut Option<UiAction>) {
    match &view.current {
        Some(file) => card::draw(ui, file, metrics, action),
        None => card::draw_empty(
            ui,
            metrics,
            view.lang.pick(
                "Aucun fichier à afficher",
                "No file to display",
                "No hay ningún archivo que mostrar",
            ),
        ),
    }
}

fn split(ui: &mut Ui, view: &AppView, metrics: &Metrics, action: &mut Option<UiAction>) {
    SidePanel::right("sorter-side")
        .exact_width(metrics.sidebar_width())
        .resizable(false)
        .frame(
            Frame::none()
                .fill(theme::BG)
                .inner_margin(Margin::same(theme::LG)),
        )
        .show_inside(ui, |ui| sidebar(ui, view, action));

    CentralPanel::default()
        .frame(
            Frame::none()
                .fill(theme::CONTENT)
                .inner_margin(Margin::same(metrics.gutter)),
        )
        .show_inside(ui, |ui| {
            widgets::content_column(ui, 960.0, |ui| current_card(ui, view, metrics, action));
        });
}

fn stacked(ui: &mut Ui, view: &AppView, metrics: &Metrics, action: &mut Option<UiAction>) {
    let gutter = metrics.gutter;
    let card_height = metrics.stacked_card_height(ui.available_height());

    TopBottomPanel::top("sorter-card")
        .exact_height(card_height + gutter)
        .show_separator_line(false)
        .frame(Frame::none().fill(theme::CONTENT).inner_margin(Margin {
            left: gutter,
            right: gutter,
            top: gutter,
            bottom: 0.0,
        }))
        .show_inside(ui, |ui| current_card(ui, view, metrics, action));

    CentralPanel::default()
        .frame(
            Frame::none()
                .fill(theme::CONTENT)
                .inner_margin(Margin::symmetric(gutter, theme::MD)),
        )
        .show_inside(ui, |ui| {
            destinations_header(ui, view, action);
            ui.add_space(theme::SM);

            if view.folders.is_empty() {
                empty_destinations(ui, view.lang, action);
                return;
            }

            let page = layout::page_slice(&view.folders, view.folder_page);
            let columns = if metrics.width >= 600.0 { 3 } else { 2 };
            let tile = ((ui.available_width() - theme::SM * (columns as f32 - 1.0))
                / columns as f32)
                .floor();

            let pager_height = if view.folder_pages > 1 { 44.0 } else { 0.0 };
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .max_height((ui.available_height() - pager_height).max(60.0))
                .show(ui, |ui| {
                    for (row, chunk) in page.chunks(columns).enumerate() {
                        ui.horizontal(|ui| {
                            for (column, folder) in chunk.iter().enumerate() {
                                let number = row * columns + column + 1;
                                if folder_row(ui, folder, number, tile, view.lang) {
                                    *action = Some(UiAction::ChooseFolder(folder.path.clone()));
                                }
                            }
                        });
                    }
                });

            pager(ui, view, action);
        });
}

// ── Destinations ────────────────────────────────────────────────────────────

fn sidebar(ui: &mut Ui, view: &AppView, action: &mut Option<UiAction>) {
    destinations_header(ui, view, action);
    ui.add_space(theme::SM);

    if view.folders.is_empty() {
        empty_destinations(ui, view.lang, action);
        return;
    }

    let page = layout::page_slice(&view.folders, view.folder_page);
    let pager_height = if view.folder_pages > 1 { 44.0 } else { 0.0 };
    let width = ui.available_width();

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .max_height((ui.available_height() - pager_height).max(60.0))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            for (index, folder) in page.iter().enumerate() {
                if folder_row(ui, folder, index + 1, width, view.lang) {
                    *action = Some(UiAction::ChooseFolder(folder.path.clone()));
                }
            }
        });

    pager(ui, view, action);
}

fn destinations_header(ui: &mut Ui, view: &AppView, action: &mut Option<UiAction>) {
    let lang = view.lang;
    ui.horizontal(|ui| {
        widgets::ink_label(
            ui,
            lang.pick("Destinations", "Destinations", "Destinos"),
            theme::heading(),
            theme::TEXT,
        );
        widgets::ink_label(
            ui,
            view.folders.len().to_string(),
            theme::small(),
            theme::TEXT_FAINT,
        );

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::icon_button(
                ui,
                Icon::Plus,
                lang.pick(
                    "Ajouter des dossiers existants",
                    "Add existing folders",
                    "Añadir carpetas existentes",
                ),
            )
            .clicked()
            {
                *action = Some(UiAction::AddDestinationFolders);
            }
            if widgets::icon_button(
                ui,
                Icon::FolderPlus,
                lang.pick(
                    "Créer un nouveau dossier",
                    "Create a new folder",
                    "Crear una nueva carpeta",
                ),
            )
            .clicked()
            {
                *action = Some(UiAction::OpenCreateFolder);
            }
        });
    });
}

fn empty_destinations(ui: &mut Ui, lang: crate::i18n::Language, action: &mut Option<UiAction>) {
    widgets::inset_frame()
        .inner_margin(Margin::same(theme::LG))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                icons::show(ui, Icon::Folder, 32.0, theme::TEXT_FAINT);
                ui.label(
                    RichText::new(lang.pick(
                        "Aucune destination",
                        "No destination",
                        "Ningún destino",
                    ))
                    .font(theme::body_strong())
                    .color(theme::TEXT),
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(lang.pick(
                            "Créez un dossier ou ajoutez des dossiers existants pour ranger ce fichier.",
                            "Create a folder or add existing folders to file this item.",
                            "Crea una carpeta o añade carpetas existentes para guardar este archivo.",
                        ))
                        .font(theme::small())
                        .color(theme::TEXT_DIM),
                    )
                    .wrap(),
                );
                ui.add_space(theme::XS);
                if widgets::Btn::primary(lang.pick(
                    "Créer un dossier",
                    "Create a folder",
                    "Crear una carpeta",
                ))
                .icon(Icon::FolderPlus)
                .fill()
                .show(ui)
                .clicked()
                {
                    *action = Some(UiAction::OpenCreateFolder);
                }
                if widgets::Btn::secondary(lang.pick(
                    "Ajouter des dossiers",
                    "Add folders",
                    "Añadir carpetas",
                ))
                .icon(Icon::Plus)
                .fill()
                .show(ui)
                .clicked()
                {
                    *action = Some(UiAction::AddDestinationFolders);
                }
            });
        });
}

fn pager(ui: &mut Ui, view: &AppView, action: &mut Option<UiAction>) {
    if view.folder_pages <= 1 {
        return;
    }

    let lang = view.lang;
    ui.add_space(theme::SM);
    let width = ui.available_width();
    let first = view.folder_page * layout::PAGE_SIZE + 1;
    let last = ((view.folder_page + 1) * layout::PAGE_SIZE).min(view.folders.len());

    ui.horizontal(|ui| {
        if widgets::icon_button_ex(
            ui,
            Icon::ChevronLeft,
            lang.pick(
                "Page précédente (←)",
                "Previous page (←)",
                "Página anterior (←)",
            ),
            view.folder_page > 0,
            36.0,
            None,
        )
        .clicked()
        {
            *action = Some(UiAction::PageFolders(-1));
        }

        ui.add_sized(
            vec2((width - 36.0 * 2.0 - theme::SM * 2.0).max(40.0), 36.0),
            egui::Label::new(
                RichText::new(format!(
                    "{}–{} {} {}",
                    first,
                    last,
                    lang.pick("sur", "of", "de"),
                    view.folders.len()
                ))
                .font(theme::small())
                .color(theme::TEXT_DIM),
            )
            .halign(Align::Center),
        );

        if widgets::icon_button_ex(
            ui,
            Icon::ChevronRight,
            lang.pick("Page suivante (→)", "Next page (→)", "Página siguiente (→)"),
            view.folder_page + 1 < view.folder_pages,
            36.0,
            None,
        )
        .clicked()
        {
            *action = Some(UiAction::PageFolders(1));
        }
    });
}

/// Ligne de dossier : numéro de raccourci, icône, nom, nombre de fichiers.
fn folder_row(
    ui: &mut Ui,
    folder: &FolderView,
    number: usize,
    width: f32,
    lang: crate::i18n::Language,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 48.0), Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12);

    let painter = ui.painter();
    painter.rect_filled(
        rect,
        theme::R_MD,
        theme::TILE.lerp_to_gamma(theme::TILE_HOVER, t),
    );
    painter.rect_stroke(rect, theme::R_MD, Stroke::new(1.0_f32, theme::BORDER));
    if response.has_focus() {
        widgets::focus_ring(painter, rect, theme::R_MD);
    }

    // Pastille de numéro.
    let badge = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 10.0 + 12.0, rect.center().y),
        vec2(24.0, 24.0),
    );
    widgets::paint_keycap(painter, badge, &number.to_string(), false, true);

    icons::paint(
        painter,
        Icon::Folder,
        egui::pos2(badge.right() + 10.0 + 9.0, rect.center().y),
        16.0,
        theme::TEXT_DIM.lerp_to_gamma(theme::TEXT, t),
    );

    let count = widgets::count(
        folder.file_count,
        lang.pick("fichier", "file", "archivo"),
        lang.pick("fichiers", "files", "archivos"),
    );
    let count_galley = painter.layout_no_wrap(count, theme::tiny(), theme::TEXT_FAINT);
    let name_left = badge.right() + 10.0 + 18.0 + 10.0;

    if width < 300.0 {
        // Tuile étroite : le nombre de fichiers passe sous le nom.
        let name_width = rect.right() - 10.0 - name_left;
        let name = widgets::truncated_galley(
            painter,
            &folder.name,
            theme::body(),
            theme::TEXT,
            name_width,
        );
        let total = name.size().y + count_galley.size().y + 1.0;
        let top = rect.center().y - total / 2.0;
        let count_top = top + name.size().y + 1.0;
        painter.galley(egui::pos2(name_left, top), name, theme::TEXT);
        painter.galley(
            egui::pos2(name_left, count_top),
            count_galley,
            theme::TEXT_FAINT,
        );
    } else {
        let name_width = rect.right() - 12.0 - count_galley.size().x - 10.0 - name_left;
        let name = widgets::truncated_galley(
            painter,
            &folder.name,
            theme::body(),
            theme::TEXT,
            name_width,
        );
        painter.galley(
            egui::pos2(
                name_left,
                widgets::centered_galley_top(&name, rect.center().y),
            ),
            name,
            theme::TEXT,
        );
        painter.galley(
            egui::pos2(
                rect.right() - 12.0 - count_galley.size().x,
                widgets::centered_galley_top(&count_galley, rect.center().y),
            ),
            count_galley,
            theme::TEXT_FAINT,
        );
    }

    response
        .on_hover_text(format!(
            "{}\n{} {number}",
            folder.path.display(),
            lang.pick("Touche", "Key", "Tecla")
        ))
        .clicked()
}
