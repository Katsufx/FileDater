//! Icônes vectorielles dessinées au pinceau : aucune dépendance aux polices
//! (pas de pictogrammes manquants selon la machine).

use eframe::egui::{self, pos2, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

/// Demi-largeur de la croix interne de `FolderPlus`, en fraction du rayon.
const FOLDER_PLUS_ARM: f32 = 0.25;
/// Ordonnée du centre de la croix de `FolderPlus` dans le corps du dossier.
const FOLDER_PLUS_Y: f32 = 0.28;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Folder,
    FolderPlus,
    Plus,
    Play,
    Pause,
    Stop,
    Back,
    ChevronLeft,
    ChevronRight,
    Trash,
    Undo,
    Check,
    Info,
    Close,
    Note,
    Film,
    File,
    Image,
    Volume,
    Star,
    Download,
    Heart,
}

/// Dessine `icon` centré sur `center`, dans un carré de côté `size`.
pub fn paint(painter: &Painter, icon: Icon, center: Pos2, size: f32, color: Color32) {
    let r = size / 2.0;
    // Un seul trait (1,5) pour les icônes d'interface de 16 à 20 px ; les grands
    // pictogrammes décoratifs s'épaississent un peu.
    let w = if size <= 20.0 {
        1.5
    } else {
        (size / 14.0).clamp(1.5, 2.4)
    };
    let stroke = Stroke::new(w, color);
    let p = |x: f32, y: f32| pos2(center.x + x * r, center.y + y * r);

    let line = |points: Vec<Pos2>| {
        painter.add(Shape::line(points, stroke));
    };
    let closed = |points: Vec<Pos2>| {
        painter.add(Shape::closed_line(points, stroke));
    };
    let segment = |a: Pos2, b: Pos2| {
        painter.line_segment([a, b], stroke);
    };
    let arc = |cx: f32, cy: f32, radius: f32, from: f32, to: f32| -> Vec<Pos2> {
        (0..=14)
            .map(|step| {
                let t = step as f32 / 14.0;
                let angle = (from + (to - from) * t).to_radians();
                p(cx + radius * angle.cos(), cy + radius * angle.sin())
            })
            .collect()
    };

    match icon {
        Icon::Folder => closed(vec![
            p(-1.0, 0.8),
            p(-1.0, -0.7),
            p(-0.3, -0.7),
            p(0.05, -0.35),
            p(1.0, -0.35),
            p(1.0, 0.8),
        ]),
        Icon::FolderPlus => {
            closed(vec![
                p(-1.0, 0.8),
                p(-1.0, -0.7),
                p(-0.3, -0.7),
                p(0.05, -0.35),
                p(1.0, -0.35),
                p(1.0, 0.8),
            ]);
            segment(
                p(-FOLDER_PLUS_ARM, FOLDER_PLUS_Y),
                p(FOLDER_PLUS_ARM, FOLDER_PLUS_Y),
            );
            segment(
                p(0.0, FOLDER_PLUS_Y - FOLDER_PLUS_ARM),
                p(0.0, FOLDER_PLUS_Y + FOLDER_PLUS_ARM),
            );
        }
        Icon::Plus => {
            segment(p(-0.75, 0.0), p(0.75, 0.0));
            segment(p(0.0, -0.75), p(0.0, 0.75));
        }
        Icon::Play => {
            painter.add(Shape::convex_polygon(
                vec![p(-0.45, -0.8), p(-0.45, 0.8), p(0.85, 0.0)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Pause => {
            for x in [-0.55, 0.15] {
                painter.rect_filled(
                    Rect::from_min_max(p(x, -0.75), p(x + 0.4, 0.75)),
                    1.5,
                    color,
                );
            }
        }
        Icon::Stop => {
            painter.rect_filled(Rect::from_min_max(p(-0.6, -0.6), p(0.6, 0.6)), 2.0, color);
        }
        Icon::Back => {
            segment(p(0.85, 0.0), p(-0.8, 0.0));
            line(vec![p(-0.1, -0.7), p(-0.8, 0.0), p(-0.1, 0.7)]);
        }
        Icon::ChevronLeft => line(vec![p(0.35, -0.8), p(-0.35, 0.0), p(0.35, 0.8)]),
        Icon::ChevronRight => line(vec![p(-0.35, -0.8), p(0.35, 0.0), p(-0.35, 0.8)]),
        Icon::Trash => {
            segment(p(-0.85, -0.5), p(0.85, -0.5));
            line(vec![
                p(-0.3, -0.5),
                p(-0.3, -0.9),
                p(0.3, -0.9),
                p(0.3, -0.5),
            ]);
            line(vec![
                p(-0.65, -0.25),
                p(-0.55, 0.9),
                p(0.55, 0.9),
                p(0.65, -0.25),
            ]);
            segment(p(-0.2, 0.0), p(-0.2, 0.6));
            segment(p(0.2, 0.0), p(0.2, 0.6));
        }
        Icon::Undo => {
            line(arc(0.05, 0.15, 0.75, -150.0, 90.0));
            let start = p(
                0.05 + 0.75 * (-150f32).to_radians().cos(),
                0.15 + 0.75 * (-150f32).to_radians().sin(),
            );
            line(vec![
                start + Vec2::new(0.0, -0.5 * r),
                start,
                start + Vec2::new(0.5 * r, 0.0),
            ]);
        }
        Icon::Check => line(vec![p(-0.75, 0.05), p(-0.25, 0.55), p(0.8, -0.55)]),
        Icon::Info => {
            painter.circle_stroke(center, r * 0.95, stroke);
            painter.circle_filled(p(0.0, -0.42), (w * 0.62).max(1.2), color);
            segment(p(0.0, -0.05), p(0.0, 0.55));
        }
        Icon::Close => {
            segment(p(-0.65, -0.65), p(0.65, 0.65));
            segment(p(0.65, -0.65), p(-0.65, 0.65));
        }
        Icon::Note => {
            painter.circle_filled(p(-0.4, 0.55), r * 0.34, color);
            segment(p(-0.08, 0.55), p(-0.08, -0.8));
            line(vec![p(-0.08, -0.8), p(0.75, -0.5), p(0.75, -0.1)]);
        }
        Icon::Film => {
            painter.rect_stroke(
                Rect::from_min_max(p(-0.95, -0.7), p(0.95, 0.7)),
                3.0,
                stroke,
            );
            painter.add(Shape::convex_polygon(
                vec![p(-0.2, -0.3), p(-0.2, 0.3), p(0.35, 0.0)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::File => {
            closed(vec![
                p(-0.6, -0.9),
                p(0.15, -0.9),
                p(0.7, -0.35),
                p(0.7, 0.9),
                p(-0.6, 0.9),
            ]);
            line(vec![p(0.15, -0.9), p(0.15, -0.35), p(0.7, -0.35)]);
            segment(p(-0.3, 0.15), p(0.4, 0.15));
            segment(p(-0.3, 0.5), p(0.4, 0.5));
        }
        Icon::Image => {
            painter.rect_stroke(
                Rect::from_min_max(p(-0.95, -0.75), p(0.95, 0.75)),
                3.0,
                stroke,
            );
            line(vec![
                p(-0.9, 0.5),
                p(-0.3, -0.1),
                p(0.1, 0.35),
                p(0.4, 0.05),
                p(0.9, 0.5),
            ]);
            painter.circle_filled(p(0.5, -0.38), r * 0.15, color);
        }
        Icon::Volume => {
            closed(vec![
                p(-0.95, -0.3),
                p(-0.55, -0.3),
                p(-0.1, -0.75),
                p(-0.1, 0.75),
                p(-0.55, 0.3),
                p(-0.95, 0.3),
            ]);
            line(arc(-0.1, 0.0, 0.5, -50.0, 50.0));
            line(arc(-0.1, 0.0, 0.92, -50.0, 50.0));
        }
        Icon::Star => closed(star_points(&p, 0.95, 0.4)),
        Icon::Heart => {
            painter.circle_filled(p(-0.45, -0.3), r * 0.52, color);
            painter.circle_filled(p(0.45, -0.3), r * 0.52, color);
            painter.add(Shape::convex_polygon(
                vec![p(-0.93, -0.12), p(0.93, -0.12), p(0.0, 0.92)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Download => {
            segment(p(0.0, -0.85), p(0.0, 0.35));
            line(vec![p(-0.5, -0.15), p(0.0, 0.4), p(0.5, -0.15)]);
            line(vec![
                p(-0.85, 0.3),
                p(-0.85, 0.85),
                p(0.85, 0.85),
                p(0.85, 0.3),
            ]);
        }
    }
}

fn star_points(p: &impl Fn(f32, f32) -> Pos2, outer: f32, inner: f32) -> Vec<Pos2> {
    (0..10)
        .map(|index| {
            let radius = if index % 2 == 0 { outer } else { inner };
            let angle = (-90.0 + index as f32 * 36.0).to_radians();
            p(radius * angle.cos(), radius * angle.sin())
        })
        .collect()
}

/// Réserve un carré de `size` et y dessine l'icône (pour un usage inline).
pub fn show(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    paint(ui.painter(), icon, rect.center(), size, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_plus_mark_stays_inside_the_folder() {
        assert!(
            FOLDER_PLUS_ARM <= 0.25,
            "la croix de FolderPlus est trop large"
        );
        assert!(
            FOLDER_PLUS_Y - FOLDER_PLUS_ARM > -0.35,
            "la croix dépasse sous le haut du dossier"
        );
        assert!(
            FOLDER_PLUS_Y + FOLDER_PLUS_ARM < 0.8,
            "la croix dépasse sous le bas du dossier"
        );
    }
}
