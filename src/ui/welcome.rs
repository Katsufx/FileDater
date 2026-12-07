//! Écran d'accueil : choix des sources et des dossiers destinations.

use eframe::egui::{
    self, vec2, Align, CentralPanel, Frame, Layout, Margin, RichText, ScrollArea, Stroke,
    TopBottomPanel, Ui,
};

use crate::contract::{AppView, ScanDepth, UiAction};

use super::icons::{self, Icon};
use super::layout::Metrics;
use super::{theme, toasts, widgets};

const BAR_HEIGHT: f32 = 64.0;
/// Largeur minimale du contenu pour passer en deux colonnes.
const TWO_COLUMNS_FROM: f32 = 860.0;

pub fn draw(ui: &mut Ui, view: &AppView) -> Option<UiAction> {
    let mut action = None;
    let metrics = Metrics::of(ui.available_rect_before_wrap());
    let can_start = !view.pending_files.is_empty() || view.pending_folder.is_some();

    TopBottomPanel::bottom("welcome-bar")
        .frame(
            Frame::none()
                .fill(theme::BG)
                .inner_margin(Margin::symmetric(metrics.gutter, 11.0)),
        )
        .exact_height(BAR_HEIGHT)
        .show_inside(ui, |ui| {
            start_bar(ui, view, &metrics, can_start, &mut action)
        });

    CentralPanel::default()
        .frame(Frame::none().fill(theme::CONTENT))
        .show_inside(ui, |ui| {
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(metrics.gutter);
                    let max = (ui.available_width() - metrics.gutter * 2.0).clamp(240.0, 1040.0);
                    widgets::content_column(ui, max, |ui| {
                        hero(ui, view, &metrics, &mut action);
                        ui.add_space(theme::XL);

                        if ui.available_width() >= TWO_COLUMNS_FROM {
                            ui.columns(2, |columns| {
                                sources_card(&mut columns[0], view, &mut action);
                                destinations_card(&mut columns[1], view, &mut action);
                            });
                        } else {
                            sources_card(ui, view, &mut action);
                            ui.add_space(theme::LG);
                            destinations_card(ui, view, &mut action);
                        }
                        ui.add_space(metrics.gutter);
                    });
                });
        });

    toasts::show(ui.ctx(), view, BAR_HEIGHT + 12.0);
    action
}

// ── En-tête ─────────────────────────────────────────────────────────────────

fn hero(ui: &mut Ui, view: &AppView, metrics: &Metrics, action: &mut Option<UiAction>) {
    let lang = view.lang;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = theme::MD;

        let (logo, _) = ui.allocate_exact_size(vec2(44.0, 44.0), egui::Sense::hover());
        theme::paint_gradient(ui.painter(), logo, 135.0, theme::R_MD);
        icons::paint(
            ui.painter(),
            Icon::Heart,
            logo.center(),
            22.0,
            theme::ACCENT_TEXT,
        );

        let reserve = if metrics.narrow() { 44.0 } else { 120.0 };
        ui.vertical(|ui| {
            ui.set_max_width((ui.available_width() - reserve - 8.0).max(120.0));
            ui.spacing_mut().item_spacing.y = 2.0;
            widgets::ink_label(ui, "FileDater", theme::display(), theme::TEXT);
            ui.add(
                egui::Label::new(
                    RichText::new(lang.pick(
                        "Un fichier à la fois, un clic pour le ranger",
                        "One file at a time, one click to sort it",
                        "Un archivo a la vez, un clic para ordenarlo",
                    ))
                    .font(theme::body())
                    .color(theme::TEXT_DIM),
                )
                .wrap(),
            );
            widgets::ink_label(
                ui,
                format!(
                    "{} · v{}",
                    lang.pick(
                        "Développé par Katsu",
                        "Developed by Katsu",
                        "Desarrollado por Katsu"
                    ),
                    env!("CARGO_PKG_VERSION")
                ),
                theme::tiny(),
                theme::TEXT_FAINT,
            );
        });

        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            let report = if metrics.narrow() {
                widgets::icon_button(
                    ui,
                    Icon::Info,
                    lang.pick("Rapport d'erreurs", "Error report", "Informe de errores"),
                )
            } else {
                widgets::Btn::ghost(lang.pick("Rapport", "Report", "Informe"))
                    .icon(Icon::Info)
                    .show(ui)
            };
            if report.clicked() {
                *action = Some(UiAction::OpenReport);
            }

            ui.add_space(theme::SM);
            super::language_selector(ui, view.lang, action);
        });
    });

    ui.add_space(theme::MD);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(theme::LG, theme::SM);

        let (video, color) = if view.video_ready {
            (
                lang.pick(
                    "Vidéo prête (FFmpeg)",
                    "Video ready (FFmpeg)",
                    "Vídeo listo (FFmpeg)",
                ),
                theme::SUCCESS,
            )
        } else {
            (
                lang.pick(
                    "Vidéo : FFmpeg absent",
                    "Video: FFmpeg missing",
                    "Vídeo: falta FFmpeg",
                ),
                theme::WARN,
            )
        };
        widgets::status_pill(ui, video, color);

        let (audio, color) = if view.audio_ready {
            (
                lang.pick("Audio prêt", "Audio ready", "Audio listo"),
                theme::SUCCESS,
            )
        } else {
            (
                lang.pick(
                    "Audio indisponible",
                    "Audio unavailable",
                    "Audio no disponible",
                ),
                theme::WARN,
            )
        };
        widgets::status_pill(ui, audio, color);
        widgets::status_pill(
            ui,
            lang.pick(
                "Aucune suppression définitive",
                "No permanent deletion",
                "Sin eliminación definitiva",
            ),
            theme::TEXT_FAINT,
        );

        if !view.video_ready
            && widgets::Btn::ghost(lang.pick(
                "Installer FFmpeg…",
                "Install FFmpeg…",
                "Instalar FFmpeg…",
            ))
            .icon(Icon::Download)
            .show(ui)
            .clicked()
        {
            *action = Some(UiAction::OpenFfmpegInstall);
        }
    });
}

