//! Composants réutilisables : boutons, pastilles, interrupteurs, curseurs, etc.
//! Tout est dessiné au pinceau pour garder un rendu net et cohérent.

use std::hash::Hash;

use eframe::egui::{
    self, pos2, vec2, Align, Color32, CursorIcon, Frame, Layout, Margin, Rect, Response, RichText,
    Sense, Stroke, Ui, UiBuilder, Vec2, WidgetInfo, WidgetType,
};

use super::icons::{self, Icon};
use super::theme;

/// Position verticale du haut d'un galley pour que l'encre des glyphes soit
/// centrée sur `center_y`. `galley.size()` inclut l'espace des jambages et
/// décale visiblement le texte vers le bas par rapport à une icône centrée.
pub(crate) fn centered_galley_top(galley: &egui::Galley, center_y: f32) -> f32 {
    let ink_center = galley
        .rows
        .first()
        .map(|row| {
            let bounds = row.visuals.mesh_bounds;
            if bounds.height().is_finite() && bounds.height() > 0.0 {
                bounds.center().y
            } else {
                row.rect.center().y
            }
        })
        .unwrap_or_else(|| galley.size().y / 2.0);
    center_y - ink_center
}

// ── Conteneurs ──────────────────────────────────────────────────────────────

pub fn card_frame() -> Frame {
    Frame::none()
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.0_f32, theme::BORDER))
        .rounding(theme::R_LG)
        .inner_margin(Margin::same(theme::LG))
}

pub fn inset_frame() -> Frame {
    Frame::none().fill(theme::INSET).rounding(theme::R_XS)
}

/// Colonne centrée de largeur maximale `max_width` (se réduit avec la fenêtre).
pub fn content_column<R>(ui: &mut Ui, max_width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let rect = ui.available_rect_before_wrap();
    let width = rect.width().min(max_width);
    let left = rect.center().x - width / 2.0;
    let column = Rect::from_min_max(pos2(left, rect.top()), pos2(left + width, rect.bottom()));

    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(column)
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_width(width);
    let result = add(&mut child);
    ui.allocate_rect(child.min_rect(), Sense::hover());
    result
}

pub fn hairline(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, theme::BORDER);
}

pub fn section_title(ui: &mut Ui, title: &str, subtitle: Option<&str>) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ink_label(ui, title.to_owned(), theme::heading(), theme::TEXT);
        if let Some(subtitle) = subtitle {
            ink_label(ui, subtitle.to_owned(), theme::small(), theme::TEXT_DIM);
        }
    });
}

/// Libellé sur une ligne dont l'encre est centrée verticalement dans son cadre.
/// À utiliser dès qu'un texte voisine une icône dessinée au pinceau.
pub fn ink_label(
    ui: &mut Ui,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
) -> Response {
    let galley = ui.painter().layout_no_wrap(text.into(), font, color);
    let (rect, response) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley_with_override_text_color(
        pos2(rect.left(), centered_galley_top(&galley, rect.center().y)),
        galley,
        color,
    );
    response
}

/// Comme [`ink_label`], mais tronque le texte avec « … » selon la largeur disponible.
pub fn ellipsis_ink_label(
    ui: &mut Ui,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
) -> Response {
    let text = text.into();
    let galley = truncated_galley(ui.painter(), &text, font, color, ui.available_width());
    let (rect, response) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley_with_override_text_color(
        pos2(rect.left(), centered_galley_top(&galley, rect.center().y)),
        galley,
        color,
    );
    response
}

/// Rangée de boutons qui passe à la ligne si la fenêtre est étroite. La hauteur de
/// rangée est celle des grands boutons, sinon egui sous-estime la hauteur du bloc
/// et rogne le bas des fenêtres modales.
pub fn button_row(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().interact_size.y = 44.0;
        add(ui);
    });
}

// ── Boutons ─────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

pub struct Btn<'a> {
    label: &'a str,
    tone: Tone,
    icon: Option<Icon>,
    enabled: bool,
    min_width: f32,
    fill: bool,
    large: bool,
    kbd: Option<&'a str>,
}

