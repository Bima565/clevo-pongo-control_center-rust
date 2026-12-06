use eframe::egui::{self, FontId, RichText, Stroke, Vec2};

use crate::state::{AppState, FanMode};
use crate::ui::components::common::{hud_panel, paint_fan_icon, segmented_bar};
use crate::ui::{ThemeAccent, BG_PANEL_ALT, BORDER_DIM, EMERALD, TEXT_HI, TEXT_MID};

/// Result of interacting with the fan matrix panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FanRequest {
    pub mode: FanMode,
    pub duty: u8,
}

pub fn fan_matrix_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    accent: ThemeAccent,
) -> Option<FanRequest> {
    let mut request = None;
    hud_panel(ui, accent, false, |ui| {
        if let Some(mode) = fan_header(ui, state, accent) {
            request = Some(FanRequest {
                mode,
                duty: state.custom_fan_duty,
            });
        }
        ui.add_space(10.0);
        fan_bars(ui, state, accent);
        ui.add_space(4.0);
        telemetry_status(ui, state);
        if state.fan_mode == FanMode::Custom {
            ui.add_space(8.0);
            if custom_duty_slider(ui, state, accent) {
                request = Some(FanRequest {
                    mode: FanMode::Custom,
                    duty: state.custom_fan_duty,
                });
            }
        }
    });
    request
}

fn fan_header(
    ui: &mut egui::Ui,
    state: &mut AppState,
    accent: ThemeAccent,
) -> Option<FanMode> {
    let mut picked = None;
    ui.horizontal(|ui| {
        let (icon_r, _) = ui.allocate_exact_size(Vec2::splat(18.0), egui::Sense::hover());
        paint_fan_icon(
            ui.painter(),
            icon_r.center(),
            8.0,
            state.fan_icon_phase,
            accent.main,
        );
        ui.label(
            RichText::new("COOLING // FAN MATRIX")
                .monospace()
                .size(12.0)
                .strong()
                .color(TEXT_HI),
        );

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            for mode in FanMode::ALL.into_iter().rev() {
                if fan_mode_button(ui, state, accent, mode) {
                    picked = Some(mode);
                }
                ui.add_space(4.0);
            }
        });
    });
    picked
}

fn fan_mode_button(
    ui: &mut egui::Ui,
    state: &mut AppState,
    accent: ThemeAccent,
    mode: FanMode,
) -> bool {
    let sel = state.fan_mode == mode;
    let (r, resp) = ui.allocate_exact_size(Vec2::new(66.0, 22.0), egui::Sense::click());
    ui.painter().rect(
        r,
        3.0,
        if sel { accent.dim } else { BG_PANEL_ALT },
        Stroke::new(1.0_f32, if sel { accent.main } else { BORDER_DIM }),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        r.center(),
        egui::Align2::CENTER_CENTER,
        mode.label().to_uppercase(),
        FontId::monospace(9.5),
        if sel { TEXT_HI } else { TEXT_MID },
    );
    if resp.clicked() {
        state.fan_mode = mode;
        return true;
    }
    false
}

fn fan_bars(ui: &mut egui::Ui, state: &AppState, accent: ThemeAccent) {
    segmented_bar(
        ui,
        &format!(
            "CPU FAN  //  {}",
            state
                .cpu_fan_rpm
                .map_or_else(|| "N/A".to_owned(), |rpm| format!("{rpm} RPM"))
        ),
        &state
            .cpu_fan_pct
            .map_or_else(|| "N/A".to_owned(), |pct| format!("{pct}%")),
        state.cpu_fan_pct.unwrap_or(0) as f32 / 100.0,
        accent.main,
    );
    ui.add_space(8.0);
    segmented_bar(
        ui,
        &format!(
            "GPU FAN  //  {}",
            state
                .gpu_fan_rpm
                .map_or_else(|| "N/A".to_owned(), |rpm| format!("{rpm} RPM"))
        ),
        &state
            .gpu_fan_pct
            .map_or_else(|| "N/A".to_owned(), |pct| format!("{pct}%")),
        state.gpu_fan_pct.unwrap_or(0) as f32 / 100.0,
        accent.main,
    );
}

fn telemetry_status(ui: &mut egui::Ui, state: &AppState) {
    let (status, color) = if state.fan_monitor_connected {
        ("HARDWARE TELEMETRY // LIVE", EMERALD)
    } else if state.fan_monitor_error.is_some() {
        ("HARDWARE TELEMETRY // UNAVAILABLE", TEXT_MID)
    } else {
        ("HARDWARE TELEMETRY // CONNECTING", TEXT_MID)
    };
    let response = ui.label(RichText::new(status).monospace().size(9.0).color(color));
    if let Some(error) = &state.fan_monitor_error {
        response.on_hover_text(error);
    }
}

fn custom_duty_slider(ui: &mut egui::Ui, state: &mut AppState, accent: ThemeAccent) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("MANUAL DUTY")
                .monospace()
                .size(10.5)
                .color(accent.main),
        );
        changed = ui
            .add(egui::Slider::new(&mut state.custom_fan_duty, 20..=100).suffix("%"))
            .changed();
    });
    changed
}
