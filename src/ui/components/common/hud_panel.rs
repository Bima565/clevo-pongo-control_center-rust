use eframe::egui::{self, Pos2, Shape, Stroke};

use crate::ui::{ThemeAccent, BG_PANEL, BORDER_BRIGHT, BORDER_DIM};

/// Filled HUD card wrapper that paints chamfered background + corner accent brackets.
pub fn hud_panel(
    ui: &mut egui::Ui,
    accent: ThemeAccent,
    accent_corner: bool,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let where_to_put_bg = ui.painter().add(Shape::Noop);
    let inner = egui::Frame::new()
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add_contents(ui);
        });

    let r = inner.response.rect;
    let cut = 10.0_f32;
    let pts = vec![
        Pos2::new(r.min.x + cut, r.min.y),
        Pos2::new(r.max.x, r.min.y),
        Pos2::new(r.max.x, r.max.y - cut),
        Pos2::new(r.max.x - cut, r.max.y),
        Pos2::new(r.min.x, r.max.y),
        Pos2::new(r.min.x, r.min.y + cut),
    ];

    let border_col = if accent_corner {
        accent.border
    } else {
        BORDER_DIM
    };
    ui.painter().set(
        where_to_put_bg,
        Shape::convex_polygon(pts, BG_PANEL, Stroke::new(1.0_f32, border_col)),
    );

    let p = ui.painter();
    let tick = if accent_corner {
        accent.main
    } else {
        BORDER_BRIGHT
    };
    let b = 9.0_f32;
    p.line_segment(
        [Pos2::new(r.max.x - b, r.min.y), Pos2::new(r.max.x, r.min.y)],
        Stroke::new(1.8_f32, tick),
    );
    p.line_segment(
        [Pos2::new(r.max.x, r.min.y), Pos2::new(r.max.x, r.min.y + b)],
        Stroke::new(1.8_f32, tick),
    );
    p.line_segment(
        [Pos2::new(r.min.x, r.max.y - b), Pos2::new(r.min.x, r.max.y)],
        Stroke::new(1.8_f32, tick),
    );
    p.line_segment(
        [Pos2::new(r.min.x, r.max.y), Pos2::new(r.min.x + b, r.max.y)],
        Stroke::new(1.8_f32, tick),
    );
}
