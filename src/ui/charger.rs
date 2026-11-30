use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Stroke, Vec2};

use crate::state::{AppState, ChargeMode};
use crate::ui::{
    hud_header, hud_panel, ThemeAccent, BG_PANEL_ALT, BORDER_BRIGHT, BORDER_DIM, EMERALD, TEXT_HI,
    TEXT_LOW, TEXT_MID,
};

pub fn render(ui: &mut egui::Ui, state: &mut AppState, accent: ThemeAccent) {
    ui.columns(2, |cols| {
        // Left: Segmented Energy Core Battery HUD
        hud_panel(&mut cols[0], accent, true, |ui| {
            let status = if state.charger.is_plugged_in {
                "AC // ONLINE"
            } else {
                "DC // BATTERY"
            };
            hud_header(ui, accent, "BAT //", "ENERGY CORE", Some(status));

            ui.vertical_centered(|ui| {
                ui.add_space(10.0);

                let (outer, _) =
                    ui.allocate_exact_size(Vec2::new(150.0, 260.0), egui::Sense::hover());
                let p = ui.painter();

                let cap = Rect::from_min_size(
                    Pos2::new(outer.center().x - 28.0, outer.min.y),
                    Vec2::new(56.0, 12.0),
                );
                p.rect_filled(cap, 3.0, BORDER_BRIGHT);

                let body = Rect::from_min_max(Pos2::new(outer.min.x, outer.min.y + 16.0), outer.max);
                p.rect(
                    body,
                    8.0,
                    Color32::from_rgb(12, 14, 19),
                    Stroke::new(1.8_f32, EMERALD),
                    egui::StrokeKind::Inside,
                );

                let inner = body.shrink(12.0);
                let cells = 10usize;
                let gap = 5.0_f32;
                let cell_h = (inner.height() - gap * (cells as f32 - 1.0)) / cells as f32;
                let lit_cells =
                    ((state.charger.battery_percent as f32 / 100.0) * cells as f32).round() as usize;

                for i in 0..cells {
                    let from_bottom = cells - 1 - i;
                    let y = inner.min.y + i as f32 * (cell_h + gap);
                    let crect = Rect::from_min_size(
                        Pos2::new(inner.min.x, y),
                        Vec2::new(inner.width(), cell_h),
                    );
                    let col = if from_bottom < lit_cells {
                        Color32::from_rgba_unmultiplied(52, 211, 153, 190)
                    } else {
                        BG_PANEL_ALT
                    };
                    p.rect_filled(crect, 3.0, col);
                }

                // Target stop threshold laser line tinted with active profile accent
                let stop_pct = match state.charger.mode {
                    ChargeMode::Maximum => 100,
                    ChargeMode::Recommended => 80,
                    ChargeMode::Custom => state.charger.custom_stop,
                };
                let stop_y = inner.max.y - inner.height() * (stop_pct as f32 / 100.0);
                p.line_segment(
                    [
                        Pos2::new(body.min.x - 10.0, stop_y),
                        Pos2::new(body.max.x + 10.0, stop_y),
                    ],
                    Stroke::new(2.0_f32, accent.main),
                );
                p.text(
                    Pos2::new(body.max.x + 14.0, stop_y),
                    egui::Align2::LEFT_CENTER,
                    format!("CAP {stop_pct}%"),
                    FontId::monospace(10.0),
                    accent.main,
                );

                ui.add_space(16.0);
                ui.label(
                    RichText::new(format!("{}%", state.charger.battery_percent))
                        .monospace()
                        .size(34.0)
                        .strong()
                        .color(TEXT_HI),
                );
                let summary = match state.charger.mode {
                    ChargeMode::Maximum => "FULL CAPACITY MODE (100%)".to_string(),
                    ChargeMode::Recommended => "LONGEVITY GUARD (START <70% / STOP 80%)".to_string(),
                    ChargeMode::Custom => format!(
                        "CUSTOM WINDOW (START <{}% / STOP {}%)",
                        state.charger.custom_start, state.charger.custom_stop
                    ),
                };
                ui.label(RichText::new(summary).monospace().size(10.5).color(accent.main));
                ui.add_space(10.0);
            });
        });

        // Right: Charge Policy Switchboard
        hud_panel(&mut cols[1], accent, false, |ui| {
            hud_header(ui, accent, "POL //", "FLEXICHARGER POLICY", Some("3 PROFILES"));

            charge_card(
                ui,
                accent,
                state.charger.mode == ChargeMode::Maximum,
                "01",
                "MAXIMUM CHARGE",
                "Always charge to 100% for maximum unplugged runtime.",
                || state.charger.mode = ChargeMode::Maximum,
            );

            ui.add_space(10.0);

            charge_card(
                ui,
                accent,
                state.charger.mode == ChargeMode::Recommended,
                "02",
                "RECOMMENDED (70% - 80%)",
                "Start charging below 70% and stop at 80% to extend cell health.",
                || state.charger.mode = ChargeMode::Recommended,
            );

            ui.add_space(10.0);

            charge_card(
                ui,
                accent,
                state.charger.mode == ChargeMode::Custom,
                "03",
                "CUSTOM THRESHOLD",
                "Set custom start and stop charge percentage limits.",
                || state.charger.mode = ChargeMode::Custom,
            );

            ui.add_space(14.0);
            ui.add_enabled_ui(state.charger.mode == ChargeMode::Custom, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("START UNDER")
                            .monospace()
                            .size(11.0)
                            .color(TEXT_MID),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(
                            egui::DragValue::new(&mut state.charger.custom_start)
                                .range(40..=95)
                                .suffix("%"),
                        );
                    });
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("STOP AT")
                            .monospace()
                            .size(11.0)
                            .color(TEXT_MID),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(
                            egui::DragValue::new(&mut state.charger.custom_stop)
                                .range(50..=100)
                                .suffix("%"),
                        );
                    });
                });
                if state.charger.custom_start >= state.charger.custom_stop {
                    state.charger.custom_start = state.charger.custom_stop.saturating_sub(5);
                }
            });
        });
    });
}