impl<'a> Btn<'a> {
    fn base(label: &'a str, tone: Tone) -> Self {
        Self {
            label,
            tone,
            icon: None,
            enabled: true,
            min_width: 0.0,
            fill: false,
            large: false,
            kbd: None,
        }
    }

    pub fn primary(label: &'a str) -> Self {
        Self::base(label, Tone::Primary)
    }

    pub fn secondary(label: &'a str) -> Self {
        Self::base(label, Tone::Secondary)
    }

    pub fn ghost(label: &'a str) -> Self {
        Self::base(label, Tone::Ghost)
    }

    pub fn danger(label: &'a str) -> Self {
        Self::base(label, Tone::Danger)
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = width;
        self
    }

    /// Occupe toute la largeur disponible.
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }

    pub fn large(mut self) -> Self {
        self.large = true;
        self
    }

    /// Raccourci clavier affiché dans le bouton.
    pub fn kbd(mut self, hint: &'a str) -> Self {
        self.kbd = Some(hint);
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let enabled = self.enabled;
        let (bg, bg_hover, fg, fg_hover, border) = match self.tone {
            Tone::Primary => (
                theme::ACCENT,
                theme::ACCENT_HOVER,
                theme::ACCENT_TEXT,
                theme::ACCENT_TEXT,
                None,
            ),
            Tone::Secondary => (
                theme::HOVER,
                theme::PRESSED,
                theme::TEXT,
                theme::TEXT,
                Some(theme::BORDER),
            ),
            Tone::Ghost => (
                Color32::TRANSPARENT,
                theme::HOVER,
                theme::TEXT_DIM,
                theme::TEXT,
                None,
            ),
            Tone::Danger => (
                theme::DANGER,
                theme::DANGER_HOVER,
                theme::ACCENT_TEXT,
                theme::ACCENT_TEXT,
                None,
            ),
        };

        let font = if self.tone == Tone::Ghost {
            theme::body()
        } else {
            theme::body_strong()
        };
        let galley = ui.painter().layout_no_wrap(self.label.to_owned(), font, fg);
        let kbd_galley = self.kbd.map(|hint| {
            ui.painter()
                .layout_no_wrap(hint.to_owned(), theme::tiny(), theme::TEXT_DIM)
        });

        let icon_size = 16.0;
        let gap = 7.0;
        let mut content_width = galley.size().x;
        if self.icon.is_some() {
            content_width += icon_size + gap;
        }
        if let Some(kbd) = &kbd_galley {
            content_width += gap + kbd.size().x + 10.0;
        }

        let padding = if self.tone == Tone::Ghost { 10.0 } else { 16.0 };
        let height = if self.large { 44.0 } else { 36.0 };
        let mut width = (content_width + padding * 2.0).max(self.min_width);
        if self.fill {
            width = width.max(ui.available_width());
        }

        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), sense);

        let hovered = enabled && response.hovered();
        if hovered {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let t = ui
            .ctx()
            .animate_bool_with_time(response.id.with("hover"), hovered, 0.12);

        let pressed = enabled && response.is_pointer_button_down_on();
        let (fill, text_color) = if !enabled {
            // Fluent : un bouton principal désactivé devient un voile blanc à 16 %.
            let fill = match self.tone {
                Tone::Ghost => Color32::TRANSPARENT,
                Tone::Primary | Tone::Danger => theme::white(41),
                Tone::Secondary => theme::white(10),
            };
            (fill, theme::TEXT_FAINT)
        } else if pressed {
            let fill = match self.tone {
                Tone::Primary => theme::ACCENT_PRESS,
                Tone::Danger => theme::DANGER_PRESS,
                Tone::Secondary | Tone::Ghost => theme::white(10),
            };
            (fill, fg)
        } else {
            (bg.lerp_to_gamma(bg_hover, t), fg.lerp_to_gamma(fg_hover, t))
        };

        let painter = ui.painter();
        painter.rect_filled(rect, theme::R_SM, fill);
        if let Some(border) = border.filter(|_| enabled) {
            painter.rect_stroke(rect, theme::R_SM, Stroke::new(1.0_f32, border));
        }
        if response.has_focus() {
            focus_ring(painter, rect, theme::R_SM);
        }

        let mut x = rect.center().x - content_width / 2.0;
        let cy = rect.center().y;
        if let Some(icon) = self.icon {
            icons::paint(
                painter,
                icon,
                pos2(x + icon_size / 2.0, cy),
                icon_size,
                text_color,
            );
            x += icon_size + gap;
        }
        painter.galley_with_override_text_color(
            pos2(x, centered_galley_top(&galley, cy)),
            galley.clone(),
            text_color,
        );
        x += galley.size().x;
        if let Some(kbd) = kbd_galley {
            x += gap;
            let badge = Rect::from_min_size(pos2(x, cy - 9.0), vec2(kbd.size().x + 10.0, 18.0));
            let on_color = matches!(self.tone, Tone::Primary | Tone::Danger);
            paint_keycap(painter, badge, self.kbd.unwrap_or(""), on_color, enabled);
        }

        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, self.label));
        response
    }
}

