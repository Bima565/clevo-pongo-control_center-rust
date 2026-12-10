use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Stroke, Vec2};

use crate::state::AppState;
use crate::ui::components::common::{hud_header, hud_panel};
use crate::ui::{ThemeAccent, BG_PANEL_ALT, BORDER_BRIGHT, BORDER_DIM, EMERALD, TEXT_HI, TEXT_MID};

/// User intent from the startup panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupRequest {
    ToggleApplyOnStartup(bool),
    ApplyNow,
    SaveNow,
}

pub fn startup_apply_panel(
    ui: &mut egui::Ui,
    state: &mut AppState,
    accent: ThemeAccent,
) -> Option<StartupRequest> {
    let mut request = None;
    hud_panel(ui, accent, false, |ui| {
        hud_header(
            ui,
            accent,
            "BOOT //",
            "STARTUP & PERSISTENCE",
            Some(if state.apply_on_startup {
                "AUTO APPLY ON"
            } else {
                "AUTO APPLY OFF"
            }),
        );

        if startup_switch(ui, accent, state.apply_on_startup) {
            state.apply_on_startup = !state.apply_on_startup;
            request = Some(StartupRequest::ToggleApplyOnStartup(state.apply_on_startup));
        }

        ui.add_space(10.0);
        ui.label(
            RichText::new(
                "When enabled, a Windows logon task (highest privileges) starts this app at boot \
                 and re-applies saved power and fan profiles, supported EC switches, charge \
                 limits, Windows power plan, airplane mode and blue-light settings. This replaces \
                 firmware persistence, which the EC Profile API does not support.",
            )
            .size(10.5)
            .color(TEXT_MID),
        );

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if action_button(ui, accent, "APPLY NOW", true) {
                request = Some(StartupRequest::ApplyNow);
            }
            ui.add_space(8.0);
            if action_button(ui, accent, "SAVE PROFILE", false) {
                request = Some(StartupRequest::SaveNow);
            }
        });

        ui.add_space(10.0);
        let (last, color) = if state.last_apply_ok {
            ("LAST APPLY // SUCCESS", EMERALD)
        } else if state.last_apply_error.is_some() {
            ("LAST APPLY // PARTIAL", Color32::from_rgb(251, 191, 36))
        } else {
            ("LAST APPLY // NEVER", TEXT_MID)
        };
        let resp = ui.label(RichText::new(last).monospace().size(9.0).color(color));
        if let Some(err) = &state.last_apply_error {
            resp.on_hover_text(err);
        }
    });
    request
}

fn startup_switch(ui: &mut egui::Ui, accent: ThemeAccent, on: bool) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 44.0), egui::Sense::click());
    let p = ui.painter();

    let fill = if on { accent.dim } else { BG_PANEL_ALT };
    let border = if on {
        Stroke::new(1.3_f32, accent.main)
    } else if resp.hovered() {
        Stroke::new(1.0_f32, BORDER_BRIGHT)
    } else {
        Stroke::new(1.0_f32, BORDER_DIM)
    };
    p.rect(rect, 6.0, fill, border, egui::StrokeKind::Inside);

    p.text(
        Pos2::new(rect.min.x + 12.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        "APPLY ON STARTUP",
        FontId::monospace(11.5),
        if on { TEXT_HI } else { TEXT_MID },
    );

    let track = Rect::from_min_size(
        Pos2::new(rect.max.x - 58.0, rect.center().y - 9.0),
        Vec2::new(46.0, 18.0),
    );
    p.rect_filled(track, 9.0, if on { accent.main } else { Color32::from_rgb(40, 44, 56) });
    let knob_x = if on { track.max.x - 9.0 } else { track.min.x + 9.0 };
    p.circle_filled(
        Pos2::new(knob_x, track.center().y),
        7.0,
        if on { Color32::from_rgb(12, 14, 20) } else { TEXT_MID },
    );

    resp.clicked()
}

fn action_button(ui: &mut egui::Ui, accent: ThemeAccent, label: &str, primary: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(150.0, 34.0), egui::Sense::click());
    let p = ui.painter();
    let fill = if primary {
        accent.dim
    } else if resp.hovered() {
        BG_PANEL_ALT
    } else {
        BG_PANEL_ALT
    };
    let border = if primary {
        Stroke::new(1.2_f32, accent.main)
    } else {
        Stroke::new(1.0_f32, BORDER_DIM)
    };
    p.rect(rect, 5.0, fill, border, egui::StrokeKind::Inside);
    p.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        FontId::monospace(11.0),
        if primary { TEXT_HI } else { TEXT_MID },
    );
    resp.clicked()
}
