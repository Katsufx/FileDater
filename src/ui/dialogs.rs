//! Fenêtres modales (création de dossier, installation de FFmpeg, rapport)
//! et bandeau d'information après un plantage.

use eframe::egui::{
    self, vec2, Align2, Context, Frame, Id, Margin, Order, RichText, ScrollArea, Sense, Stroke, Ui,
};

use crate::contract::{
    AppView, CreateFolderView, DialogKind, FfmpegInstallView, FfmpegPhase, UiAction,
};
use crate::core::platform;
use crate::i18n::Language;

use super::icons::{self, Icon};
use super::{theme, widgets};

/// Affiche le bandeau de crash et les fenêtres modales.
/// Renvoie au plus une action, la modale étant prioritaire.
pub fn draw(ui: &mut Ui, view: &AppView) -> Option<UiAction> {
    let ctx = ui.ctx().clone();
    let mut action = crash_banner(&ctx, view);

    if view.dialog != DialogKind::CreateFolder {
        ctx.data_mut(|data| data.remove::<bool>(Id::new("filedater-folder-focus")));
    }

    let modal_action = match view.dialog {
        DialogKind::CreateFolder => view
            .create_folder
            .as_ref()
            .and_then(|draft| create_folder(&ctx, view, draft)),
        DialogKind::Report => report(&ctx, view),
        DialogKind::FfmpegInstall => view
            .ffmpeg_install
            .as_ref()
            .and_then(|install| ffmpeg_install(&ctx, install, view.lang)),
        DialogKind::None => None,
    };

    modal_action.or(action.take())
}

fn dim(ctx: &Context) {
    let screen = ctx.screen_rect();
    egui::Area::new(Id::new("filedater-modal-dim"))
        .order(Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(rect, 0.0, theme::SCRIM);
        });
}

/// Fermeture d'une modale : emplacement de l'action et action de fermeture.
struct ModalClose<'a> {
    slot: &'a mut Option<UiAction>,
    action: UiAction,
}

/// Cadre de modale centré, borné à la taille de la fenêtre (défile si nécessaire).
fn modal(
    ctx: &Context,
    id: &'static str,
    max_width: f32,
    lang: Language,
    title: &str,
    subtitle: Option<&str>,
    close: ModalClose<'_>,
    content: impl FnOnce(&mut Ui),
) {
    dim(ctx);

    let screen = ctx.screen_rect();
    let width = max_width.min(screen.width() - 24.0).max(240.0);
    let margin = if screen.width() < 480.0 { 16.0 } else { 20.0 };
    let max_height = (screen.height() - 32.0).max(200.0);

    egui::Area::new(Id::new(id))
        .order(Order::Tooltip)
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .show(ctx, |ui| {
            Frame::none()
                .fill(theme::CARD)
                .stroke(Stroke::new(1.0_f32, theme::BORDER))
                .rounding(theme::R_LG)
                .inner_margin(Margin::same(margin))
                .shadow(theme::shadow_lg())
                .show(ui, |ui| {
                    ui.set_width(width - margin * 2.0 - 2.0);
                    // egui 0.29 ne rattrape pas toujours la hauteur réelle d'une ScrollArea
                    // « auto_shrink » : on mémorise donc la hauteur du contenu mesurée à
                    // l'image précédente et on l'impose (bornée par la taille de la fenêtre).
                    let limit = max_height - margin * 2.0;
                    let height_id = Id::new(id).with("content-height");
                    let wanted = ui
                        .ctx()
                        .data(|data| data.get_temp::<f32>(height_id))
                        .unwrap_or(limit)
                        .clamp(80.0, limit);

                    let output = ScrollArea::vertical()
                        .id_salt(height_id)
                        .max_height(wanted)
                        .min_scrolled_height(wanted)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(title)
                                            .font(theme::title())
                                            .color(theme::TEXT),
                                    )
                                    .truncate(),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if widgets::icon_button_ex(
                                            ui,
                                            Icon::Close,
                                            lang.pick(
                                                "Fermer (Échap)",
                                                "Close (Esc)",
                                                "Cerrar (Esc)",
                                            ),
                                            true,
                                            32.0,
                                            None,
                                        )
                                        .clicked()
                                        {
                                            *close.slot = Some(close.action.clone());
                                        }
                                    },
                                );
                            });
                            if let Some(subtitle) = subtitle {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(subtitle)
                                            .font(theme::small())
                                            .color(theme::TEXT_DIM),
                                    )
                                    .wrap(),
                                );
                            }
                            ui.add_space(theme::MD);
                            content(ui);
                        });

                    let measured = output.content_size.y.min(limit);
                    if (measured - wanted).abs() > 0.5 {
                        ui.ctx()
                            .data_mut(|data| data.insert_temp(height_id, measured));
                        ui.ctx().request_repaint();
                    }
                });
        });
}

