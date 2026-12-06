use eframe::egui::{self, Color32, RichText, Stroke, Vec2};

use crate::state::{AppState, KeyboardEffectKind};
use crate::ui::components::common::{hud_header, hud_panel};
use crate::ui::components::keyboard::KeyboardAction;
use crate::ui::{ThemeAccent, BORDER_DIM, TEXT_HI, TEXT_MID};

const SWATCHES: [[u8; 3]; 12] = [
    [255, 59, 92],
    [255, 115, 29],
    [251, 191, 36],
    [163, 230, 53],
    [34, 197, 94],
    [20, 184, 166],
    [56, 189, 248],
    [59, 130, 246],
    [139, 92, 246],
    [217, 70, 239],
    [244, 114, 182],
    [245, 247, 252],
];

pub fn color_presets_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    accent: ThemeAccent,
    actions: &mut Vec<KeyboardAction>,
) {
    hud_panel(ui, accent, false, |ui| {
        hud_header(ui, accent, "CLR //", "COLOR PRESETS", Some("CLICK TO APPLY"));

        swatch_grid(ui, state, actions);
        ui.add_space(14.0);
        fine_picker_row(ui, state, actions);
    });
}

fn swatch_grid(ui: &mut egui::Ui, state: &mut AppState, actions: &mut Vec<KeyboardAction>) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
        for rgb in SWATCHES {
            let is_sel = state.keyboard.color == rgb;
            let col = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
            let (r, resp) = ui.allocate_exact_size(Vec2::new(36.0, 28.0), egui::Sense::click());
            let border = if is_sel {
                Stroke::new(2.2_f32, Color32::WHITE)
            } else {
                Stroke::new(1.0_f32, BORDER_DIM)
            };
            ui.painter().rect(r, 4.0, col, border, egui::StrokeKind::Inside);
            if resp.clicked() {
                state.keyboard.color = rgb;
                state.keyboard.selected_effect = KeyboardEffectKind::Static;
                state.keyboard.effect_running = false;
                state.keyboard.lighting_off = false;
                actions.push(KeyboardAction::ApplyStatic(rgb));
            }
        }
    });
}

fn fine_picker_row(ui: &mut egui::Ui, state: &mut AppState, actions: &mut Vec<KeyboardAction>) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("FINE PICKER")
                .monospace()
                .size(10.5)
                .color(TEXT_MID),
        );
        if ui
            .color_edit_button_srgb(&mut state.keyboard.color)
            .changed()
        {
            state.keyboard.selected_effect = KeyboardEffectKind::Static;
            state.keyboard.effect_running = false;
            state.keyboard.lighting_off = false;
            actions.push(KeyboardAction::ApplyStatic(state.keyboard.color));
        }
        ui.add_space(12.0);
        let hint = if state.keyboard.override_boot_effect {
            "Saved to firmware boot slot"
        } else {
            "Live only — not saved for boot"
        };
        let changed_boot_effect = ui
            .checkbox(
                &mut state.keyboard.override_boot_effect,
                RichText::new("Override Boot Effect")
                    .size(12.0)
                    .color(TEXT_HI),
            )
            .on_hover_text(hint)
            .changed();
        ui.label(RichText::new(hint).monospace().size(8.5).color(TEXT_MID));

        if changed_boot_effect {
            actions.push(KeyboardAction::BootOverrideChanged(
                state.keyboard.override_boot_effect,
            ));
        }
    });
}
