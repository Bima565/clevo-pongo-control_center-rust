use eframe::egui::{self, Color32, FontId, Pos2, Shape, Stroke, Vec2};

use crate::ui::{BG_PANEL_ALT, BORDER_BRIGHT, TEXT_HI, TEXT_MID};

/// Draws a sleek circular telemetry arc gauge (250-degree sweep) with center readout.
pub fn arc_gauge(
    ui: &mut egui::Ui,
    diameter: f32,
    fraction: f32,
    main_val: &str,
    unit: &str,
    sub_label: &str,
    color: Color32,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(diameter), egui::Sense::hover());
    let painter = ui.painter();
    let center = rect.center();
    let radius = diameter * 0.42;

    let start_angle = 145.0_f32.to_radians();
    let total_sweep = 250.0_f32.to_radians();
    let steps = 40usize;

    let mut bg_pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = start_angle + total_sweep * t;
        bg_pts.push(Pos2::new(
            center.x + radius * a.cos(),
            center.y + radius * a.sin(),
        ));
    }
    painter.add(Shape::line(bg_pts, Stroke::new(7.0_f32, BG_PANEL_ALT)));

    for i in 0..=10 {
        let t = i as f32 / 10.0;
        let a = start_angle + total_sweep * t;
        let r0 = radius + 6.5;
        let r1 = radius + 9.5;
        painter.line_segment(
            [
                Pos2::new(center.x + r0 * a.cos(), center.y + r0 * a.sin()),
                Pos2::new(center.x + r1 * a.cos(), center.y + r1 * a.sin()),
            ],
            Stroke::new(1.0_f32, BORDER_BRIGHT),
        );
    }

    let frac = fraction.clamp(0.02, 1.0);
    let active_steps = ((steps as f32 * frac).round() as usize).max(2);
    let mut fg_pts = Vec::with_capacity(active_steps + 1);
    for i in 0..=active_steps {
        let t = (i as f32 / active_steps as f32) * frac;
        let a = start_angle + total_sweep * t;
        fg_pts.push(Pos2::new(
            center.x + radius * a.cos(),
            center.y + radius * a.sin(),
        ));
    }
    let glow_col = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 45);
    painter.add(Shape::line(fg_pts.clone(), Stroke::new(13.0_f32, glow_col)));
    painter.add(Shape::line(fg_pts, Stroke::new(6.0_f32, color)));

    painter.text(
        Pos2::new(center.x, center.y - 6.0),
        egui::Align2::CENTER_CENTER,
        main_val,
        FontId::monospace(diameter * 0.21),
        TEXT_HI,
    );
    painter.text(
        Pos2::new(center.x, center.y + diameter * 0.12),
        egui::Align2::CENTER_CENTER,
        unit,
        FontId::monospace(10.5),
        color,
    );
    painter.text(
        Pos2::new(center.x, rect.max.y - 8.0),
        egui::Align2::CENTER_CENTER,
        sub_label,
        FontId::proportional(11.0),
        TEXT_MID,
    );
}