fn field_label(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme::small())
            .color(theme::TEXT_DIM),
    );
    ui.add_space(2.0);
}

// ── Création de dossier ─────────────────────────────────────────────────────

fn create_folder(ctx: &Context, view: &AppView, draft: &CreateFolderView) -> Option<UiAction> {
    let lang = view.lang;
    let mut action = None;
    let mut close = None;

    modal(
        ctx,
        "filedater-create-folder",
        500.0,
        lang,
        lang.pick("Créer un dossier", "Create a folder", "Crear una carpeta"),
        Some(lang.pick(
            "Il sera ajouté aux destinations. Vous choisissez son dossier parent à chaque fois.",
            "It will be added to the destinations. You choose its parent folder each time.",
            "Se añadirá a los destinos. Eliges su carpeta principal cada vez.",
        )),
        ModalClose {
            slot: &mut close,
            action: UiAction::CloseDialog,
        },
        |ui| {
            field_label(ui, lang.pick("Nom", "Name", "Nombre"));
            let mut name = draft.name.clone();
            let response = ui.add(
                egui::TextEdit::singleline(&mut name)
                    .hint_text(lang.pick("Ex. Photos 2026", "E.g. Photos 2026", "Ej. Fotos 2026"))
                    .desired_width(f32::INFINITY)
                    .margin(vec2(10.0, 8.0))
                    .font(theme::body()),
            );
            if response.changed() {
                action = Some(UiAction::SetFolderName(name));
            }
            let focus_id = Id::new("filedater-folder-focus");
            let focused_once = ui
                .ctx()
                .data(|data| data.get_temp::<bool>(focus_id))
                .unwrap_or(false);
            if !focused_once {
                response.request_focus();
                ui.ctx().data_mut(|data| data.insert_temp(focus_id, true));
            }

            ui.add_space(theme::MD);
            field_label(
                ui,
                lang.pick("Dossier parent", "Parent folder", "Carpeta principal"),
            );
            widgets::inset_frame()
                .stroke(Stroke::new(1.0_f32, theme::BORDER))
                .inner_margin(Margin::symmetric(10.0, 4.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let label = draft
                            .parent
                            .as_ref()
                            .map(|path| path.display().to_string())
                            .unwrap_or_else(|| {
                                lang.pick(
                                    "Aucun dossier choisi",
                                    "No folder chosen",
                                    "Ninguna carpeta elegida",
                                )
                                .to_string()
                            });
                        let reserve = 110.0;
                        ui.allocate_ui(
                            vec2((ui.available_width() - reserve).max(60.0), 30.0),
                            |ui| {
                                ui.with_layout(
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        let color = if draft.parent.is_some() {
                                            theme::TEXT
                                        } else {
                                            theme::TEXT_FAINT
                                        };
                                        widgets::ellipsis_label(
                                            ui,
                                            label.clone(),
                                            theme::small(),
                                            color,
                                        )
                                        .on_hover_text(label);
                                    },
                                );
                            },
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if widgets::Btn::secondary(lang.pick("Choisir…", "Choose…", "Elegir…"))
                                .show(ui)
                                .clicked()
                            {
                                action = Some(UiAction::ChooseFolderParent);
                            }
                        });
                    });
                });

            ui.add_space(theme::MD);
            ui.horizontal(|ui| {
                if widgets::switch(ui, draft.favorite).clicked() {
                    action = Some(UiAction::SetFolderFavorite(!draft.favorite));
                }
                ui.label(
                    RichText::new(lang.pick(
                        "Conserver dans les favoris",
                        "Keep in favorites",
                        "Guardar en favoritos",
                    ))
                    .font(theme::body())
                    .color(theme::TEXT),
                );
            });

            if let Some(error) = &draft.error {
                ui.add_space(theme::SM);
                ui.add(
                    egui::Label::new(
                        RichText::new(error)
                            .font(theme::small())
                            .color(theme::DANGER),
                    )
                    .wrap(),
                );
            }
            if view.current.is_some() {
                ui.add_space(theme::SM);
                ui.add(
                    egui::Label::new(
                        RichText::new(lang.pick(
                            "Le fichier affiché sera rangé dans ce nouveau dossier.",
                            "The displayed file will be filed into this new folder.",
                            "El archivo mostrado se guardará en esta nueva carpeta.",
                        ))
                        .font(theme::small())
                        .color(theme::ACCENT),
                    )
                    .wrap(),
                );
            }

            ui.add_space(theme::LG);
            widgets::button_row(ui, |ui| {
                if widgets::Btn::primary(lang.pick(
                    "Créer le dossier",
                    "Create the folder",
                    "Crear la carpeta",
                ))
                .icon(Icon::FolderPlus)
                .large()
                .show(ui)
                .clicked()
                {
                    action = Some(UiAction::SubmitCreateFolder);
                }
                if widgets::Btn::secondary(lang.pick("Annuler", "Cancel", "Cancelar"))
                    .large()
                    .show(ui)
                    .clicked()
                {
                    action = Some(UiAction::CloseDialog);
                }
            });
            ui.add_space(theme::XS);
            ui.label(
                RichText::new(lang.pick(
                    "Entrée : créer  ·  Échap : annuler",
                    "Enter: create  ·  Esc: cancel",
                    "Intro: crear  ·  Esc: cancelar",
                ))
                .font(theme::tiny())
                .color(theme::TEXT_FAINT),
            );

            if action.is_none() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                action = Some(UiAction::SubmitCreateFolder);
            }
            if ui.input(|input| input.key_pressed(egui::Key::Escape)) {
                action = Some(UiAction::CloseDialog);
            }
        },
    );

    action.or(close)
}

