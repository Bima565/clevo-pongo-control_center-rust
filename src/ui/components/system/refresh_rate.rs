use eframe::egui::{self, Color32, FontId, Pos2, RichText, Stroke, Vec2};

use crate::state::AppState;
use crate::ui::components::common::{hud_header, hud_panel};
use crate::ui::{
    display_font, ThemeAccent, BG_PANEL_ALT, BORDER_BRIGHT, BORDER_DIM, TEXT_HI, TEXT_MID,
};

pub fn refresh_rate_panel(ui: &mut egui::Ui, state: &AppState, accent: ThemeAccent) -> Option<u32> {
    let mut action_hz = None;
    hud_panel(ui, accent, false, |ui| {
        let current_hz = state.display_refresh_hz;
        hud_header(
            ui,
            accent,
            "DISP //",
            "REFRESH RATE",
            Some(&format!("ACTIVE {} HZ", current_hz)),
        );

        ui.horizontal(|ui| {
            current_rate_readout(ui, accent, current_hz);
            ui.add_space(16.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("OUTPUT MODE")
                        .monospace()
                        .size(9.5)
                        .color(TEXT_MID),
                );
                ui.add_space(6.0);
                ui.columns(2, |hcols| {
                    if refresh_rate_button(&mut hcols[0], accent, 60, "POWER SAVER", current_hz == 60)
                    {
                        action_hz = Some(60);
                    }
                    if refresh_rate_button(
                        &mut hcols[1],
                        accent,
                        144,
                        "SMOOTH GAMING",
                        current_hz == 144,
                    ) {
                        action_hz = Some(144);
                    }
                });
                ui.add_space(8.0);
                let (label, color) = if current_hz >= 144 {
                    ("HIGH REFRESH  //  SMOOTH MOTION ACTIVE", accent.main)
                } else {
                    ("STANDARD REFRESH  //  POWER SAVER ACTIVE", TEXT_MID)
                };
                ui.label(RichText::new(label).monospace().size(9.0).color(color));
            });
        });
    });
    action_hz
}

fn current_rate_readout(ui: &mut egui::Ui, accent: ThemeAccent, current_hz: u32) {
    ui.vertical(|ui| {
        ui.label(
            RichText::new("CURRENT RATE")
                .monospace()
                .size(9.5)
                .color(TEXT_MID),
        );
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("{current_hz}"))
                    .font(display_font(32.0))
                    .strong()
                    .color(TEXT_HI),
            );
            ui.label(
                RichText::new("HZ")
                    .font(display_font(13.0))
                    .strong()
                    .color(accent.main),
            );
        });
        ui.add_space(4.0);
        let mode_text = if current_hz >= 144 { "GAMING" } else { "ECO" };
        ui.label(
            RichText::new(mode_text)
                .monospace()
                .size(9.5)
                .color(accent.main),
        );
    });
}

fn refresh_rate_button(
    ui: &mut egui::Ui,
    accent: ThemeAccent,
    hz: u32,
    subtitle: &str,
    active: bool,
) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 58.0), egui::Sense::click());
    let p = ui.painter();

    let fill = if active {
        accent.dim
    } else if resp.hovered() {
        Color32::from_rgb(28, 32, 43)
    } else {
        BG_PANEL_ALT
    };
    let border = if active {
        Stroke::new(1.3_f32, accent.main)
    } else if resp.hovered() {
        Stroke::new(1.0_f32, BORDER_BRIGHT)
    } else {
        Stroke::new(1.0_f32, BORDER_DIM)
    };

    p.rect(rect, 6.0, fill, border, egui::StrokeKind::Inside);
    p.circle_filled(
        Pos2::new(rect.max.x - 10.0, rect.min.y + 10.0),
        3.0,
        if active { accent.main } else { BORDER_DIM },
    );
    p.text(
        Pos2::new(rect.min.x + 12.0, rect.min.y + 18.0),
        egui::Align2::LEFT_CENTER,
        format!("{hz} HZ"),
        display_font(15.0),
        if active { TEXT_HI } else { TEXT_MID },
    );
    p.text(
        Pos2::new(rect.min.x + 12.0, rect.max.y - 12.0),
        egui::Align2::LEFT_CENTER,
        subtitle,
        FontId::monospace(8.5),
        if active { accent.main } else { TEXT_MID },
    );

    resp.clicked()
}