fn charge_card(
    ui: &mut egui::Ui,
    accent: ThemeAccent,
    selected: bool,
    idx: &str,
    title: &str,
    desc: &str,
    on_click: impl FnOnce(),
) {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 78.0), egui::Sense::click());
    let p = ui.painter();

    let fill = if selected {
        accent.dim
    } else if resp.hovered() {
        Color32::from_rgb(28, 32, 43)
    } else {
        BG_PANEL_ALT
    };
    let stroke = if selected {
        Stroke::new(1.4_f32, accent.main)
    } else if resp.hovered() {
        Stroke::new(1.0_f32, BORDER_BRIGHT)
    } else {
        Stroke::new(1.0_f32, BORDER_DIM)
    };

    p.rect(rect, 6.0, fill, stroke, egui::StrokeKind::Inside);

    let bar = Rect::from_min_size(
        Pos2::new(rect.min.x + 6.0, rect.min.y + 12.0),
        Vec2::new(4.0, rect.height() - 24.0),
    );
    p.rect_filled(bar, 2.0, if selected { accent.main } else { BORDER_DIM });

    p.text(
        Pos2::new(rect.min.x + 20.0, rect.min.y + 22.0),
        egui::Align2::LEFT_CENTER,
        format!("{idx} // {title}"),
        FontId::monospace(12.5),
        if selected { TEXT_HI } else { TEXT_MID },
    );

    p.text(
        Pos2::new(rect.min.x + 20.0, rect.min.y + 48.0),
        egui::Align2::LEFT_CENTER,
        desc,
        FontId::proportional(11.5),
        if selected { TEXT_MID } else { TEXT_LOW },
    );

    if resp.clicked() {
        on_click();
    }
}
