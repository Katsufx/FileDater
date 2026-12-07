//! Mise en page adaptative : la forme de l'écran est choisie d'après la largeur
//! ET le rapport largeur/hauteur de la fenêtre (paysage, carré, portrait).

use eframe::egui::Rect;

/// Nombre de dossiers affichés par page (touches 1–9).
pub const PAGE_SIZE: usize = 9;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    /// Grande fenêtre en paysage : aperçu + panneau latéral large.
    Wide,
    /// Fenêtre moyenne : aperçu + panneau latéral étroit.
    Medium,
    /// Fenêtre étroite ou en portrait : tout est empilé verticalement.
    Stacked,
}

#[derive(Clone, Copy, Debug)]
pub struct Metrics {
    pub form: Form,
    pub width: f32,
    /// Marge extérieure du contenu.
    pub gutter: f32,
    /// Fenêtre basse : on resserre les espacements.
    pub short: bool,
}

impl Metrics {
    pub fn of(rect: Rect) -> Self {
        Self::from_size(rect.width(), rect.height())
    }

    pub fn from_size(width: f32, height: f32) -> Self {
        let ratio = width / height.max(1.0);
        let form = if width < 720.0 || ratio < 0.95 {
            Form::Stacked
        } else if width < 1080.0 {
            Form::Medium
        } else {
            Form::Wide
        };

        let gutter = if width < 560.0 {
            12.0
        } else if width < 900.0 {
            16.0
        } else {
            24.0
        };

        Self {
            form,
            width,
            gutter,
            short: height < 560.0,
        }
    }

    pub fn narrow(&self) -> bool {
        self.width < 560.0
    }

    pub fn sidebar_width(&self) -> f32 {
        match self.form {
            Form::Wide => (self.width * 0.30).clamp(340.0, 420.0),
            Form::Medium => (self.width * 0.34).clamp(270.0, 340.0),
            Form::Stacked => 0.0,
        }
    }

    /// Hauteur de l'aperçu quand tout est empilé.
    pub fn stacked_card_height(&self, available: f32) -> f32 {
        (available * 0.55)
            .clamp(230.0, 560.0)
            .min(available - 140.0)
            .max(200.0)
    }
}

pub fn page_slice<T>(items: &[T], page: usize) -> &[T] {
    let start = (page * PAGE_SIZE).min(items.len());
    let end = (start + PAGE_SIZE).min(items.len());
    &items[start..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn form_follows_width_and_ratio() {
        assert_eq!(Metrics::from_size(1280.0, 820.0).form, Form::Wide);
        assert_eq!(Metrics::from_size(960.0, 700.0).form, Form::Medium);
        assert_eq!(Metrics::from_size(700.0, 700.0).form, Form::Stacked);
        // Portrait : même large, on empile.
        assert_eq!(Metrics::from_size(900.0, 1200.0).form, Form::Stacked);
        assert_eq!(Metrics::from_size(480.0, 800.0).form, Form::Stacked);
    }

    #[test]
    fn pages_hold_nine_folders() {
        let items: Vec<usize> = (0..20).collect();
        assert_eq!(page_slice(&items, 0).len(), 9);
        assert_eq!(page_slice(&items, 2).len(), 2);
        assert!(page_slice(&items, 5).is_empty());
    }
}
