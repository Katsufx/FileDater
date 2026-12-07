//! Design tokens et configuration du style egui.
//!
//! Apparence reprise de rustyfiles : surfaces Fluent (Windows 11, thème sombre),
//! calques translucides très discrets, bordures à 8 % de blanc, rayons de 8 / 6 / 4 px,
//! texte hiérarchisé par l'opacité, accent bleu Windows et icônes colorées par type.
//! Les valeurs viennent de `theme.rs` de rustyfiles (`Palette::dark`, `RADIUS`,
//! `RADIUS_SM`, `kind_color`) ; les fonds translucides y reposent sur Mica, ici ils
//! sont pré-mélangés sur le fond de la fenêtre (matériau « Solid » de rustyfiles).

use std::path::PathBuf;

use eframe::egui::{
    self, epaint::Shadow, style::ScrollStyle, Color32, FontFamily, FontId, Painter, Rect, Rounding,
    Stroke, Vec2,
};

// ── Surfaces ────────────────────────────────────────────────────────────────
/// Fond de la fenêtre et des barres (`window_bg` « Solid » : #202020).
pub const BG: Color32 = Color32::from_rgb(0x20, 0x20, 0x20);
/// Volet de contenu, un cran plus sombre que le châssis (≈ #1B1B1B comme l'Explorateur).
pub const CONTENT: Color32 = Color32::from_rgb(0x1B, 0x1B, 0x1B);
/// Cartes posées sur le contenu (`tile_bg` : blanc à 5,1 %).
pub const SURFACE: Color32 = Color32::from_rgb(0x2B, 0x2B, 0x2B);
/// Lignes et tuiles survolées ou imbriquées (`tile_hover` : blanc à 8,4 %).
pub const SURFACE_HI: Color32 = Color32::from_rgb(0x33, 0x33, 0x33);
/// Champs, listes et rails (`content_bg`).
pub const INSET: Color32 = Color32::from_rgb(0x1B, 0x1B, 0x1B);
/// Menus, fenêtres et bulles (`card_bg` : #2C2C2C, opaque).
pub const CARD: Color32 = Color32::from_rgb(0x2C, 0x2C, 0x2C);
pub const BLACK: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);

/// Blanc d'opacité `a` / 255. egui mélange les couleurs dans l'espace gamma : il faut
/// donc des valeurs prémultipliées (a, a, a, a). `Color32::from_white_alpha` convertit
/// l'alpha dans l'espace linéaire et donne un blanc bien trop fort.
pub const fn white(a: u8) -> Color32 {
    Color32::from_rgba_premultiplied(a, a, a, a)
}

// ── Calques translucides (blanc sur la surface située dessous) ──────────────
/// `hover` : blanc à 6 %.
pub const HOVER: Color32 = Color32::from_rgba_premultiplied(15, 15, 15, 15);
/// `pressed` : blanc à 10 %.
pub const PRESSED: Color32 = Color32::from_rgba_premultiplied(26, 26, 26, 26);
/// `tile_bg` : blanc à 5,1 %.
pub const TILE: Color32 = Color32::from_rgba_premultiplied(13, 13, 13, 13);
/// `tile_hover` : blanc à 8,4 %.
pub const TILE_HOVER: Color32 = Color32::from_rgba_premultiplied(21, 21, 21, 21);

// ── Traits ──────────────────────────────────────────────────────────────────
/// `border` : blanc à 8 %.
pub const BORDER: Color32 = Color32::from_rgba_premultiplied(20, 20, 20, 20);
/// Bordure d'un champ survolé (`text_tertiary`, blanc à 46 %).
pub const BORDER_STRONG: Color32 = Color32::from_rgba_premultiplied(117, 117, 117, 117);

// ── Texte (blanc à 94 / 70 / 46 % sur le fond) ──────────────────────────────
pub const TEXT: Color32 = Color32::from_rgb(0xF2, 0xF2, 0xF2);
pub const TEXT_DIM: Color32 = Color32::from_rgb(0xBD, 0xBD, 0xBD);
pub const TEXT_FAINT: Color32 = Color32::from_rgb(0x8A, 0x8A, 0x8A);