// ── Installation de FFmpeg ──────────────────────────────────────────────────

fn ffmpeg_install(ctx: &Context, view: &FfmpegInstallView, lang: Language) -> Option<UiAction> {
    let mut action = None;
    let mut close = None;
    let busy = view.phase.is_busy();

    let title = if view.phase == FfmpegPhase::Ready {
        lang.pick("FFmpeg est prêt", "FFmpeg is ready", "FFmpeg está listo")
    } else {
        lang.pick(
            "Activer la lecture vidéo",
            "Enable video playback",
            "Activar la reproducción de vídeo",
        )
    };
    let dismiss = if busy {
        UiAction::CancelFfmpegInstall
    } else {
        UiAction::DismissFfmpegPrompt(view.never_ask)
    };

    modal(
        ctx,
        "filedater-ffmpeg-install",
        540.0,
        lang,
        title,
        None,
        ModalClose {
            slot: &mut close,
            action: dismiss.clone(),
        },
        |ui| {
            match view.phase {
                FfmpegPhase::Downloading | FfmpegPhase::Verifying | FfmpegPhase::Extracting => {
                    ui.add(
                        egui::Label::new(
                            RichText::new(match view.phase {
                                FfmpegPhase::Downloading => lang.pick(
                                    "Téléchargement de FFmpeg depuis FFmpeg-Builds…",
                                    "Downloading FFmpeg from FFmpeg-Builds…",
                                    "Descargando FFmpeg desde FFmpeg-Builds…",
                                ),
                                FfmpegPhase::Verifying => lang.pick(
                                    "Vérification de l'archive…",
                                    "Verifying the archive…",
                                    "Verificando el archivo…",
                                ),
                                _ => lang.pick(
                                    "Extraction de FFmpeg et de ses bibliothèques…",
                                    "Extracting FFmpeg and its libraries…",
                                    "Extrayendo FFmpeg y sus bibliotecas…",
                                ),
                            })
                            .font(theme::body())
                            .color(theme::TEXT_DIM),
                        )
                        .wrap(),
                    );
                    ui.add_space(theme::MD);

                    if let Some(fraction) = view.fraction {
                        widgets::progress_bar(ui, ui.available_width(), fraction, theme::ACCENT);
                        ui.add_space(theme::XS);
                        ui.label(
                            RichText::new(format!(
                                "{} %",
                                (fraction.clamp(0.0, 1.0) * 100.0).round() as u32
                            ))
                            .font(theme::small())
                            .color(theme::TEXT_DIM),
                        );
                    } else {
                        ui.horizontal(|ui| {
                            ui.add(egui::Spinner::new().size(16.0).color(theme::ACCENT));
                            ui.label(
                                RichText::new(lang.pick(
                                    "Opération en cours…",
                                    "Operation in progress…",
                                    "Operación en curso…",
                                ))
                                .font(theme::small())
                                .color(theme::TEXT_DIM),
                            );
                        });
                    }

                    if !view.detail.is_empty() {
                        ui.add_space(theme::XS);
                        ui.add(
                            egui::Label::new(
                                RichText::new(&view.detail)
                                    .font(theme::tiny())
                                    .color(theme::TEXT_FAINT),
                            )
                            .wrap(),
                        );
                    }

                    ui.add_space(theme::LG);
                    widgets::button_row(ui, |ui| {
                        if widgets::Btn::secondary(lang.pick("Annuler", "Cancel", "Cancelar"))
                            .large()
                            .show(ui)
                            .clicked()
                        {
                            action = Some(UiAction::CancelFfmpegInstall);
                        }
                        ui.label(
                            RichText::new(lang.pick(
                                "Aucun droit administrateur requis",
                                "No administrator rights required",
                                "No se requieren permisos de administrador",
                            ))
                            .font(theme::tiny())
                            .color(theme::TEXT_FAINT),
                        );
                    });
                }
                FfmpegPhase::Ready => {
                    ui.add(
                        egui::Label::new(
                            RichText::new(lang.pick(
                                "La lecture vidéo est maintenant disponible. Aucun redémarrage n'est nécessaire.",
                                "Video playback is now available. No restart is needed.",
                                "La reproducción de vídeo ya está disponible. No hace falta reiniciar.",
                            ))
                            .font(theme::body())
                            .color(theme::TEXT_DIM),
                        )
                        .wrap(),
                    );
                    if !view.detail.is_empty() {
                        ui.add_space(theme::SM);
                        ui.add(
                            egui::Label::new(
                                RichText::new(&view.detail)
                                    .font(theme::tiny())
                                    .color(theme::TEXT_FAINT),
                            )
                            .wrap(),
                        );
                    }
                    ui.add_space(theme::LG);
                    widgets::button_row(ui, |ui| {
                        if widgets::Btn::primary(lang.pick("Continuer", "Continue", "Continuar"))
                            .icon(Icon::Check)
                            .large()
                            .show(ui)
                            .clicked()
                        {
                            action = Some(UiAction::CloseDialog);
                        }
                        if widgets::Btn::secondary(lang.pick(
                            "Ouvrir la page FFmpeg",
                            "Open the FFmpeg page",
                            "Abrir la página de FFmpeg",
                        ))
                        .large()
                        .show(ui)
                        .clicked()
                        {
                            action = Some(UiAction::OpenFfmpegPage);
                        }
                    });
                }
                FfmpegPhase::Idle | FfmpegPhase::Failed => {
                    ui.add(
                        egui::Label::new(
                            RichText::new(platform::ffmpeg_missing_hint(lang))
                                .font(theme::body())
                                .color(theme::TEXT_DIM),
                        )
                        .wrap(),
                    );
                    ui.add_space(theme::MD);

                    widgets::inset_frame()
                        .inner_margin(Margin::same(theme::MD))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.spacing_mut().item_spacing.y = 4.0;
                            let lines: Vec<&str> = if platform::supports_ffmpeg_auto_install()
                            {
                                vec![
                                    lang.pick(
                                        "Build LGPL partagé officiel de FFmpeg-Builds (environ 83 Mo).",
                                        "Official shared LGPL build from FFmpeg-Builds (about 83 MB).",
                                        "Compilación LGPL compartida oficial de FFmpeg-Builds (unos 83 MB).",
                                    ),
                                    lang.pick(
                                        "Archive vérifiée par SHA-256 avant extraction.",
                                        "Archive verified with SHA-256 before extraction.",
                                        "Archivo verificado con SHA-256 antes de la extracción.",
                                    ),
                                    lang.pick(
                                        "Installé dans %LOCALAPPDATA%\\FileDater\\ffmpeg.",
                                        "Installed in %LOCALAPPDATA%\\FileDater\\ffmpeg.",
                                        "Instalado en %LOCALAPPDATA%\\FileDater\\ffmpeg.",
                                    ),
                                    lang.pick(
                                        "Aucun changement du PATH ni du registre Windows.",
                                        "No changes to PATH or the Windows registry.",
                                        "Sin cambios en PATH ni en el registro de Windows.",
                                    ),
                                ]
                            } else {
                                vec![
                                    lang.pick(
                                        "FFmpeg est fourni par votre distribution (paquet « ffmpeg »).",
                                        "FFmpeg is provided by your distribution (the “ffmpeg” package).",
                                        "FFmpeg lo proporciona tu distribución (el paquete «ffmpeg»).",
                                    ),
                                    lang.pick(
                                        "Installez-le avec votre gestionnaire de paquets, puis vérifiez à nouveau.",
                                        "Install it with your package manager, then check again.",
                                        "Instálalo con tu gestor de paquetes y vuelve a comprobarlo.",
                                    ),
                                    lang.pick(
                                        "FileDater utilise le binaire présent dans le PATH.",
                                        "FileDater uses the binary available in PATH.",
                                        "FileDater usa el binario disponible en PATH.",
                                    ),
                                    lang.pick(
                                        "Installation et mises à jour suivent votre distribution.",
                                        "Installation and updates follow your distribution.",
                                        "La instalación y las actualizaciones siguen tu distribución.",
                                    ),
                                ]
                            };
                            for line in lines {
                                ui.horizontal(|ui| {
                                    icons::show(ui, Icon::Check, 16.0, theme::SUCCESS);
                                    let galley = ui.painter().layout_no_wrap(
                                        line.to_owned(),
                                        theme::small(),
                                        theme::TEXT,
                                    );
                                    if galley.size().x <= ui.available_width() {
                                        widgets::ink_label(
                                            ui,
                                            line,
                                            theme::small(),
                                            theme::TEXT,
                                        );
                                    } else {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(line)
                                                    .font(theme::small())
                                                    .color(theme::TEXT),
                                            )
                                            .wrap(),
                                        );
                                    }
                                });
                            }
                        });

                    if view.phase == FfmpegPhase::Failed {
                        ui.add_space(theme::MD);
                        Frame::none()
                            .fill(theme::DANGER.gamma_multiply(0.12))
                            .stroke(Stroke::new(1.0_f32, theme::DANGER.gamma_multiply(0.5)))
                            .rounding(theme::R_XS)
                            .inner_margin(Margin::same(theme::MD))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&view.detail)
                                            .font(theme::small())
                                            .color(theme::DANGER),
                                    )
                                    .wrap(),
                                );
                            });
                    }

                    ui.add_space(theme::MD);
                    let mut never_ask = view.never_ask;
                    ui.horizontal(|ui| {
                        if widgets::switch(ui, never_ask).clicked() {
                            never_ask = !never_ask;
                            action = Some(UiAction::SetFfmpegNeverAsk(never_ask));
                        }
                        ui.label(
                            RichText::new(lang.pick(
                                "Ne plus proposer au démarrage",
                                "Do not offer this at startup again",
                                "No volver a ofrecerlo al iniciar",
                            ))
                            .font(theme::body())
                            .color(theme::TEXT),
                        );
                    });

                    ui.add_space(theme::LG);
                    widgets::button_row(ui, |ui| {
                        let failed = view.phase == FfmpegPhase::Failed;
                        let auto = platform::supports_ffmpeg_auto_install();
                        let (label, install) = if failed || !auto {
                            (
                                if auto {
                                    lang.pick(
                                        "Réessayer l'installation",
                                        "Retry installation",
                                        "Reintentar la instalación",
                                    )
                                } else {
                                    lang.pick(
                                        "Vérifier à nouveau",
                                        "Check again",
                                        "Comprobar de nuevo",
                                    )
                                },
                                UiAction::RetryFfmpegInstall,
                            )
                        } else {
                            (
                                lang.pick(
                                    "Installer pour moi",
                                    "Install for me",
                                    "Instalar por mí",
                                ),
                                UiAction::InstallFfmpeg,
                            )
                        };
                        if widgets::Btn::primary(label)
                            .icon(if auto { Icon::Download } else { Icon::Check })
                            .large()
                            .enabled(!busy)
                            .show(ui)
                            .clicked()
                        {
                            action = Some(install);
                        }
                        if widgets::Btn::secondary(lang.pick("Plus tard", "Later", "Más tarde"))
                            .large()
                            .enabled(!busy)
                            .show(ui)
                            .clicked()
                        {
                            action = Some(UiAction::DismissFfmpegPrompt(never_ask));
                        }
                        if failed
                            && widgets::Btn::ghost(lang.pick(
                                "Ouvrir la page FFmpeg",
                                "Open the FFmpeg page",
                                "Abrir la página de FFmpeg",
                            ))
                            .large()
                            .show(ui)
                            .clicked()
                        {
                            action = Some(UiAction::OpenFfmpegPage);
                        }
                    });
                }
            }

            if action.is_none() && ui.input(|input| input.key_pressed(egui::Key::Escape)) {
                action = Some(dismiss.clone());
            }
        },
    );

    action.or(close)
}