// ── Barre de démarrage ──────────────────────────────────────────────────────

fn start_bar(
    ui: &mut Ui,
    view: &AppView,
    metrics: &Metrics,
    can_start: bool,
    action: &mut Option<UiAction>,
) {
    let start = widgets::Btn::primary(view.lang.pick(
        "Commencer le tri",
        "Start sorting",
        "Empezar a clasificar",
    ))
    .icon(Icon::ChevronRight)
    .large()
    .enabled(can_start);

    ui.horizontal_centered(|ui| {
        if metrics.narrow() {
            if start.fill().show(ui).clicked() {
                *action = Some(UiAction::Start);
            }
            return;
        }

        let summary = selection_summary(view, can_start);
        ui.label(
            RichText::new(summary)
                .font(theme::small())
                .color(theme::TEXT_DIM),
        );

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if start.min_width(200.0).show(ui).clicked() {
                *action = Some(UiAction::Start);
            }
        });
    });
}

fn selection_summary(view: &AppView, can_start: bool) -> String {
    let lang = view.lang;
    if !can_start {
        return lang
            .pick(
                "Ajoutez au moins un fichier ou un dossier source.",
                "Add at least one file or a source folder.",
                "Añade al menos un archivo o una carpeta de origen.",
            )
            .to_string();
    }

    let mut parts = Vec::new();
    if !view.pending_files.is_empty() {
        parts.push(widgets::count(
            view.pending_files.len(),
            lang.pick("fichier", "file", "archivo"),
            lang.pick("fichiers", "files", "archivos"),
        ));
    }
    if view.pending_folder.is_some() {
        parts.push(
            lang.pick("1 dossier source", "1 source folder", "1 carpeta de origen")
                .to_string(),
        );
    }
    parts.push(widgets::count(
        view.destination_paths.len(),
        lang.pick("destination", "destination", "destino"),
        lang.pick("destinations", "destinations", "destinos"),
    ));
    parts.join("  ·  ")
}

// ── Sources ─────────────────────────────────────────────────────────────────

