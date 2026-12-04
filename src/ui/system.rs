use eframe::egui;
use std::f32::consts::TAU;

use crate::state::AppState;
use crate::ui::components::system::{
    fan_matrix_panel, hardware_switches_panel, power_mode_strip, refresh_rate_panel, resources_panel,
    telemetry_hud, thermal_sensors_panel, vram_usage_panel,
};
use crate::ui::components::system::telemetry::airflow_speed;
use crate::ui::ThemeAccent;

pub enum SystemAction {
    SetRefreshRate(u32),
}

pub fn render(ui: &mut egui::Ui, state: &mut AppState, accent: ThemeAccent) -> Option<SystemAction> {
    let mut action = None;

    update_animation_phase(ui, state);

    telemetry_hud(ui, state, accent);
    ui.add_space(6.0);

    power_mode_strip(ui, state, accent);
    ui.add_space(10.0);

    ui.columns(2, |cols| {
        cols[0].vertical(|ui| {
            fan_matrix_panel(ui, state, accent);
            ui.add_space(8.0);
            resources_panel(ui, state, accent);
            ui.add_space(8.0);
            vram_usage_panel(ui, state, accent);
        });

        cols[1].vertical(|ui| {
            hardware_switches_panel(ui, state, accent);
            ui.add_space(8.0);
            if let Some(hz) = refresh_rate_panel(ui, state, accent) {
                action = Some(SystemAction::SetRefreshRate(hz));
            }
        });
    });

    ui.add_space(8.0);
    thermal_sensors_panel(ui, state, accent);

    action
}

fn update_animation_phase(ui: &mut egui::Ui, state: &mut AppState) {
    let dt = ui.input(|i| i.stable_dt).clamp(0.0, 0.05);
    let speed = airflow_speed(state.power_mode);
    state.airflow_phase = (state.airflow_phase + dt * speed * 2.0).rem_euclid(TAU);

    let fan_rpm = match (state.cpu_fan_rpm, state.gpu_fan_rpm) {
        (Some(cpu), Some(gpu)) => (cpu + gpu) as f32 * 0.5,
        (Some(rpm), None) | (None, Some(rpm)) => rpm as f32,
        (None, None) => 0.0,
    };
    state.fan_icon_phase =
        (state.fan_icon_phase + dt * fan_rpm / 6000.0 * TAU * 5.0).rem_euclid(TAU);
    ui.ctx().request_repaint();
}
