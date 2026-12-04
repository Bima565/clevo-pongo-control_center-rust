pub mod charger;
pub mod components;
pub mod keyboard;
pub mod system;

use eframe::egui::{self, Color32, FontId, Pos2, Rect};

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
