//! Messages d'état : pastille flottante discrète au-dessus de la barre d'actions.

use eframe::egui::{self, vec2, Align2, Frame, Id, Margin, Order, RichText, Stroke};

use crate::contract::AppView;

use super::{theme, widgets};

pub fn show(ctx: &egui::Context, view: &AppView, bottom_offset: f32) {
    if view.status.is_empty() {
        return;
    }

    let color = if view.status_error {
        theme::DANGER
    } else {
        theme::SUCCESS
    };
    let max_width = (ctx.screen_rect().width() - 32.0).clamp(160.0, 560.0);

    egui::Area::new(Id::new("filedater-toast"))
        .order(Order::Foreground)
        .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -bottom_offset))
        .interactable(false)
        .show(ctx, |ui| {
            ui.set_max_width(max_width);
            Frame::none()
                .fill(theme::CARD)
                .stroke(Stroke::new(1.0_f32, theme::BORDER))
                .rounding(theme::R_MD)
                .inner_margin(Margin::symmetric(14.0, 10.0))
                .shadow(theme::shadow_lg())
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        widgets::dot(ui, color);
                        ui.add(
                            egui::Label::new(
                                RichText::new(&view.status)
                                    .font(theme::small())
                                    .color(theme::TEXT),
                            )
                            .wrap(),
                        );
                    });
                });
        });
}