// ── Accent (Windows 11, `Palette::dark` : #60CDFF) ──────────────────────────
pub const ACCENT: Color32 = Color32::from_rgb(0x60, 0xCD, 0xFF);
/// L'accent à 90 % d'opacité sur le fond (survol d'un bouton principal).
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x5A, 0xBC, 0xE9);
/// L'accent à 80 % d'opacité sur le fond (bouton pressé).
pub const ACCENT_PRESS: Color32 = Color32::from_rgb(0x53, 0xAA, 0xD2);
/// Texte posé sur l'accent : noir à 90 % (`accent_text`).
pub const ACCENT_TEXT: Color32 = Color32::from_rgb(0x0A, 0x14, 0x1A);
/// Le rouge Fluent à 90 % / 80 % d'opacité (survol, appui).
pub const DANGER_HOVER: Color32 = Color32::from_rgb(0xE9, 0x8D, 0x97);
pub const DANGER_PRESS: Color32 = Color32::from_rgb(0xD2, 0x81, 0x8A);
// Couleurs d'état de Fluent (thème sombre) ; le rouge est celui de rustyfiles.
pub const SUCCESS: Color32 = Color32::from_rgb(0x6C, 0xCB, 0x5F);
pub const WARN: Color32 = Color32::from_rgb(0xFC, 0xE1, 0x00);
pub const DANGER: Color32 = Color32::from_rgb(0xFF, 0x99, 0xA4);

// ── Couleurs par type de fichier (`kind_color` de rustyfiles) ───────────────
pub const KIND_IMAGE: Color32 = Color32::from_rgb(0xAF, 0x52, 0xDE);
pub const KIND_VIDEO: Color32 = Color32::from_rgb(0xFF, 0x37, 0x5F);
pub const KIND_AUDIO: Color32 = Color32::from_rgb(0xFF, 0x9F, 0x0A);
pub const KIND_TEXT: Color32 = Color32::from_rgb(0x8E, 0x8E, 0x93);

// ── Fonds uniformes (rustyfiles n'utilise aucun dégradé) ────────────────────
// Les anciennes fonctions de dégradé gardent leur nom pour ne rien casser,
// mais peignent désormais des aplats.

/// Fond de fenêtre : aplat uni.
pub fn paint_background(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, Rounding::ZERO, BG);
}

/// Pastille d'accent (logo) : aplat de l'accent.
pub fn paint_gradient(
    painter: &Painter,
    rect: Rect,
    _angle_deg: f32,
    rounding: impl Into<Rounding>,
) {
    painter.rect_filled(rect, rounding, ACCENT);
}

/// Fond d'un emplacement vide (aperçu sans image) : aplat de carte.
pub fn paint_radial(painter: &Painter, rect: Rect, rounding: impl Into<Rounding>) {
    painter.rect_filled(rect, rounding, SURFACE);
}

// ── Espacements (grille de 4 px) ────────────────────────────────────────────
pub const XS: f32 = 4.0;
pub const SM: f32 = 8.0;
pub const MD: f32 = 12.0;
pub const LG: f32 = 16.0;
pub const XL: f32 = 24.0;
pub const XXL: f32 = 32.0;

// ── Rayons imbriqués : rayon intérieur = rayon extérieur − marge (4 au minimum) ──
/// Touches, étiquettes, et tout ce qui est posé à l'intérieur d'une carte (marge de 16).
pub const R_XS: f32 = 4.0;
/// Boutons, champs, lignes de liste, jauges.
pub const R_SM: f32 = 8.0;
pub const R_MD: f32 = 8.0;
/// Cartes, fenêtres et panneaux.
pub const R_LG: f32 = 12.0;
pub const R_PILL: f32 = 999.0;

// ── Ombres (`shadow_lg` / `shadow_sm`) ──────────────────────────────────────
pub fn shadow_lg() -> Shadow {
    Shadow {
        offset: Vec2::new(0.0, 10.0),
        blur: 20.0,
        spread: 0.0,
        color: Color32::from_black_alpha(64),
    }
}

pub fn shadow_sm() -> Shadow {
    Shadow {
        offset: Vec2::new(0.0, 1.0),
        blur: 3.0,
        spread: 0.0,
        color: Color32::from_black_alpha(56),
    }
}

/// Voile derrière une fenêtre modale : noir à 35 % (`prompt.rs` de rustyfiles).
pub const SCRIM: Color32 = Color32::from_rgba_premultiplied(0, 0, 0, 89);

/// Famille de police « semi-gras » (Segoe UI Semibold si disponible).
fn semibold_family() -> FontFamily {
    FontFamily::Name("semibold".into())
}