/// Bouton carré ne contenant qu'une icône.
pub fn icon_button(ui: &mut Ui, icon: Icon, tooltip: &str) -> Response {
    icon_button_ex(ui, icon, tooltip, true, 36.0, None)
}

pub fn icon_button_ex(
    ui: &mut Ui,
    icon: Icon,
    tooltip: &str,
    enabled: bool,
    side: f32,
    color: Option<Color32>,
) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), sense);

    let hovered = enabled && response.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("hover"), hovered, 0.12);

    let base = color.unwrap_or(theme::TEXT_DIM);
    let icon_color = if enabled {
        base.lerp_to_gamma(theme::TEXT, t)
    } else {
        theme::TEXT_FAINT
    };

    let painter = ui.painter();
    painter.rect_filled(
        rect,
        theme::R_SM,
        Color32::TRANSPARENT.lerp_to_gamma(theme::HOVER, t),
    );
    icons::paint(painter, icon, rect.center(), 16.0, icon_color);
    if response.has_focus() {
        focus_ring(painter, rect, theme::R_SM);
    }

    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, tooltip));
    response.on_hover_text(tooltip)
}

// ── Pastilles ───────────────────────────────────────────────────────────────

/// Étiquette neutre ; seule la petite pastille porte la couleur de la catégorie.
pub fn chip(ui: &mut Ui, text: &str, color: Color32) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), theme::small(), theme::TEXT_DIM);
    let size = vec2(8.0 + 8.0 + 8.0 + galley.size().x + 8.0, 24.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());

    let painter = ui.painter();
    painter.rect_filled(rect, theme::R_XS, theme::TILE);
    painter.rect_stroke(rect, theme::R_XS, Stroke::new(1.0_f32, theme::BORDER));
    painter.circle_filled(pos2(rect.left() + 12.0, rect.center().y), 4.0, color);
    painter.galley(
        pos2(
            rect.left() + 24.0,
            centered_galley_top(&galley, rect.center().y),
        ),
        galley,
        theme::TEXT_DIM,
    );
    response
}

/// État sous forme de texte discret précédé d'un point. Dessiné d'un seul tenant pour
/// que les rangées `horizontal_wrapped` puissent le renvoyer à la ligne.
pub fn status_pill(ui: &mut Ui, text: &str, color: Color32) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), theme::small(), theme::TEXT_DIM);
    let size = vec2(8.0 + 8.0 + galley.size().x, 24.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());

    let painter = ui.painter();
    painter.circle_filled(pos2(rect.left() + 4.0, rect.center().y), 4.0, color);
    painter.galley(
        pos2(
            rect.left() + 16.0,
            centered_galley_top(&galley, rect.center().y),
        ),
        galley,
        theme::TEXT_DIM,
    );
    response
}

pub fn dot(ui: &mut Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 4.0, color);
}

