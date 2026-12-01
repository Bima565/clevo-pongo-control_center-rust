pub mod charger;
pub mod keyboard;
pub mod system;

use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Shape, Stroke, Vec2};
use std::f32::consts::PI;

pub fn display_font(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("HudDisplay".into()))
}

// Obsidian Carbon Base Palette
pub const BG_VOID: Color32 = Color32::from_rgb(10, 11, 15);
pub const BG_PANEL: Color32 = Color32::from_rgb(16, 18, 24);
pub const BG_PANEL_ALT: Color32 = Color32::from_rgb(22, 25, 34);
pub const BORDER_DIM: Color32 = Color32::from_rgb(38, 43, 56);
pub const BORDER_BRIGHT: Color32 = Color32::from_rgb(64, 72, 92);

pub const CYBER_ICE: Color32 = Color32::from_rgb(125, 211, 252);
pub const EMERALD: Color32 = Color32::from_rgb(52, 211, 153);
pub const AMBER: Color32 = Color32::from_rgb(251, 191, 36);

pub const TEXT_HI: Color32 = Color32::from_rgb(244, 246, 251);
pub const TEXT_MID: Color32 = Color32::from_rgb(160, 169, 188);
pub const TEXT_LOW: Color32 = Color32::from_rgb(98, 106, 124);

/// Dynamic accent colors derived from the active PowerMode profile.
#[derive(Debug, Clone, Copy)]
pub struct ThemeAccent {
    pub main: Color32,
    pub dim: Color32,
    pub border: Color32,
}

impl ThemeAccent {
    pub fn from_rgb(rgb: [f32; 3]) -> Self {
        let r = rgb[0].clamp(0.0, 255.0) as u8;
        let g = rgb[1].clamp(0.0, 255.0) as u8;
        let b = rgb[2].clamp(0.0, 255.0) as u8;

        // Blend main color with BG_PANEL (16, 18, 24) for subtle dark fill & border
        let dim = Color32::from_rgb(
            (16.0 + (r as f32 - 16.0) * 0.22) as u8,
            (18.0 + (g as f32 - 18.0) * 0.22) as u8,
            (24.0 + (b as f32 - 24.0) * 0.22) as u8,
        );
        let border = Color32::from_rgb(
            (24.0 + (r as f32 - 24.0) * 0.36) as u8,
            (28.0 + (g as f32 - 28.0) * 0.36) as u8,
            (36.0 + (b as f32 - 36.0) * 0.36) as u8,
        );
        Self {
            main: Color32::from_rgb(r, g, b),
            dim,
            border,
        }
    }
}

/// Draws a subtle dot-grid background on the main canvas.
pub fn paint_hud_grid(painter: &egui::Painter, rect: Rect) {
    let step = 24.0_f32;
    let dot_col = Color32::from_rgb(24, 27, 36);
    let mut y = rect.min.y + 12.0;
    while y < rect.max.y {
        let mut x = rect.min.x + 12.0;
        while x < rect.max.x {
            painter.circle_filled(Pos2::new(x, y), 1.0, dot_col);
            x += step;
        }
        y += step;
    }
}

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
