use eframe::egui;

use crate::state::{AppState, ChargeMode};
use crate::ui::components::charger::{battery_core_panel, charge_policy_panel};
use crate::ui::ThemeAccent;

pub fn render(ui: &mut egui::Ui, state: &mut AppState, accent: ThemeAccent) {
    let (start_pct, stop_pct) = match state.charger.mode {
        ChargeMode::Maximum => (95u8, 100u8),
        ChargeMode::Recommended => (70u8, 80u8),
        ChargeMode::Custom => (state.charger.custom_start, state.charger.custom_stop),
    };

    ui.columns(2, |cols| {
        battery_core_panel(&mut cols[0], state, accent, start_pct, stop_pct);
        charge_policy_panel(&mut cols[1], state, accent);
    });
}