/// Compteur discret « ● 12 déplacés » (dessiné à la main : l'ordre reste correct
/// même dans une disposition de droite à gauche). Le libellé est toujours disponible
/// en infobulle, même quand la place manque pour l'afficher.
pub fn counter(ui: &mut Ui, color: Color32, value: usize, label: &str, show_label: bool) {
    let number = ui
        .painter()
        .layout_no_wrap(value.to_string(), theme::body_strong(), theme::TEXT);
    let text = show_label.then(|| {
        ui.painter()
            .layout_no_wrap(label.to_owned(), theme::small(), theme::TEXT_DIM)
    });

    let gap = 8.0;
    let mut width = 8.0 + gap + number.size().x;
    if let Some(text) = &text {
        width += 4.0 + text.size().x;
    }
    let (rect, response) = ui.allocate_exact_size(vec2(width, 24.0), Sense::hover());

    let painter = ui.painter();
    let cy = rect.center().y;
    painter.circle_filled(pos2(rect.left() + 4.0, cy), 4.0, color);
    let mut x = rect.left() + 8.0 + gap;
    painter.galley(
        pos2(x, centered_galley_top(&number, cy)),
        number.clone(),
        theme::TEXT,
    );
    x += number.size().x + 4.0;
    if let Some(text) = text {
        painter.galley(
            pos2(x, centered_galley_top(&text, cy)),
            text,
            theme::TEXT_DIM,
        );
    }
    response.on_hover_text(label);
}

/// Anneau de focus clavier, de la couleur du texte (comme dans rustyfiles).
pub fn focus_ring(painter: &egui::Painter, rect: Rect, radius: f32) {
    painter.rect_stroke(
        rect.expand(2.0),
        radius + 2.0,
        Stroke::new(2.0_f32, theme::TEXT),
    );
}

/// Touche de clavier : même dessin pour les numéros de dossier, les raccourcis des
/// boutons et le bandeau d'aide. `on_color` : posée sur un bouton plein.
pub fn paint_keycap(
    painter: &egui::Painter,
    rect: Rect,
    text: &str,
    on_color: bool,
    enabled: bool,
) {
    let (fill, border, color) = if on_color && enabled {
        (
            Color32::from_black_alpha(36),
            Color32::from_black_alpha(48),
            Color32::from_rgba_unmultiplied(0x0A, 0x14, 0x1A, 200),
        )
    } else {
        (
            theme::white(18),
            theme::white(26),
            if enabled {
                theme::TEXT_DIM
            } else {
                theme::TEXT_FAINT
            },
        )
    };
    painter.rect_filled(rect, theme::R_XS, fill);
    painter.rect_stroke(rect, theme::R_XS, Stroke::new(1.0_f32, border));
    let galley = painter.layout_no_wrap(text.to_owned(), theme::small(), color);
    painter.galley(
        pos2(
            rect.center().x - galley.size().x / 2.0,
            centered_galley_top(&galley, rect.center().y),
        ),
        galley,
        color,
    );
}

/// « [Espace] lecture » : une touche et son libellé, dessinés d'un seul tenant.
pub fn key_hint(ui: &mut Ui, key: &str, label: &str) -> Response {
    let key_galley = ui
        .painter()
        .layout_no_wrap(key.to_owned(), theme::small(), theme::TEXT_DIM);
    let label_galley =
        ui.painter()
            .layout_no_wrap(label.to_owned(), theme::small(), theme::TEXT_FAINT);
    let key_width = (key_galley.size().x + 12.0).max(24.0);
    let size = vec2(key_width + 8.0 + label_galley.size().x, 24.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());

    let painter = ui.painter();
    let cap = Rect::from_min_size(
        pos2(rect.left(), rect.center().y - 10.0),
        vec2(key_width, 20.0),
    );
    paint_keycap(painter, cap, key, false, true);
    painter.galley(
        pos2(
            cap.right() + 8.0,
            centered_galley_top(&label_galley, rect.center().y),
        ),
        label_galley,
        theme::TEXT_FAINT,
    );
    response
}

// ── Contrôles ───────────────────────────────────────────────────────────────

