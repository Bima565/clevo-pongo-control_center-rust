use eframe::egui::{self, Color32, FontId, Pos2, Rect, Stroke, Vec2};

use crate::state::{AppState, PowerMode};
use crate::ui::components::common::{hud_header, hud_panel};
use crate::ui::{
    display_font, ThemeAccent, AMBER, BG_PANEL_ALT, BORDER_DIM, CYBER_ICE, EMERALD, TEXT_HI, TEXT_MID,
};

pub fn thermal_sensors_panel(ui: &mut egui::Ui, state: &AppState, accent: ThemeAccent) {
    let gpu_is_active = state.gpu_active && state.power_mode != PowerMode::PowerSaving;
    hud_panel(ui, accent, false, |ui| {
        let badge = if gpu_is_active && state.gpu_core_temp_f.is_some() {
            "RTX 2050 // NVAPI LIVE"
        } else if gpu_is_active {
            "RTX 2050 // PROBING"
        } else {
            "RTX 2050 // SUSPENDED"
        };
        hud_header(ui, accent, "THM //", "GPU THERMAL SENSORS", Some(badge));

        let limit_c = state.gpu_thermal_limit_f.unwrap_or(87.0).max(60.0);
        let core_c = if gpu_is_active {
            state
                .gpu_core_temp_f
                .or_else(|| (state.gpu_temp_c > 0).then_some(state.gpu_temp_c as f32))
        } else {
            None
        };
        let vram_c = if gpu_is_active {
            state.gpu_vram_temp_f
        } else {
            None
        };
        let hotspot_c = if gpu_is_active {
            state.gpu_hotspot_temp_f
        } else {
            None
        };
        let thermal_limit = if gpu_is_active {
            state.gpu_thermal_limit_f
        } else {
            None
        };

        ui.columns(4, |cols| {
            thermal_sensor_tile(&mut cols[0], "GPU TEMPERATURE", "CORE DIE", core_c, limit_c, false, EMERALD);
            thermal_sensor_tile(&mut cols[1], "VRAM JUNCTION", "MEMORY TEMP", vram_c, limit_c, false, CYBER_ICE);
            thermal_sensor_tile(&mut cols[2], "GPU HOT SPOT", "PEAK SENSOR", hotspot_c, limit_c, false, AMBER);
            thermal_sensor_tile(&mut cols[3], "THERMAL LIMIT", "THROTTLE CAP", thermal_limit, 100.0, true, accent.main);
        });
    });
}

fn thermal_sensor_tile(
    ui: &mut egui::Ui,
    title: &str,
    subtitle: &str,
    temp_c: Option<f32>,
    max_c: f32,
    is_limit: bool,
    base_color: Color32,
) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 78.0), egui::Sense::hover());
    let p = ui.painter();

    let accent_col = match temp_c {
        Some(t) if !is_limit && t >= 82.0 => Color32::from_rgb(255, 82, 82),
        Some(t) if !is_limit && t >= 70.0 => AMBER,
        Some(_) => base_color,
        None => BORDER_DIM,
    };

    p.rect(
        rect,
        6.0,
        BG_PANEL_ALT,
        Stroke::new(1.0_f32, BORDER_DIM),
        egui::StrokeKind::Inside,
    );

    p.circle_filled(Pos2::new(rect.min.x + 12.0, rect.min.y + 15.0), 3.0, accent_col);
    p.text(
        Pos2::new(rect.min.x + 21.0, rect.min.y + 15.0),
        egui::Align2::LEFT_CENTER,
        title,
        FontId::monospace(9.5),
        TEXT_MID,
    );

    let val_text = match temp_c {
        Some(t) => format!("{t:.1}°C"),
        None => "--.-°C".to_owned(),
    };
    p.text(
        Pos2::new(rect.min.x + 12.0, rect.min.y + 42.0),
        egui::Align2::LEFT_CENTER,
        val_text,
        display_font(24.0),
        if temp_c.is_some() { TEXT_HI } else { TEXT_MID },
    );

    p.text(
        Pos2::new(rect.max.x - 10.0, rect.min.y + 44.0),
        egui::Align2::RIGHT_CENTER,
        subtitle,
        FontId::monospace(8.5),
        accent_col,
    );

    let bar_rect = Rect::from_min_max(
        Pos2::new(rect.min.x + 12.0, rect.max.y - 13.0),
        Pos2::new(rect.max.x - 12.0, rect.max.y - 8.0),
    );
    p.rect_filled(bar_rect, 2.0, Color32::from_rgb(18, 21, 29));
    if let Some(t) = temp_c {
        let ratio = (t / max_c.max(1.0)).clamp(0.0, 1.0);
        let fill_w = bar_rect.width() * ratio;
        if fill_w > 1.0 {
            let fill_rect = Rect::from_min_size(bar_rect.min, Vec2::new(fill_w, bar_rect.height()));
            p.rect_filled(fill_rect, 2.0, accent_col);
        }
    }
}
