use eframe::egui::{self, RichText};

use crate::ui::{ThemeAccent, TEXT_HI, TEXT_MID};

pub fn hud_header(
    ui: &mut egui::Ui,
    accent: ThemeAccent,
    tag: &str,
    title: &str,
    right_badge: Option<&str>,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(tag)
                .monospace()
                .size(10.5)
                .strong()
                .color(accent.main),
        );
        ui.label(RichText::new(title).size(13.0).strong().color(TEXT_HI));
        if let Some(badge) = right_badge {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(badge).monospace().size(10.5).color(TEXT_MID));
            });
        }
    });
    ui.add_space(8.0);
}