pub fn apply(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    let v = &mut style.visuals;
    *v = egui::Visuals::dark();

    v.panel_fill = BG;
    v.window_fill = CARD;
    v.window_stroke = Stroke::new(1.0_f32, BORDER);
    v.window_rounding = R_LG.into();
    v.menu_rounding = R_LG.into();
    v.window_shadow = shadow_lg();
    v.popup_shadow = shadow_lg();
    v.extreme_bg_color = INSET;
    v.faint_bg_color = TILE;
    v.code_bg_color = INSET;
    v.hyperlink_color = ACCENT;
    v.selection.bg_fill = ACCENT.gamma_multiply(0.35);
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    v.slider_trailing_fill = true;

    let rounding = egui::Rounding::same(R_SM);
    for (state, fill, stroke, fg) in [
        // (le fond non interactif sert aussi de cible au fondu des zones désactivées :
        // il doit rester opaque, sinon le contenu situé sous une modale disparaît)
        (&mut v.widgets.noninteractive, BG, BORDER, TEXT),
        (&mut v.widgets.inactive, HOVER, BORDER, TEXT),
        (&mut v.widgets.hovered, TILE_HOVER, BORDER_STRONG, TEXT),
        (&mut v.widgets.active, PRESSED, ACCENT, TEXT),
        (&mut v.widgets.open, TILE_HOVER, BORDER, TEXT),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::new(1.0_f32, stroke);
        state.fg_stroke = Stroke::new(1.0_f32, fg);
        state.rounding = rounding;
        state.expansion = 0.0;
    }

    style.spacing.item_spacing = Vec2::new(SM, SM);
    style.spacing.button_padding = Vec2::new(MD, 8.0);
    style.spacing.interact_size.y = 36.0;
    style.spacing.scroll = ScrollStyle::floating();
    // Les libellés ne sont pas sélectionnables par défaut : l'interface se comporte
    // comme une application et non comme une page web (le rapport l'active lui-même).
    style.interaction.selectable_labels = false;

    ctx.set_style(style);
    install_fonts(ctx);
}

/// Utilise Segoe UI (et ses symboles) et Cascadia Mono (code, rapport) quand Windows
/// les fournit, comme rustyfiles ; sinon egui garde ses polices intégrées. La famille
/// « semibold » existe toujours (repli sur la police proportionnelle), pour ne jamais
/// risquer de plantage.
fn install_fonts(ctx: &egui::Context) {
    let base = std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let dir = base.join("Fonts");

    let mut fonts = egui::FontDefinitions::default();

    if let Ok(bytes) = std::fs::read(dir.join("segoeui.ttf")) {
        fonts.font_data.insert(
            "filedater-segoe".to_owned(),
            egui::FontData::from_owned(bytes),
        );
        if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
            family.insert(0, "filedater-segoe".to_owned());
        }
    }

    if let Ok(bytes) = std::fs::read(dir.join("CascadiaMono.ttf")) {
        fonts.font_data.insert(
            "filedater-cascadia".to_owned(),
            egui::FontData::from_owned(bytes),
        );
        if let Some(family) = fonts.families.get_mut(&FontFamily::Monospace) {
            family.insert(0, "filedater-cascadia".to_owned());
        }
    }

    if let Ok(bytes) = std::fs::read(dir.join("seguisym.ttf")) {
        fonts.font_data.insert(
            "filedater-symbols".to_owned(),
            egui::FontData::from_owned(bytes),
        );
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            if let Some(family) = fonts.families.get_mut(&family) {
                family.push("filedater-symbols".to_owned());
            }
        }
    }

    let mut semibold = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    if let Ok(bytes) = std::fs::read(dir.join("seguisb.ttf")) {
        fonts.font_data.insert(
            "filedater-semibold".to_owned(),
            egui::FontData::from_owned(bytes),
        );
        semibold.insert(0, "filedater-semibold".to_owned());
    }
    fonts.families.insert(semibold_family(), semibold);

    ctx.set_fonts(fonts);
}

// ── Typographie : 12 / 14 / 16 / 20 / 28 (poids 400 et 600) ─────────────────
pub fn semibold(size: f32) -> FontId {
    FontId::new(size, semibold_family())
}

/// Titre de page et chiffres de synthèse.
pub fn display() -> FontId {
    semibold(28.0)
}

/// Titre de fenêtre et nom du fichier courant.
pub fn title() -> FontId {
    semibold(20.0)
}

/// Titres de section et compteur de progression.
pub fn heading() -> FontId {
    semibold(16.0)
}

pub fn body() -> FontId {
    FontId::proportional(14.0)
}

pub fn body_strong() -> FontId {
    semibold(14.0)
}

/// Méta, légendes, compteurs.
pub fn small() -> FontId {
    FontId::proportional(12.0)
}

pub fn tiny() -> FontId {
    FontId::proportional(12.0)
}

pub fn mono() -> FontId {
    FontId::monospace(12.0)
}
