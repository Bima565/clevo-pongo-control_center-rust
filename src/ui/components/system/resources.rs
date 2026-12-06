use eframe::egui::{self, Color32, RichText, Vec2};

use crate::state::AppState;
use crate::ui::components::common::{arc_gauge, hud_header, hud_panel};
use crate::ui::{ThemeAccent, AMBER, BG_PANEL_ALT, CYBER_ICE, TEXT_HI, TEXT_MID};

pub fn resources_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    accent: ThemeAccent,
) -> Option<u8> {
    let mut blue_light = None;
    hud_panel(ui, accent, false, |ui| {
        let total_storage_gb: u32 = state.drives.iter().map(|d| d.total_gb).sum();
        hud_header(
            ui,
            accent,
            "SYS //",
            "RESOURCES & DISPLAY",
            Some(&format!("DISK {}GB", total_storage_gb)),
        );
        ui.horizontal(|ui| {
            arc_gauge(
                ui,
                92.0,
                state.mem_usage_pct as f32 / 100.0,
                &format!("{}%", state.mem_usage_pct),
                &format!("{}GB", state.mem_total_gb),
                "MEMORY",
                CYBER_ICE,
            );
            ui.add_space(10.0);
            storage_drives(ui, state, accent);
            ui.add_space(12.0);
            if blue_light_slider(ui, state, accent) {
                blue_light = Some(state.blue_light_filter);
            }
        });
    });
    blue_light
}

fn storage_drives(ui: &mut egui::Ui, state: &AppState, accent: ThemeAccent) {
    ui.allocate_ui(Vec2::new(192.0, 104.0), |ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new("STORAGE (C / D / E)")
                    .monospace()
                    .size(10.0)
                    .color(TEXT_MID),
            );
            ui.add_space(5.0);
            for (idx, drive) in state.drives.iter().enumerate() {
                let bar_col = if drive.used_pct >= 85 {
                    accent.main
                } else {
                    AMBER
                };
                drive_mini_bar(ui, drive.letter, drive.used_pct, drive.total_gb, bar_col);
                if idx + 1 < state.drives.len() {
                    ui.add_space(5.0);
                }
            }
        });
    });
}

fn drive_mini_bar(ui: &mut egui::Ui, letter: &str, used_pct: u32, total_gb: u32, fill_col: Color32) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(letter)
                .monospace()
                .size(10.5)
                .strong()
                .color(TEXT_HI),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{}% · {}GB", used_pct, total_gb))
                    .monospace()
                    .size(10.0)
                    .color(TEXT_MID),
            );
        });
    });
    ui.add_space(2.0);
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 5.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 2.0, BG_PANEL_ALT);
    let mut fill_rect = rect;
    fill_rect.max.x = rect.min.x + w * (used_pct as f32 / 100.0).clamp(0.0, 1.0);
    if fill_rect.width() > 1.0 {
        p.rect_filled(fill_rect, 2.0, fill_col);
    }
}

fn blue_light_slider(ui: &mut egui::Ui, state: &mut AppState, accent: ThemeAccent) -> bool {
    let mut changed = false;
    ui.vertical(|ui| {
        ui.add_space(4.0);
        ui.label(
            RichText::new("BLUE LIGHT")
                .monospace()
                .size(10.0)
                .color(TEXT_MID),
        );
        ui.label(
            RichText::new(format!("LVL {:02}", state.blue_light_filter))
                .monospace()
                .size(20.0)
                .strong()
                .color(accent.main),
        );
        ui.add_space(6.0);
        changed = ui
            .add(egui::Slider::new(&mut state.blue_light_filter, 0..=100).show_value(false))
            .changed();
    });
    changed
}
