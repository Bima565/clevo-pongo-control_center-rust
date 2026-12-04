use eframe::egui::{self, Color32, Pos2, Rect, RichText, Vec2};

use crate::ui::{BG_PANEL_ALT, TEXT_HI, TEXT_MID};

/// Draws a segmented LED bar meter.
pub fn segmented_bar(
    ui: &mut egui::Ui,
    label: &str,
    value_text: &str,
    fraction: f32,
    active_col: Color32,
) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(11.5).color(TEXT_MID));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(value_text)
                    .monospace()
                    .size(11.5)
                    .strong()
                    .color(TEXT_HI),
            );
        });
    });
    ui.add_space(3.0);

    let segments = 32usize;
    let gap = 1.8_f32;
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 6.0), egui::Sense::hover());
    let seg_w = (w - gap * (segments as f32 - 1.0)) / segments as f32;
    let lit = (fraction.clamp(0.0, 1.0) * segments as f32).round() as usize;
    let painter = ui.painter();

    for i in 0..segments {
        let x = rect.min.x + i as f32 * (seg_w + gap);
        let srect = Rect::from_min_size(
            Pos2::new(x, rect.min.y),
            Vec2::new(seg_w.max(1.0), rect.height()),
        );
        let col = if i < lit { active_col } else { BG_PANEL_ALT };
        painter.rect_filled(srect, 1.0, col);
    }
}