fn sources_card(ui: &mut Ui, view: &AppView, action: &mut Option<UiAction>) {
    let lang = view.lang;
    widgets::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        widgets::section_title(
            ui,
            lang.pick("Sources", "Sources", "Fuentes"),
            Some(lang.pick(
                "Ce que vous voulez trier",
                "What you want to sort",
                "Lo que quieres clasificar",
            )),
        );
        ui.add_space(theme::MD);

        drop_zone(ui, lang, action);
        ui.add_space(theme::MD);

        let has_files = !view.pending_files.is_empty();
        let has_folder = view.pending_folder.is_some();

        if has_files {
            let names: Vec<String> = view
                .pending_files
                .iter()
                .take(3)
                .map(|path| widgets::file_name(path))
                .collect();
            let mut detail = names.join(" · ");
            if view.pending_files.len() > 3 {
                detail.push_str(&format!(" · +{}", view.pending_files.len() - 3));
            }
            source_row(
                ui,
                Icon::File,
                &widgets::count(
                    view.pending_files.len(),
                    lang.pick(
                        "fichier sélectionné",
                        "file selected",
                        "archivo seleccionado",
                    ),
                    lang.pick(
                        "fichiers sélectionnés",
                        "files selected",
                        "archivos seleccionados",
                    ),
                ),
                &detail,
            );
        }

        if let Some(folder) = &view.pending_folder {
            if has_files {
                ui.add_space(theme::SM);
            }
            source_row(
                ui,
                Icon::Folder,
                lang.pick("Dossier source", "Source folder", "Carpeta de origen"),
                &folder.display().to_string(),
            );
        }

        if has_files || has_folder {
            ui.add_space(theme::SM);
            if widgets::Btn::ghost(lang.pick(
                "Vider la sélection",
                "Clear selection",
                "Vaciar la selección",
            ))
            .show(ui)
            .clicked()
            {
                *action = Some(UiAction::ClearSources);
            }
        } else {
            ui.label(
                RichText::new(lang.pick(
                    "Aucune source sélectionnée pour le moment.",
                    "No source selected yet.",
                    "Todavía no se ha seleccionado ninguna fuente.",
                ))
                .font(theme::small())
                .color(theme::TEXT_FAINT),
            );
        }

        ui.add_space(theme::LG);
        widgets::hairline(ui);
        ui.add_space(theme::MD);

        ui.label(
            RichText::new(lang.pick(
                "Profondeur du scan",
                "Scan depth",
                "Profundidad del análisis",
            ))
            .font(theme::small())
            .color(theme::TEXT_DIM),
        );
        ui.add_space(theme::XS);
        if let Some(depth) = widgets::segmented(
            ui,
            &[
                (
                    lang.pick("Dossier seul", "Folder only", "Solo carpeta"),
                    ScanDepth::Direct,
                ),
                (
                    lang.pick("Récursif", "Recursive", "Recursivo"),
                    ScanDepth::Recursive,
                ),
            ],
            view.selected_depth,
        ) {
            *action = Some(UiAction::SetDepth(depth));
        }
        ui.add_space(theme::XS);
        ui.add(
            egui::Label::new(
                RichText::new(match view.selected_depth {
                    ScanDepth::Direct => lang.pick(
                        "Seuls les fichiers directement dans le dossier sont triés.",
                        "Only the files directly inside the folder are sorted.",
                        "Solo se clasifican los archivos que están directamente en la carpeta.",
                    ),
                    ScanDepth::Recursive => lang.pick(
                        "Les sous-dossiers sont inclus dans le tri.",
                        "Subfolders are included in the sort.",
                        "Las subcarpetas se incluyen en la clasificación.",
                    ),
                })
                .font(theme::tiny())
                .color(theme::TEXT_FAINT),
            )
            .wrap(),
        );
    });
}