/// Contrôle segmenté : renvoie la nouvelle valeur si l'utilisateur en choisit une autre.
pub fn segmented<T: Copy + PartialEq>(ui: &mut Ui, options: &[(&str, T)], current: T) -> Option<T> {
    let height = 36.0;
    let (outer, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    ui.painter().rect_filled(outer, theme::R_SM, theme::INSET);
    ui.painter()
        .rect_stroke(outer, theme::R_SM, Stroke::new(1.0_f32, theme::BORDER));

    let inner = outer.shrink(4.0);
    let count = options.len().max(1) as f32;
    let segment_width = inner.width() / count;
    let mut chosen = None;

    for (index, (label, value)) in options.iter().enumerate() {
        let rect = Rect::from_min_size(
            pos2(inner.left() + segment_width * index as f32, inner.top()),
            vec2(segment_width, inner.height()),
        );
        let response = ui.interact(rect, ui.id().with(("segment", index)), Sense::click());
        let selected = *value == current;
        if response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        let painter = ui.painter();
        if response.has_focus() {
            focus_ring(painter, rect, theme::R_XS);
        }
        if selected {
            // Segment actif : « carte » légèrement surélevée (rustyfiles, prompt.rs).
            painter.add(theme::shadow_sm().as_shape(rect, theme::R_XS));
            painter.rect_filled(rect, theme::R_XS, theme::CARD);
        } else if response.hovered() {
            painter.rect_filled(rect, theme::R_XS, theme::HOVER);
        }
        let galley = painter.layout(
            (*label).to_owned(),
            if selected {
                theme::body_strong()
            } else {
                theme::body()
            },
            if selected {
                theme::TEXT
            } else {
                theme::TEXT_DIM
            },
            (rect.width() - 8.0).max(10.0),
        );
        painter.galley(
            pos2(
                rect.center().x - galley.size().x / 2.0,
                centered_galley_top(&galley, rect.center().y),
            ),
            galley,
            theme::TEXT,
        );

        if response.clicked() && !selected {
            chosen = Some(*value);
        }
    }

    chosen
}

/// Interrupteur Fluent : contour et pastille claire éteint, accent plein et
/// pastille sombre allumé. À l'appelant d'appliquer le changement quand `clicked()`.
pub fn switch(ui: &mut Ui, on: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(40.0, 20.0), Sense::click());
    let hovered = response.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let t = ui.ctx().animate_bool_with_time(response.id, on, 0.12);
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("hover"), hovered, 0.12);

    let painter = ui.painter();
    let track = rect.shrink(0.5);
    painter.rect_filled(
        track,
        theme::R_PILL,
        Color32::TRANSPARENT.lerp_to_gamma(theme::ACCENT, t),
    );
    painter.rect_stroke(
        track,
        theme::R_PILL,
        Stroke::new(1.0_f32, theme::white(138).lerp_to_gamma(theme::ACCENT, t)),
    );
    let radius = egui::lerp(5.0..=6.5, t) + hover_t * 1.0;
    let knob_x = egui::lerp((rect.left() + 10.0)..=(rect.right() - 10.0), t);
    painter.circle_filled(
        pos2(knob_x, rect.center().y),
        radius,
        Color32::from_rgb(0xCF, 0xCF, 0xCF).lerp_to_gamma(theme::ACCENT_TEXT, t),
    );
    if response.has_focus() {
        focus_ring(painter, rect, 10.0);
    }
    response
}

pub struct SliderOut {
    pub value: f32,
    pub changed: bool,
    pub released: bool,
}

/// Curseur fin (valeur de 0 à 1) : lecture, volume.
pub fn slider(ui: &mut Ui, width: f32, value: f32, id: impl Hash) -> SliderOut {
    let (rect, response) =
        ui.allocate_exact_size(vec2(width.max(40.0), 24.0), Sense::click_and_drag());
    let id = ui.id().with(id);
    let hover_t =
        ui.ctx()
            .animate_bool_with_time(id, response.hovered() || response.dragged(), 0.12);

    let track = Rect::from_center_size(rect.center(), vec2((rect.width() - 18.0).max(1.0), 4.0));
    let mut out = SliderOut {
        value: value.clamp(0.0, 1.0),
        changed: false,
        released: false,
    };

    if response.hovered() || response.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if response.dragged() || response.clicked() || response.drag_started() {
        if let Some(pointer) = response.interact_pointer_pos() {
            out.value = ((pointer.x - track.left()) / track.width()).clamp(0.0, 1.0);
            out.changed = true;
        }
    }
    out.released = response.drag_stopped() || response.clicked();

    let painter = ui.painter();
    // Rail clair à 46 %, remplissage d'accent, poignée « Windows 11 » : disque
    // sombre cerclé portant un point d'accent qui grossit au survol.
    painter.rect_filled(track, 2.0, theme::BORDER_STRONG);
    let filled = Rect::from_min_max(
        track.min,
        pos2(track.left() + track.width() * out.value, track.bottom()),
    );
    painter.rect_filled(filled, 2.0, theme::ACCENT);
    let thumb = pos2(filled.right(), track.center().y);
    painter.circle_filled(thumb, 9.0, Color32::from_rgb(0x45, 0x45, 0x45));
    painter.circle_stroke(thumb, 9.0, Stroke::new(1.0_f32, theme::white(20)));
    painter.circle_filled(thumb, egui::lerp(5.5..=6.5, hover_t), theme::ACCENT);

    out
}

