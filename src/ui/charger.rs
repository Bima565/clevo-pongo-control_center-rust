use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Shape, Stroke, Vec2};

use crate::state::{AppState, ChargeMode};
use crate::ui::{
    hud_header, hud_panel, ThemeAccent, AMBER, BG_PANEL_ALT, BORDER_BRIGHT, BORDER_DIM, EMERALD,
    TEXT_HI, TEXT_LOW, TEXT_MID,
};

pub fn render(ui: &mut egui::Ui, state: &mut AppState, accent: ThemeAccent) {
    let (start_pct, stop_pct) = match state.charger.mode {
        ChargeMode::Maximum => (95u8, 100u8),
        ChargeMode::Recommended => (70u8, 80u8),
        ChargeMode::Custom => (state.charger.custom_start, state.charger.custom_stop),
    };

    ui.columns(2, |cols| {
        // Left: Segmented Energy Core Battery HUD
        hud_panel(&mut cols[0], accent, true, |ui| {
            let status = if state.charger.is_plugged_in {
                if state.charger.is_charging {
                    "AC // CHARGING"
                } else if state.charger.battery_percent >= 100 {
                    "AC // FULL"
                } else if state.charger.battery_percent >= stop_pct {
                    "AC // CAPPED"
                } else {
                    "AC // STANDBY"
                }
            } else {
                "DC // BATTERY"
            };
            hud_header(ui, accent, "BAT //", "ENERGY CORE", Some(status));

            ui.vertical_centered(|ui| {
                ui.add_space(6.0);

                // Allocate wider canvas so left NOW% pointer & right START/STOP labels fit cleanly
                let (canvas, _) =
                    ui.allocate_exact_size(Vec2::new(340.0, 250.0), egui::Sense::hover());
                let p = ui.painter();

                let body_w = 128.0_f32;
                let body_x0 = canvas.center().x - body_w * 0.5;
                let body_x1 = canvas.center().x + body_w * 0.5;

                // Top battery terminal cap
                let cap = Rect::from_min_size(
                    Pos2::new(canvas.center().x - 24.0, canvas.min.y + 2.0),
                    Vec2::new(48.0, 10.0),
                );
                p.rect_filled(cap, 3.0, BORDER_BRIGHT);

                // Core housing
                let body = Rect::from_min_max(
                    Pos2::new(body_x0, canvas.min.y + 15.0),
                    Pos2::new(body_x1, canvas.max.y - 6.0),
                );
                let frame_col = if state.charger.battery_percent <= 20 {
                    AMBER
                } else {
                    EMERALD
                };
                p.rect(
                    body,
                    8.0,
                    Color32::from_rgb(12, 14, 19),
                    Stroke::new(1.8_f32, frame_col),
                    egui::StrokeKind::Inside,
                );

                // 10 segmented cells (each cell represents a 10% band: cell_top = 10, 20, ..., 100)
                let inner = body.shrink(11.0);
                let cells = 10usize;
                let gap = 4.5_f32;
                let cell_h = (inner.height() - gap * (cells as f32 - 1.0)) / cells as f32;
                let cur_pct = state.charger.battery_percent;

                for i in 0..cells {
                    let from_bottom = cells - 1 - i; // 0 = 0..10%, 9 = 90..100%
                    let band_low = (from_bottom * 10) as u8;
                    let band_mid = band_low + 5;
                    let y = inner.min.y + i as f32 * (cell_h + gap);
                    let crect = Rect::from_min_size(
                        Pos2::new(inner.min.x, y),
                        Vec2::new(inner.width(), cell_h),
                    );

                    // 1) Above STOP threshold -> locked/greyed out
                    // 2) Inside [START, STOP] window -> accent highlight (lit if filled, dim if not yet filled)
                    // 3) Below START -> emerald if filled by current battery, dark empty if not
                    let (fill_col, stroke) = if band_mid > stop_pct {
                        // Locked / capped off zone (grey)
                        (
                            Color32::from_rgb(36, 40, 50),
                            Stroke::new(0.8_f32, Color32::from_rgb(56, 62, 76)),
                        )
                    } else if band_mid > start_pct && state.charger.mode != ChargeMode::Maximum {
                        // Charge stop-window band (between START and STOP)
                        if cur_pct > band_low {
                            (
                                Color32::from_rgba_unmultiplied(
                                    accent.main.r(),
                                    accent.main.g(),
                                    accent.main.b(),
                                    195,
                                ),
                                Stroke::NONE,
                            )
                        } else {
                            (
                                Color32::from_rgba_unmultiplied(
                                    accent.main.r(),
                                    accent.main.g(),
                                    accent.main.b(),
                                    45,
                                ),
                                Stroke::new(0.8_f32, accent.border),
                            )
                        }
                    } else if cur_pct > band_low {
                        // Active filled battery cell below START
                        (
                            Color32::from_rgba_unmultiplied(52, 211, 153, 200),
                            Stroke::NONE,
                        )
                    } else {
                        // Empty cell below current charge
                        (BG_PANEL_ALT, Stroke::NONE)
                    };

                    p.rect(crect, 3.0, fill_col, stroke, egui::StrokeKind::Inside);
                }

                // Helper to convert percentage (0..=100) to Y position on inner battery
                let pct_to_y = |pct: u8| -> f32 {
                    inner.max.y - inner.height() * (pct as f32 / 100.0)
                };

                // RIGHT SIDE MARKERS: STOP AT & START UNDER
                let stop_y = pct_to_y(stop_pct);
                p.line_segment(
                    [Pos2::new(body.min.x - 4.0, stop_y), Pos2::new(body.max.x + 12.0, stop_y)],
                    Stroke::new(1.8_f32, accent.main),
                );
                p.text(
                    Pos2::new(body.max.x + 16.0, stop_y),
                    egui::Align2::LEFT_CENTER,
                    format!("STOP {stop_pct}%"),
                    FontId::monospace(10.0),
                    accent.main,
                );

                if state.charger.mode != ChargeMode::Maximum {
                    let start_y = pct_to_y(start_pct);
                    // Avoid overlapping text if start and stop are very close
                    let label_y = if (start_y - stop_y).abs() < 15.0 {
                        stop_y + 15.0
                    } else {
                        start_y
                    };
                    p.line_segment(
                        [Pos2::new(body.max.x + 2.0, start_y), Pos2::new(body.max.x + 12.0, start_y)],
                        Stroke::new(1.4_f32, TEXT_MID),
                    );
                    p.text(
                        Pos2::new(body.max.x + 16.0, label_y),
                        egui::Align2::LEFT_CENTER,
                        format!("START {start_pct}%"),
                        FontId::monospace(9.5),
                        TEXT_MID,
                    );
                }

                // LEFT SIDE MARKER: LIVE CURRENT BATTERY LEVEL (NOW %)
                let now_y = pct_to_y(cur_pct);
                let tip = Pos2::new(body.min.x - 5.0, now_y);
                p.add(Shape::convex_polygon(
                    vec![
                        tip,
                        Pos2::new(tip.x - 7.0, tip.y - 4.5),
                        Pos2::new(tip.x - 7.0, tip.y + 4.5),
                    ],
                    EMERALD,
                    Stroke::NONE,
                ));
                p.text(
                    Pos2::new(tip.x - 11.0, now_y),
                    egui::Align2::RIGHT_CENTER,
                    format!("NOW {cur_pct}%"),
                    FontId::monospace(10.5),
                    EMERALD,
                );

                ui.add_space(12.0);

                // Dual Telemetry Readout: CURRENT vs CHARGE LIMIT
                ui.columns(2, |scols| {
                    scols[0].vertical_centered(|ui| {
                        ui.label(RichText::new("CURRENT BATTERY").monospace().size(9.5).color(TEXT_LOW));
                        ui.label(
                            RichText::new(format!("{}%", state.charger.battery_percent))
                                .monospace()
                                .size(28.0)
                                .strong()
                                .color(EMERALD),
                        );
                    });
                    scols[1].vertical_centered(|ui| {
                        ui.label(RichText::new("CHARGE LIMIT").monospace().size(9.5).color(TEXT_LOW));
                        ui.label(
                            RichText::new(format!("{stop_pct}%"))
                                .monospace()
                                .size(28.0)
                                .strong()
                                .color(accent.main),
                        );
                    });
                });

                ui.add_space(6.0);
                let telemetry_txt = if state.system_monitor_connected {
                    "BATTERY TELEMETRY // LIVE"
                } else {
                    "BATTERY TELEMETRY // CONNECTING"
                };
                ui.label(
                    RichText::new(telemetry_txt)
                        .monospace()
                        .size(9.5)
                        .color(if state.system_monitor_connected { EMERALD } else { TEXT_LOW }),
                );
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

            ui.add_space(14.0);
            // Compact color legend so the 3 battery zones are immediately clear
            ui.horizontal_wrapped(|ui| {
                legend_chip(ui, EMERALD, "Active Charge");
                ui.add_space(10.0);
                legend_chip(ui, accent.main, "Start-Stop Window");
                ui.add_space(10.0);
                legend_chip(ui, Color32::from_rgb(56, 62, 76), "Capped (Locked)");
            });
        });
    });
}

fn legend_chip(ui: &mut egui::Ui, color: Color32, text: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(9.0), egui::Sense::hover());
        ui.painter().rect_filled(r, 2.0, color);
        ui.label(RichText::new(text).size(10.5).color(TEXT_MID));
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
