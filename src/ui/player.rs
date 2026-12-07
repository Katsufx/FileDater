//! Aperçu du fichier courant et contrôles de lecture audio/vidéo.

use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, CursorIcon, Layout, Rect, RichText, Sense, Stroke,
    TextureHandle, Ui,
};

use crate::contract::{FileView, MediaKind, PlaybackState, UiAction};

use super::icons::{self, Icon};
use super::{theme, widgets};

pub fn kind_icon(kind: MediaKind) -> Icon {
    match kind {
        MediaKind::Image => Icon::Image,
        MediaKind::Audio => Icon::Note,
        MediaKind::Video => Icon::Film,
        MediaKind::Text | MediaKind::Other => Icon::File,
    }
}

pub fn kind_color(kind: MediaKind) -> Color32 {
    match kind {
        MediaKind::Image => theme::KIND_IMAGE,
        MediaKind::Audio => theme::KIND_AUDIO,
        MediaKind::Video => theme::KIND_VIDEO,
        MediaKind::Text => theme::KIND_TEXT,
        MediaKind::Other => theme::TEXT_DIM,
    }
}

/// Zone d'aperçu de hauteur `height`.
pub fn preview(ui: &mut Ui, file: &FileView, height: f32, action: &mut Option<UiAction>) {
    match file.media.kind {
        MediaKind::Text => text_preview(ui, file, height),
        MediaKind::Audio => audio_preview(ui, file, height),
        MediaKind::Video => video_preview(ui, file, height, action),
        MediaKind::Other if file.media.text.is_some() => text_preview(ui, file, height),
        _ => image_preview(ui, file, height),
    }
}

fn paint_texture(painter: &egui::Painter, rect: Rect, texture: &TextureHandle, scale: f32) {
    let size = texture.size_vec2();
    if size.x <= 0.0 || size.y <= 0.0 {
        return;
    }
    let fit = (rect.width() / size.x).min(rect.height() / size.y) * scale;
    let image_rect = Rect::from_center_size(rect.center(), size * fit);
    painter.with_clip_rect(rect).image(
        texture.id(),
        image_rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );
}

fn wrapped_note(painter: &egui::Painter, rect: Rect, note: &str) {
    let galley = painter.layout(
        note.to_owned(),
        theme::tiny(),
        theme::WARN,
        (rect.width() - 32.0).max(40.0),
    );
    let band_height = galley.size().y + 16.0;
    let band = Rect::from_min_max(
        pos2(rect.left() + 8.0, rect.bottom() - band_height - 8.0),
        pos2(rect.right() - 8.0, rect.bottom() - 8.0),
    );
    painter.rect_filled(band, theme::R_XS, Color32::from_black_alpha(190));
    painter.galley(
        pos2(band.center().x - galley.size().x / 2.0, band.top() + 8.0),
        galley,
        theme::WARN,
    );
}

fn text_preview(ui: &mut Ui, file: &FileView, height: f32) {
    let width = ui.available_width();
    let margin = 12.0;

    ui.allocate_ui(vec2(width, height), |ui| {
        widgets::inset_frame()
            .stroke(Stroke::new(1.0_f32, theme::BORDER))
            .inner_margin(egui::Margin::same(margin))
            .show(ui, |ui| {
                ui.set_min_size(vec2(
                    width - margin * 2.0 - 2.0,
                    (height - margin * 2.0 - 2.0).max(20.0),
                ));
                ui.set_max_size(ui.min_size());

                let Some(text) = &file.media.text else {
                    ui.centered_and_justified(|ui| {
                        ui.label(
                            RichText::new(file.lang.pick(
                                "Lecture du texte…",
                                "Reading text…",
                                "Leyendo el texto…",
                            ))
                            .font(theme::small())
                            .color(theme::TEXT_DIM),
                        );
                    });
                    return;
                };

                let reserve = if file.media.text_truncated { 22.0 } else { 0.0 };
                let font = if file.media.kind == MediaKind::Text {
                    theme::mono()
                } else {
                    theme::body()
                };
                egui::ScrollArea::vertical()
                    .max_height((ui.available_height() - reserve).max(20.0))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(RichText::new(text).font(font).color(theme::TEXT))
                                .wrap()
                                .selectable(true),
                        );
                    });

                if file.media.text_truncated {
                    ui.label(
                        RichText::new(file.lang.pick(
                            "Aperçu limité — le fichier est plus volumineux.",
                            "Preview limited — the file is larger.",
                            "Vista previa limitada — el archivo es más grande.",
                        ))
                        .font(theme::tiny())
                        .color(theme::WARN),
                    );
                }
            });
    });
}

fn image_preview(ui: &mut Ui, file: &FileView, height: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    ui.painter().rect_filled(rect, theme::R_XS, theme::INSET);

    match &file.media.texture {
        Some(texture) => paint_texture(ui.painter(), rect.shrink(6.0), texture, 1.0),
        None => empty_state(ui, rect, file),
    }
}

fn audio_preview(ui: &mut Ui, file: &FileView, height: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    ui.painter().rect_filled(rect, theme::R_XS, theme::INSET);

    match &file.media.texture {
        Some(texture) => paint_texture(ui.painter(), rect.shrink(10.0), texture, 0.96),
        None => {
            let radius = (rect.height() * 0.26).clamp(30.0, 64.0);
            let center = rect.center() - vec2(0.0, 6.0);
            let painter = ui.painter();
            painter.circle_filled(center, radius, theme::SURFACE_HI);
            painter.circle_stroke(
                center,
                radius,
                Stroke::new(2.0_f32, theme::KIND_AUDIO.gamma_multiply(0.8)),
            );
            painter.circle_filled(center, radius * 0.18, theme::INSET);
            icons::paint(painter, Icon::Note, center, radius * 0.9, theme::KIND_AUDIO);
        }
    }

    if let Some(note) = &file.media.note {
        wrapped_note(ui.painter(), rect, note);
    }
}

