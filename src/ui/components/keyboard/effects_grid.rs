use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Stroke, Vec2};

use crate::state::{AppState, KeyboardEffectKind};
use crate::ui::components::common::hud_panel;
use crate::ui::components::keyboard::effect_icon::effect_icon;
use crate::ui::components::keyboard::KeyboardAction;
use crate::ui::{ThemeAccent, BG_PANEL_ALT, BORDER_BRIGHT, BORDER_DIM, TEXT_HI, TEXT_MID};

pub fn effects_grid_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    accent: ThemeAccent,
    actions: &mut Vec<KeyboardAction>,
) {
    hud_panel(ui, accent, false, |ui| {
        header(ui, state, accent, actions);
        ui.add_space(8.0);
        grid(ui, state, accent, actions);
    });
}

fn header(
    ui: &mut egui::Ui,
    state: &AppState,
    accent: ThemeAccent,
    actions: &mut Vec<KeyboardAction>,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("FX //")
                .monospace()
                .size(10.5)
                .strong()
                .color(accent.main),
        );
        ui.label(
            RichText::new("KEYBOARD EFFECTS")
                .size(13.0)
                .strong()
                .color(TEXT_HI),
        );
        ui.add_space(10.0);
        ui.label(
            RichText::new(format!(
                "{}  (Ctrl+Alt + Left/Right | Numpad*)",
                state.keyboard.selected_effect.description()
            ))
            .size(11.0)
            .color(TEXT_MID),
        );

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            toggle_button(ui, state, accent, actions);
        });
    });
}

fn toggle_button(
    ui: &mut egui::Ui,
    state: &AppState,
    accent: ThemeAccent,
    actions: &mut Vec<KeyboardAction>,
) {
    let is_off = state.keyboard.lighting_off;
    let (r, resp) = ui.allocate_exact_size(Vec2::new(96.0, 24.0), egui::Sense::click());
    let stop_col = Color32::from_rgb(239, 68, 68);
    let (btn_text, btn_col, btn_fill) = if is_off {
        ("TURN ON", accent.main, accent.dim)
    } else {
        ("TURN OFF", stop_col, Color32::from_rgb(56, 20, 24))
    };
    ui.painter().rect(
        r,
        4.0,
        btn_fill,
        Stroke::new(1.1_f32, btn_col),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        r.center(),
        egui::Align2::CENTER_CENTER,
        btn_text,
        FontId::monospace(10.0),
        TEXT_HI,
    );
    if resp.clicked() {
        actions.push(KeyboardAction::ToggleLighting);
    }
}

fn grid(
    ui: &mut egui::Ui,
    state: &mut AppState,
    accent: ThemeAccent,
    actions: &mut Vec<KeyboardAction>,
) {
    let mut iter = KeyboardEffectKind::ALL.into_iter();
    for row in 0..3 {
        ui.columns(3, |ecols| {
            for col in ecols.iter_mut() {
                if let Some(kind) = iter.next() {
                    effect_card(col, state, accent, actions, kind);
                }
            }
        });
        if row < 2 {
            ui.add_space(6.0);
        }
    }
}

fn effect_card(
    ui: &mut egui::Ui,
    state: &mut AppState,
    accent: ThemeAccent,
    actions: &mut Vec<KeyboardAction>,
    kind: KeyboardEffectKind,
) {
    let sel = state.keyboard.selected_effect == kind;
    let w = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 34.0), egui::Sense::click());
    let p = ui.painter();

    let fill = if sel {
        accent.dim
    } else if resp.hovered() {
        Color32::from_rgb(28, 32, 43)
    } else {
        BG_PANEL_ALT
    };
    let stroke = if sel {
        Stroke::new(1.2_f32, accent.main)
    } else if resp.hovered() {
        Stroke::new(1.0_f32, BORDER_BRIGHT)
    } else {
        Stroke::new(1.0_f32, BORDER_DIM)
    };
    p.rect(r, 4.0, fill, stroke, egui::StrokeKind::Inside);

    let icon_rect = Rect::from_min_size(
        Pos2::new(r.min.x + 10.0, r.center().y - 9.0),
        Vec2::splat(18.0),
    );
    let icon_col = if sel { accent.main } else { TEXT_MID };
    egui::Image::new(effect_icon(kind))
        .tint(icon_col)
        .paint_at(ui, icon_rect);

    ui.painter().text(
        Pos2::new(r.min.x + 36.0, r.center().y),
        egui::Align2::LEFT_CENTER,
        kind.label(),
        FontId::proportional(12.0),
        if sel { TEXT_HI } else { TEXT_MID },
    );
    ui.painter().circle_filled(
        Pos2::new(r.max.x - 10.0, r.center().y),
        3.0,
        if sel { accent.main } else { BORDER_DIM },
    );

    if resp.clicked() {
        state.keyboard.selected_effect = kind;
        state.keyboard.lighting_off = false;
        if kind == KeyboardEffectKind::Static {
            state.keyboard.effect_running = false;
            actions.push(KeyboardAction::ApplyStatic(state.keyboard.color));
        } else {
            state.keyboard.effect_running = true;
            actions.push(KeyboardAction::StartEffect(kind));
        }
    }
}
