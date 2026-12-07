use eframe::egui;

use crate::contract::{AppView, DialogKind, Screen, UiAction};
use crate::i18n::Language;

pub mod card;
pub mod dialogs;
pub mod icons;
pub mod layout;
pub mod player;
pub mod sorter;
pub mod summary;
pub mod theme;
pub mod toasts;
pub mod welcome;
pub mod widgets;

/// Sélecteur de langue `FR | EN | ES`, partagé par l'accueil et le tri.
pub fn language_selector(ui: &mut egui::Ui, current: Language, action: &mut Option<UiAction>) {
    let mut chosen = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for lang in Language::ALL {
            let selected = lang == current;
            let button = if selected {
                widgets::Btn::secondary(lang.code())
            } else {
                widgets::Btn::ghost(lang.code())
            };
            let response = button.min_width(34.0).show(ui);
            if response.clicked() && !selected {
                chosen = Some(lang);
            }
            response.on_hover_text(lang.label());
        }
    });
    if let Some(lang) = chosen {
        *action = Some(UiAction::SetLanguage(lang));
    }
}

#[cfg(test)]
mod tests;

pub fn draw_root(ui: &mut egui::Ui, view: &AppView) -> Option<UiAction> {
    // Une modale ouverte désactive les interactions de l'écran situé dessous.
    let modal = view.dialog != DialogKind::None;
    let mut action = None;

    ui.add_enabled_ui(!modal, |ui| {
        action = match view.screen {
            Screen::Welcome => welcome::draw(ui, view),
            Screen::Sorting => sorter::draw(ui, view),
            Screen::Summary => summary::draw(ui, view),
        };
    });

    if let Some(dialog_action) = dialogs::draw(ui, view) {
        action = Some(dialog_action);
    }

    action
}
