use eframe::egui;

use crate::state::{AppState, ChargeMode};
use crate::ui::components::charger::{
    battery_core_panel, charge_policy_panel, startup_apply_panel, ChargeRequest, StartupRequest,
};
use crate::ui::ThemeAccent;

pub enum ChargerAction {
    ChargePolicy(ChargeRequest),
    Startup(StartupRequest),
}

pub fn render(ui: &mut egui::Ui, state: &mut AppState, accent: ThemeAccent) -> Vec<ChargerAction> {
    let mut actions = Vec::new();

    let (start_pct, stop_pct) = match state.charger.mode {
        ChargeMode::Maximum => (95u8, 100u8),
        ChargeMode::Recommended => (70u8, 80u8),
        ChargeMode::Custom => (state.charger.custom_start, state.charger.custom_stop),
    };

    ui.columns(2, |cols| {
        battery_core_panel(&mut cols[0], state, accent, start_pct, stop_pct);
        if let Some(request) = charge_policy_panel(&mut cols[1], state, accent) {
            actions.push(ChargerAction::ChargePolicy(request));
        }
    });

    ui.add_space(10.0);
    if let Some(request) = startup_apply_panel(ui, state, accent) {
        actions.push(ChargerAction::Startup(request));
    }

    actions
}