fn drop_zone(ui: &mut Ui, lang: crate::i18n::Language, action: &mut Option<UiAction>) {
    let hovering = ui.ctx().input(|input| !input.raw.hovered_files.is_empty());

    let response = Frame::none()
        .fill(if hovering {
            theme::ACCENT.gamma_multiply(0.10)
        } else {
            theme::INSET
        })
        .rounding(theme::R_XS)
        .inner_margin(Margin::same(theme::LG))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                icons::show(
                    ui,
                    Icon::Download,
                    28.0,
                    if hovering {
                        theme::ACCENT
                    } else {
                        theme::TEXT_FAINT
                    },
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(lang.pick(
                            "Glissez-déposez des fichiers ou un dossier",
                            "Drag and drop files or a folder",
                            "Arrastra archivos o una carpeta",
                        ))
                        .font(theme::body_strong())
                        .color(theme::TEXT),
                    )
                    .wrap(),
                );
                ui.label(
                    RichText::new(lang.pick(
                        "ou utilisez les boutons ci-dessous",
                        "or use the buttons below",
                        "o usa los botones de abajo",
                    ))
                    .font(theme::small())
                    .color(theme::TEXT_DIM),
                );
                ui.add_space(theme::XS);

                let side_by_side = ui.available_width() >= 470.0;
                let width = if side_by_side {
                    ((ui.available_width() - theme::SM) / 2.0).floor()
                } else {
                    ui.available_width()
                };

                let mut pick_files = false;
                let mut pick_folder = false;
                let mut buttons = |ui: &mut Ui| {
                    pick_files = widgets::Btn::primary(lang.pick(
                        "Choisir des fichiers…",
                        "Choose files…",
                        "Elegir archivos…",
                    ))
                    .icon(Icon::File)
                    .min_width(width)
                    .show(ui)
                    .clicked();
                    pick_folder = widgets::Btn::secondary(lang.pick(
                        "Choisir un dossier…",
                        "Choose a folder…",
                        "Elegir una carpeta…",
                    ))
                    .icon(Icon::Folder)
                    .min_width(width)
                    .show(ui)
                    .clicked();
                };
                if side_by_side {
                    ui.horizontal(|ui| buttons(ui));
                } else {
                    buttons(ui);
                }

                if pick_files {
                    *action = Some(UiAction::PickFiles);
                }
                if pick_folder {
                    *action = Some(UiAction::PickFolder);
                }
            });
        })
        .response;

    widgets::dashed_rounded_rect(
        ui.painter(),
        response.rect.shrink(0.5),
        theme::R_XS,
        Stroke::new(
            1.5_f32,
            if hovering {
                theme::ACCENT
            } else {
                theme::white(64)
            },
        ),
    );
}

fn source_row(ui: &mut Ui, icon: Icon, title: &str, detail: &str) {
    Frame::none()
        .fill(theme::SURFACE_HI)
        .rounding(theme::R_XS)
        .inner_margin(Margin::symmetric(theme::MD, theme::MD))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                icons::show(ui, icon, 16.0, theme::TEXT_DIM);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    widgets::ellipsis_ink_label(ui, title, theme::body_strong(), theme::TEXT);
                    let label =
                        widgets::ellipsis_ink_label(ui, detail, theme::small(), theme::TEXT_DIM);
                    label.on_hover_text(detail);
                });
            });
        });
}

// ── Destinations ────────────────────────────────────────────────────────────

fn destinations_card(ui: &mut Ui, view: &AppView, action: &mut Option<UiAction>) {
    let lang = view.lang;
    widgets::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());

        let compact = ui.available_width() < 400.0;
        ui.horizontal(|ui| {
            widgets::section_title(
                ui,
                lang.pick("Destinations", "Destinations", "Destinos"),
                Some(&format!(
                    "{} {}",
                    view.destination_paths.len(),
                    lang.pick("active(s)", "active", "activo(s)")
                )),
            );

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let add = if compact {
                    widgets::icon_button(
                        ui,
                        Icon::Plus,
                        lang.pick(
                            "Ajouter des dossiers existants",
                            "Add existing folders",
                            "Añadir carpetas existentes",
                        ),
                    )
                } else {
                    widgets::Btn::secondary(lang.pick("Ajouter", "Add", "Añadir"))
                        .icon(Icon::Plus)
                        .show(ui)
                };
                if add.clicked() {
                    *action = Some(UiAction::AddDestinationFolders);
                }

                let create = if compact {
                    widgets::icon_button(
                        ui,
                        Icon::FolderPlus,
                        lang.pick(
                            "Créer un nouveau dossier",
                            "Create a new folder",
                            "Crear una nueva carpeta",
                        ),
                    )
                } else {
                    widgets::Btn::secondary(lang.pick("Nouveau", "New", "Nuevo"))
                        .icon(Icon::FolderPlus)
                        .show(ui)
                };
                if create.clicked() {
                    *action = Some(UiAction::OpenCreateFolder);
                }
            });
        });
        ui.add_space(theme::MD);

        if view.favorite_paths.is_empty() && view.destination_paths.is_empty() {
            empty_destinations(ui, lang, action);
            return;
        }

        ui.spacing_mut().item_spacing.y = theme::SM;

        for favorite in &view.favorite_paths {
            let active = view.destination_paths.contains(favorite);
            destination_row(ui, favorite, true, active, lang, action);
        }
        for destination in &view.destination_paths {
            if !view.favorite_paths.contains(destination) {
                destination_row(ui, destination, false, true, lang, action);
            }
        }
    });
}

