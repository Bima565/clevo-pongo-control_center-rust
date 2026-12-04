use eframe::egui::{self, FontId, RichText, Stroke, Vec2};

use crate::state::AppState;
use crate::ui::components::common::{hud_header, hud_panel};
use crate::ui::components::keyboard::KeyboardAction;
use crate::ui::{ThemeAccent, BG_PANEL_ALT, BORDER_DIM, TEXT_HI, TEXT_LOW, TEXT_MID};

pub fn brightness_sleep_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    accent: ThemeAccent,
    actions: &mut Vec<KeyboardAction>,
) {
    hud_panel(ui, accent, false, |ui| {
        hud_header(ui, accent, "LUM //", "BRIGHTNESS & SLEEP", None);
        brightness_buttons(ui, state, accent, actions);
        ui.add_space(14.0);
        sleep_timer(ui, state, actions);
    });
}

fn brightness_buttons(
    ui: &mut egui::Ui,
    state: &mut AppState,
    accent: ThemeAccent,
    actions: &mut Vec<KeyboardAction>,
) {
    ui.columns(5, |bcols| {
        let labels = ["OFF", "25%", "50%", "75%", "MAX"];
        for (i, lbl) in labels.iter().enumerate() {
            let sel = state.keyboard.brightness == i as u8;
            let (r, resp) = bcols[i].allocate_exact_size(
                Vec2::new(bcols[i].available_width(), 34.0),
                egui::Sense::click(),
            );
            let p = bcols[i].painter();
            p.rect(
                r,
                4.0,
                if sel { accent.dim } else { BG_PANEL_ALT },
                Stroke::new(1.2_f32, if sel { accent.main } else { BORDER_DIM }),
                egui::StrokeKind::Inside,
            );
            p.text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                *lbl,
                FontId::monospace(11.0),
                if sel { TEXT_HI } else { TEXT_MID },
            );
            if resp.clicked() {
                state.keyboard.brightness = i as u8;
                state.keyboard.lighting_off = i == 0;
                actions.push(KeyboardAction::SetBrightness(i as u8));
            }
        }
    });
}

fn sleep_timer(ui: &mut egui::Ui, state: &mut AppState, actions: &mut Vec<KeyboardAction>) {
    let mut timer_changed = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("SLEEP TIMER")
                .monospace()
                .size(10.5)
                .color(TEXT_LOW),
        );
        ui.add_space(8.0);
        timer_changed |= ui
            .radio_value(
                &mut state.keyboard.sleep_timer_enabled,
                false,
                RichText::new("OFF").monospace().size(11.0).color(TEXT_HI),
            )
            .changed();
        timer_changed |= ui
            .radio_value(
                &mut state.keyboard.sleep_timer_enabled,
                true,
                RichText::new("ON").monospace().size(11.0).color(TEXT_HI),
            )
            .changed();
    });

    ui.add_space(6.0);
    ui.add_enabled_ui(state.keyboard.sleep_timer_enabled, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("H").monospace().color(TEXT_MID));
            timer_changed |= ui
                .add(egui::DragValue::new(&mut state.keyboard.sleep_hours).range(0..=23))
                .changed();
            ui.label(RichText::new(":").monospace().color(TEXT_LOW));
            ui.label(RichText::new("M").monospace().color(TEXT_MID));
            timer_changed |= ui
                .add(egui::DragValue::new(&mut state.keyboard.sleep_minutes).range(0..=59))
                .changed();
            ui.label(RichText::new(":").monospace().color(TEXT_LOW));
            ui.label(RichText::new("S").monospace().color(TEXT_MID));
            timer_changed |= ui
                .add(egui::DragValue::new(&mut state.keyboard.sleep_seconds).range(0..=59))
                .changed();
        });
    });

    if timer_changed {
        actions.push(KeyboardAction::SetSleepTimer {
            enabled: state.keyboard.sleep_timer_enabled,
            hours: state.keyboard.sleep_hours,
            minutes: state.keyboard.sleep_minutes,
            seconds: state.keyboard.sleep_seconds,
        });
    }
}