// ── Rapport ─────────────────────────────────────────────────────────────────

fn report(ctx: &Context, view: &AppView) -> Option<UiAction> {
    let lang = view.lang;
    let mut action = None;
    let mut close = None;
    let text_height = (ctx.screen_rect().height() - 300.0).clamp(120.0, 420.0);

    modal(
        ctx,
        "filedater-report",
        720.0,
        lang,
        lang.pick(
            "Rapport d'erreurs et de crash",
            "Error and crash report",
            "Informe de errores y fallos",
        ),
        Some(lang.pick(
            "Copiez ce rapport pour signaler un problème. Aucun contenu de fichier n'y figure.",
            "Copy this report to report a problem. No file contents are included.",
            "Copia este informe para notificar un problema. No contiene el contenido de archivos.",
        )),
        ModalClose {
            slot: &mut close,
            action: UiAction::CloseDialog,
        },
        |ui| {
            widgets::inset_frame()
                .stroke(Stroke::new(1.0_f32, theme::BORDER))
                .inner_margin(Margin::same(theme::MD))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ScrollArea::vertical()
                        .max_height(text_height)
                        .auto_shrink([false, true])
                        .show(ui, |ui| match &view.report_text {
                            Some(text) => {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(text).font(theme::mono()).color(theme::TEXT),
                                    )
                                    .wrap()
                                    .selectable(true),
                                );
                            }
                            None => {
                                ui.label(
                                    RichText::new(lang.pick(
                                        "Rapport vide.",
                                        "Empty report.",
                                        "Informe vacío.",
                                    ))
                                    .font(theme::small())
                                    .color(theme::TEXT_DIM),
                                );
                            }
                        });
                });

            ui.add_space(theme::MD);
            widgets::button_row(ui, |ui| {
                if widgets::Btn::primary(lang.pick(
                    "Copier le rapport",
                    "Copy the report",
                    "Copiar el informe",
                ))
                .large()
                .show(ui)
                .clicked()
                {
                    action = Some(UiAction::CopyReport);
                }
                if widgets::Btn::secondary(lang.pick(
                    "Ouvrir le dossier des rapports",
                    "Open the reports folder",
                    "Abrir la carpeta de informes",
                ))
                .icon(Icon::Folder)
                .large()
                .show(ui)
                .clicked()
                {
                    action = Some(UiAction::OpenReportFolder);
                }
                if widgets::Btn::ghost(lang.pick("Fermer", "Close", "Cerrar"))
                    .large()
                    .show(ui)
                    .clicked()
                {
                    action = Some(UiAction::CloseDialog);
                }
            });

            if ui.input(|input| input.key_pressed(egui::Key::Escape)) {
                action = Some(UiAction::CloseDialog);
            }
        },
    );

    action.or(close)
}

