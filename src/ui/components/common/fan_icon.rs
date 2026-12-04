use eframe::egui::{self, Color32, Pos2, Shape, Stroke};
use std::f32::consts::PI;

/// Draws a small crisp vector fan icon (4 blades).
pub fn paint_fan_icon(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    rotation: f32,
    color: Color32,
) {
    painter.circle_stroke(center, radius, Stroke::new(1.2_f32, color));
    painter.circle_filled(center, radius * 0.24, color);
    for i in 0..4 {
        let a = (i as f32) * (PI / 2.0) + rotation + 0.35;
        let tip = Pos2::new(
            center.x + radius * 0.8 * a.cos(),
            center.y + radius * 0.8 * a.sin(),
        );
        let side = Pos2::new(
            center.x + radius * 0.55 * (a + 0.45).cos(),
            center.y + radius * 0.55 * (a + 0.45).sin(),
        );
        painter.add(Shape::convex_polygon(
            vec![center, tip, side],
            color,
            Stroke::NONE,
        ));
    }
}