fn empty_destinations(ui: &mut Ui, lang: crate::i18n::Language, action: &mut Option<UiAction>) {
    widgets::inset_frame()
        .inner_margin(Margin::same(theme::XL))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                icons::show(ui, Icon::Folder, 32.0, theme::TEXT_FAINT);
                ui.label(
                    RichText::new(lang.pick(
                        "Aucun dossier ne correspond ?",
                        "No folder fits?",
                        "¿Ninguna carpeta encaja?",
                    ))
                    .font(theme::body_strong())
                    .color(theme::TEXT),
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(lang.pick(
                            "Créez un dossier tout de suite, ou ajoutez des dossiers existants.",
                            "Create a folder right now, or add existing folders.",
                            "Crea una carpeta ahora mismo o añade carpetas existentes.",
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

/// Une destination : favorite (interrupteur) ou simple dossier ajouté pour la session.
fn destination_row(
    ui: &mut Ui,
    path: &std::path::Path,
    favorite: bool,
    active: bool,
    lang: crate::i18n::Language,
    action: &mut Option<UiAction>,
) {
    let full = path.display().to_string();

    Frame::none()
        .fill(theme::SURFACE_HI)
        .rounding(theme::R_XS)
        .inner_margin(Margin::symmetric(theme::MD, 8.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if favorite {
                    if widgets::switch(ui, active)
                        .on_hover_text(if active {
                            lang.pick(
                                "Utilisé comme destination",
                                "Used as a destination",
                                "Se usa como destino",
                            )
                        } else {
                            lang.pick(
                                "Ignoré pour cette session",
                                "Ignored for this session",
                                "Ignorado en esta sesión",
                            )
                        })
                        .clicked()
                    {
                        *action = Some(UiAction::ToggleFavorite(path.to_path_buf()));
                    }
                } else {
                    icons::show(ui, Icon::Folder, 16.0, theme::TEXT_DIM);
                }

                let actions_width = if favorite { 32.0 } else { 64.0 };
                let text_width = (ui.available_width() - actions_width - theme::SM * 2.0).max(60.0);
                ui.allocate_ui(vec2(text_width, 36.0), |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.set_max_width(text_width);
                        let name = widgets::ellipsis_label(
                            ui,
                            widgets::file_name(path),
                            theme::body_strong(),
                            if active { theme::TEXT } else { theme::TEXT_DIM },
                        );
                        name.on_hover_text(&full);
                        widgets::ellipsis_label(ui, full.clone(), theme::tiny(), theme::TEXT_FAINT);
                    });
                });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if favorite {
                        if widgets::icon_button_ex(
                            ui,
                            Icon::Close,
                            lang.pick(
                                "Retirer définitivement des favoris",
                                "Remove from favorites permanently",
                                "Quitar de favoritos definitivamente",
                            ),
                            true,
                            28.0,
                            None,
                        )
                        .clicked()
                        {
                            *action = Some(UiAction::RemoveFavorite(path.to_path_buf()));
                        }
                    } else {
                        if widgets::icon_button_ex(
                            ui,
                            Icon::Close,
                            lang.pick(
                                "Retirer de cette session",
                                "Remove from this session",
                                "Quitar de esta sesión",
                            ),
                            true,
                            28.0,
                            None,
                        )
                        .clicked()
                        {
                            *action = Some(UiAction::RemoveDestination(path.to_path_buf()));
                        }
                        if widgets::icon_button_ex(
                            ui,
                            Icon::Star,
                            lang.pick(
                                "Ajouter aux favoris",
                                "Add to favorites",
                                "Añadir a favoritos",
                            ),
                            true,
                            28.0,
                            None,
                        )
                        .clicked()
                        {
                            *action = Some(UiAction::SaveFavorite(path.to_path_buf()));
                        }
                    }
                });
            });
        });
}