// ── Bandeau de crash ────────────────────────────────────────────────────────

fn crash_banner(ctx: &Context, view: &AppView) -> Option<UiAction> {
    if view.dialog != DialogKind::None {
        return None;
    }
    let lang = view.lang;
    let notice = view.crash_notice.as_ref()?;
    let mut action = None;

    let width = (ctx.screen_rect().width() - 24.0).clamp(240.0, 560.0);

    egui::Area::new(Id::new("filedater-crash-banner"))
        .order(Order::Foreground)
        .anchor(Align2::CENTER_TOP, vec2(0.0, 12.0))
        .show(ctx, |ui| {
            Frame::none()
                .fill(theme::CARD)
                .stroke(Stroke::new(1.0_f32, theme::WARN.gamma_multiply(0.7)))
                .rounding(theme::R_MD)
                .inner_margin(Margin::same(theme::MD))
                .shadow(theme::shadow_lg())
                .show(ui, |ui| {
                    ui.set_width(width - theme::MD * 2.0 - 2.0);
                    ui.horizontal_top(|ui| {
                        icons::show(ui, Icon::Info, 18.0, theme::WARN);
                        ui.vertical(|ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(lang.pick(
                                        "FileDater s'est fermé brutalement la dernière fois.",
                                        "FileDater closed unexpectedly last time.",
                                        "FileDater se cerró inesperadamente la última vez.",
                                    ))
                                    .font(theme::body_strong())
                                    .color(theme::TEXT),
                                )
                                .wrap(),
                            );
                            let summary = notice.lines().find(|line| {
                                line.contains("Message :")
                                    || line.contains("Message:")
                                    || line.contains("Mensaje :")
                                    || line.contains("Mensaje:")
                            });
                            let fallback = lang.pick(
                                "Un rapport a été enregistré.",
                                "A report was saved.",
                                "Se ha guardado un informe.",
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(widgets::truncate(
                                        summary.unwrap_or(fallback),
                                        110,
                                    ))
                                    .font(theme::tiny())
                                    .color(theme::TEXT_DIM),
                                )
                                .wrap(),
                            );
                        });
                    });
                    ui.add_space(theme::SM);
                    widgets::button_row(ui, |ui| {
                        if widgets::Btn::primary(lang.pick(
                            "Voir le rapport",
                            "View the report",
                            "Ver el informe",
                        ))
                        .show(ui)
                        .clicked()
                        {
                            action = Some(UiAction::OpenReport);
                        }
                        if widgets::Btn::ghost(lang.pick("Ignorer", "Ignore", "Ignorar"))
                            .show(ui)
                            .clicked()
                        {
                            action = Some(UiAction::DismissCrashNotice);
                        }
                    });
                });
        });

    action
}
