use eframe::egui;

use crate::state::AppState;
use crate::ui::components::keyboard::{
    brightness_sleep_panel, color_presets_panel, effects_grid_panel, keyboard_deck_panel,
};
use crate::ui::ThemeAccent;

pub use crate::ui::components::keyboard::KeyboardAction;

pub fn render(
    ui: &mut egui::Ui,
    state: &mut AppState,
    accent: ThemeAccent,
) -> Vec<KeyboardAction> {
    let mut actions = Vec::new();

    keyboard_deck_panel(ui, state, accent, &mut actions);
    ui.add_space(10.0);

    effects_grid_panel(ui, state, accent, &mut actions);
    ui.add_space(10.0);

    ui.columns(2, |cols| {
        color_presets_panel(&mut cols[0], state, accent, &mut actions);
        brightness_sleep_panel(&mut cols[1], state, accent, &mut actions);
    });

    actions
}
