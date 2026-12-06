use eframe::egui;
use std::f32::consts::TAU;

use crate::state::{AppState, FanMode, PowerMode};
use crate::ui::components::system::telemetry::airflow_speed;
use crate::ui::components::system::{
    fan_matrix_panel, hardware_switches_panel, power_mode_strip, refresh_rate_panel, resources_panel,
    telemetry_hud, thermal_sensors_panel, vram_usage_panel, SwitchEvent,
};
use crate::ui::ThemeAccent;

pub enum SystemAction {
    SetRefreshRate(u32),
    SetPowerMode(PowerMode),
    SetFanMode { mode: FanMode, duty: u8 },
    SetSwitch(SwitchEvent, bool),
    SetBlueLight(u8),
}

pub fn render(ui: &mut egui::Ui, state: &mut AppState, accent: ThemeAccent) -> Vec<SystemAction> {
    let mut actions = Vec::new();

    update_animation_phase(ui, state);

    telemetry_hud(ui, state, accent);
    ui.add_space(6.0);

    if let Some(mode) = power_mode_strip(ui, state, accent) {
        actions.push(SystemAction::SetPowerMode(mode));
    }
    ui.add_space(10.0);

    ui.columns(2, |cols| {
        cols[0].vertical(|ui| {
            if let Some(request) = fan_matrix_panel(ui, state, accent) {
                actions.push(SystemAction::SetFanMode {
                    mode: request.mode,
                    duty: request.duty,
                });
            }
            ui.add_space(8.0);
            if let Some(level) = resources_panel(ui, state, accent) {
                actions.push(SystemAction::SetBlueLight(level));
            }
            ui.add_space(8.0);
            vram_usage_panel(ui, state, accent);
        });

        cols[1].vertical(|ui| {
            if let Some(event) = hardware_switches_panel(ui, state, accent) {
                let value = switch_value(state, event);
                actions.push(SystemAction::SetSwitch(event, value));
            }
            ui.add_space(8.0);
            if let Some(hz) = refresh_rate_panel(ui, state, accent) {
                actions.push(SystemAction::SetRefreshRate(hz));
            }
        });
    });

    ui.add_space(8.0);
    thermal_sensors_panel(ui, state, accent);

    actions
}

fn switch_value(state: &AppState, event: SwitchEvent) -> bool {
    match event {
        SwitchEvent::WinKeyLock => state.prefs.win_key_lock,
        SwitchEvent::SwapWinFn => state.prefs.swap_win_fn,
        SwitchEvent::FnKeyLock => state.prefs.fn_key_lock,
        SwitchEvent::Touchpad => state.prefs.touchpad,
        SwitchEvent::Camera => state.prefs.camera,
        SwitchEvent::Airplane => state.prefs.airplane,
        SwitchEvent::CapsLock => state.prefs.caps_lock,
        SwitchEvent::NumLock => state.prefs.num_lock,
        SwitchEvent::ScrLock => state.prefs.scr_lock,
    }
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