fn video_preview(ui: &mut Ui, file: &FileView, height: f32, action: &mut Option<UiAction>) {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let live = file.media.state == PlaybackState::Playing;
    let painter = ui.painter();

    match &file.media.texture {
        Some(texture) => {
            painter.rect_filled(rect, theme::R_XS, theme::BLACK);
            paint_texture(painter, rect, texture, 1.0);
        }
        None => {
            // Placeholder vidéo : dégradé radial de la gamme, icône claire au centre.
            theme::paint_radial(painter, rect, theme::R_XS);
            icons::paint(painter, Icon::Film, rect.center(), 44.0, theme::TEXT);
        }
    }

    if live {
        let badge = Rect::from_min_size(rect.left_top() + vec2(12.0, 12.0), vec2(104.0, 24.0));
        painter.rect_filled(badge, theme::R_PILL, Color32::from_black_alpha(170));
        painter.circle_filled(badge.left_center() + vec2(14.0, 0.0), 4.0, theme::SUCCESS);
        painter.text(
            badge.left_center() + vec2(26.0, 0.0),
            Align2::LEFT_CENTER,
            file.lang.pick("En lecture", "Playing", "Reproduciendo"),
            theme::tiny(),
            theme::SUCCESS,
        );
    } else {
        let center = rect.center();
        painter.circle_filled(center, 32.0, Color32::from_black_alpha(160));
        painter.circle_stroke(center, 32.0, Stroke::new(1.5_f32, theme::white(160)));
        icons::paint(
            painter,
            Icon::Play,
            center + vec2(2.0, 0.0),
            26.0,
            Color32::WHITE,
        );
    }

    if let Some(note) = &file.media.note {
        wrapped_note(ui.painter(), rect, note);
    }

    if response.clicked() {
        *action = Some(UiAction::PlayPause);
    }
}

fn empty_state(ui: &mut Ui, rect: Rect, file: &FileView) {
    let center = rect.center();
    icons::paint(
        ui.painter(),
        kind_icon(file.media.kind),
        center - vec2(0.0, 16.0),
        40.0,
        theme::TEXT_FAINT,
    );

    let message = if file.preview_pending {
        file.lang.pick(
            "Aperçu en cours de génération…",
            "Generating preview…",
            "Generando vista previa…",
        )
    } else {
        file.lang.pick(
            "Aperçu indisponible pour ce format",
            "Preview unavailable for this format",
            "Vista previa no disponible para este formato",
        )
    };
    ui.painter().text(
        center + vec2(0.0, 24.0),
        Align2::CENTER_CENTER,
        message,
        theme::small(),
        theme::TEXT_DIM,
    );
}

/// Barre de lecture : lecture/pause, arrêt, temps, progression, volume.
pub fn controls(ui: &mut Ui, file: &FileView, narrow: bool, action: &mut Option<UiAction>) {
    let media = &file.media;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = theme::SM;

        let playing = media.state.is_playing();
        let (rect, response) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::click());
        let hovered = response.hovered();
        if hovered {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        ui.painter().circle_filled(
            rect.center(),
            20.0,
            if response.is_pointer_button_down_on() {
                theme::ACCENT_PRESS
            } else if hovered {
                theme::ACCENT_HOVER
            } else {
                theme::ACCENT
            },
        );
        icons::paint(
            ui.painter(),
            if playing { Icon::Pause } else { Icon::Play },
            rect.center()
                + if playing {
                    vec2(0.0, 0.0)
                } else {
                    vec2(1.0, 0.0)
                },
            17.0,
            Color32::WHITE,
        );
        if response.clicked() {
            set(action, UiAction::PlayPause);
        }
        response.on_hover_text(if playing {
            file.lang
                .pick("Pause (Espace)", "Pause (Space)", "Pausa (Espacio)")
        } else {
            file.lang
                .pick("Lecture (Espace)", "Play (Space)", "Reproducir (Espacio)")
        });

        if widgets::icon_button_ex(
            ui,
            Icon::Stop,
            file.lang.pick("Arrêter", "Stop", "Detener"),
            true,
            32.0,
            None,
        )
        .clicked()
        {
            set(action, UiAction::StopPlayback);
        }

        let time = match media.duration {
            Some(duration) if duration > 0.0 => format!(
                "{} / {}",
                widgets::format_time(media.position),
                widgets::format_time(duration)
            ),
            _ => widgets::format_time(media.position),
        };
        widgets::ink_label(ui, time, theme::small(), theme::TEXT_DIM);

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if !narrow {
                let out = widgets::slider(ui, 84.0, media.volume, "volume");
                if out.changed {
                    set(action, UiAction::SetVolume(out.value));
                }
                icons::show(ui, Icon::Volume, 16.0, theme::TEXT_DIM);
                ui.add_space(theme::SM);
            }

            if let Some(duration) = media.duration.filter(|duration| *duration > 0.0) {
                let fraction = (media.position / duration).clamp(0.0, 1.0) as f32;
                let out = widgets::slider(ui, ui.available_width(), fraction, "seek");
                if out.released {
                    set(action, UiAction::Seek(out.value as f64 * duration));
                }
            }
        });
    });
}

fn set(action: &mut Option<UiAction>, value: UiAction) {
    if action.is_none() {
        *action = Some(value);
    }
}
