use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke, Vec2};

use crate::state::AppState;
use crate::ui::components::common::{hud_header, hud_panel};
use crate::ui::{display_font, ThemeAccent, BG_PANEL_ALT, BORDER_DIM, CYBER_ICE, TEXT_HI, TEXT_MID};

pub fn vram_usage_panel(ui: &mut egui::Ui, state: &AppState, accent: ThemeAccent) {
    let gpu_active = state.gpu_active;
    let used_mb = state.gpu_vram_used_mb;
    let total_mb = state.gpu_vram_total_mb;

    hud_panel(ui, accent, false, |ui| {
        let badge = if gpu_active && total_mb.is_some() {
            "RTX 2050"
        } else if gpu_active {
            "RTX 2050 // PROBING"
        } else {
            "RTX 2050 // SUSPENDED"
        };
        hud_header(ui, accent, "GPU //", "VRAM USAGE", Some(badge));

        let (used_gb, total_gb, pct, ratio) = match (used_mb, total_mb) {
            (Some(u), Some(t)) if t > 0 => {
                let used_gb = u as f32 / 1024.0;
                let total_gb = t as f32 / 1024.0;
                let pct = ((u as f32 / t as f32) * 100.0).clamp(0.0, 100.0);
                (Some(used_gb), Some(total_gb), Some(pct), pct / 100.0)
            }
            _ => (None, None, None, 0.0),
        };

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                let usage_text = match (used_gb, total_gb) {
                    (Some(u), Some(t)) => format!("{u:.1} GB / {t:.1} GB"),
                    _ => "--.- GB / --.- GB".to_owned(),
                };
                ui.label(
                    RichText::new(usage_text)
                        .font(display_font(16.0))
                        .strong()
                        .color(if gpu_active { TEXT_HI } else { TEXT_MID }),
                );
                ui.add_space(2.0);
                let status = if !gpu_active {
                    "GPU SUSPENDED"
                } else if total_mb.is_some() {
                    "DEDICATED VIDEO MEMORY"
                } else {
                    "READING NVAPI MEMORY"
                };
                ui.label(
                    RichText::new(status)
                        .monospace()
                        .size(9.0)
                        .color(TEXT_MID),
                );
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let pct_text = pct.map_or("--%".to_owned(), |p| format!("{p:.0}%"));
                let pct_color = match pct {
                    Some(p) if p >= 90.0 => Color32::from_rgb(255, 82, 82),
                    Some(p) if p >= 75.0 => crate::ui::AMBER,
                    Some(_) => CYBER_ICE,
                    None => TEXT_MID,
                };
                ui.label(
                    RichText::new(pct_text)
                        .font(display_font(22.0))
                        .strong()
                        .color(pct_color),
                );
            });
        });

        ui.add_space(8.0);
        vram_progress_bar(ui, ratio, gpu_active, accent);
    });
}

fn vram_progress_bar(ui: &mut egui::Ui, ratio: f32, gpu_active: bool, accent: ThemeAccent) {
    let w = ui.available_width();
    let h = 10.0_f32;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::hover());
    let p = ui.painter();

    p.rect_filled(rect, 3.0, BG_PANEL_ALT);
    p.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0_f32, BORDER_DIM),
        egui::StrokeKind::Inside,
    );

    if !gpu_active {
        return;
    }

    let fill_w = (rect.width() - 2.0) * ratio.clamp(0.0, 1.0);
    if fill_w > 1.0 {
        let fill_rect = Rect::from_min_size(
            Pos2::new(rect.min.x + 1.0, rect.min.y + 1.0),
            Vec2::new(fill_w, rect.height() - 2.0),
        );
        let fill_color = if ratio >= 0.90 {
            Color32::from_rgb(255, 82, 82)
        } else if ratio >= 0.75 {
            crate::ui::AMBER
        } else {
            CYBER_ICE
        };
        p.rect_filled(fill_rect, 2.0, fill_color);

        let glow = Color32::from_rgba_unmultiplied(
            fill_color.r(),
            fill_color.g(),
            fill_color.b(),
            45,
        );
        let glow_rect = Rect::from_min_size(
            fill_rect.min,
            Vec2::new(fill_rect.width(), fill_rect.height()),
        );
        p.rect_filled(glow_rect.expand(1.0), 3.0, glow);
        p.rect_filled(fill_rect, 2.0, fill_color);
    }

    let _ = accent;
}