/// Barre de progression fine sur `width` pixels.
pub fn progress_bar(ui: &mut Ui, width: f32, fraction: f32, color: Color32) {
    let height = 6.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width.max(8.0), height), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, height / 2.0, theme::white(31));
    let filled =
        (rect.width() * fraction.clamp(0.0, 1.0)).max(if fraction > 0.0 { height } else { 0.0 });
    if filled > 0.0 {
        let area = Rect::from_min_size(rect.min, vec2(filled, height));
        painter.rect_filled(area, height / 2.0, color);
    }
}

// ── Utilitaires ─────────────────────────────────────────────────────────────

pub fn truncate(text: &str, max_chars: usize) -> String {
    let mut result: String = text.chars().take(max_chars).collect();
    if text.chars().count() > max_chars {
        result.push('…');
    }
    result
}

pub fn format_time(seconds: f64) -> String {
    let total = seconds.max(0.0) as u64;
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let secs = total % 60;

    if hours > 0 {
        format!("{hours}:{minutes:02}:{secs:02}")
    } else {
        format!("{minutes}:{secs:02}")
    }
}

pub fn file_name(path: &std::path::Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| path.display().to_string())
}

/// « 1 fichier », « 3 fichiers » (0 reste au singulier en français).
pub fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n <= 1 { one } else { many })
}

/// Bordure en pointillés autour d'un rectangle aux coins arrondis (zone de dépôt).
pub fn dashed_rounded_rect(painter: &egui::Painter, rect: Rect, radius: f32, stroke: Stroke) {
    let r = radius.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let mut points = Vec::new();
    let mut corner = |center: egui::Pos2, from: f32| {
        for step in 0..=6 {
            let angle = (from + 90.0 * step as f32 / 6.0).to_radians();
            points.push(center + vec2(angle.cos(), angle.sin()) * r);
        }
    };
    corner(pos2(rect.right() - r, rect.top() + r), -90.0);
    corner(pos2(rect.right() - r, rect.bottom() - r), 0.0);
    corner(pos2(rect.left() + r, rect.bottom() - r), 90.0);
    corner(pos2(rect.left() + r, rect.top() + r), 180.0);
    points.push(points[0]);
    painter.extend(egui::Shape::dashed_line(&points, stroke, 6.0, 5.0));
}

/// Texte sur une ligne, tronqué par « … » à `max_width` (pour les éléments dessinés à la main).
pub fn truncated_galley(
    painter: &egui::Painter,
    text: &str,
    font: egui::FontId,
    color: Color32,
    max_width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(max_width.max(8.0));
    painter.layout_job(job)
}

/// Libellé tronqué avec « … » selon la largeur réellement disponible.
pub fn ellipsis_label(
    ui: &mut Ui,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
) -> Response {
    ui.add(egui::Label::new(RichText::new(text.into()).font(font).color(color)).truncate())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centered_galley_top_puts_the_ink_on_the_requested_center() {
        let ctx = egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| {
            let galley = ctx.fonts(|fonts| {
                fonts.layout_no_wrap("Ajouter".to_owned(), theme::body(), theme::TEXT)
            });
            let ink_center = galley.rows[0].visuals.mesh_bounds.center().y;
            let top = centered_galley_top(&galley, 100.0);
            assert!(
                (top + ink_center - 100.0).abs() < 0.01,
                "l'encre doit être centrée sur y = 100"
            );
        });
    }
}
