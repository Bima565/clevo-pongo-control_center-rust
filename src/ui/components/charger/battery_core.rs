use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Shape, Stroke, Vec2};

use crate::state::{AppState, ChargeMode};
use crate::ui::components::common::{hud_header, hud_panel};
use crate::ui::{ThemeAccent, AMBER, BG_PANEL_ALT, BORDER_BRIGHT, EMERALD, TEXT_LOW};

pub fn battery_core_panel(
    ui: &mut egui::Ui,
    state: &AppState,
    accent: ThemeAccent,
    start_pct: u8,
    stop_pct: u8,
) {
    hud_panel(ui, accent, true, |ui| {
        let status = battery_status(state, stop_pct);
        hud_header(ui, accent, "BAT //", "ENERGY CORE", Some(status));

        ui.vertical_centered(|ui| {
            ui.add_space(6.0);
            let (canvas, _) = ui.allocate_exact_size(Vec2::new(340.0, 250.0), egui::Sense::hover());
            let p = ui.painter();

            let body_w = 128.0_f32;
            let body_x0 = canvas.center().x - body_w * 0.5;
            let body_x1 = canvas.center().x + body_w * 0.5;

            draw_battery_cap(p, canvas);
            let body = draw_battery_body(p, canvas, body_x0, body_x1, state.charger.battery_percent);
            draw_cells(p, body, state, accent, start_pct, stop_pct);
            draw_threshold_markers(p, body, state, accent, start_pct, stop_pct);
            draw_now_marker(p, body, state.charger.battery_percent);

            ui.add_space(12.0);
            draw_readouts(ui, state, accent, stop_pct);
            ui.add_space(6.0);
            draw_telemetry_label(ui, state);
        });
    });
}

fn battery_status(state: &AppState, stop_pct: u8) -> &'static str {
    if state.charger.is_plugged_in {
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
    }
}

fn draw_battery_cap(p: &egui::Painter, canvas: Rect) {
    let cap = Rect::from_min_size(
        Pos2::new(canvas.center().x - 24.0, canvas.min.y + 2.0),
        Vec2::new(48.0, 10.0),
    );
    p.rect_filled(cap, 3.0, BORDER_BRIGHT);
}

fn draw_battery_body(p: &egui::Painter, canvas: Rect, body_x0: f32, body_x1: f32, pct: u8) -> Rect {
    let body = Rect::from_min_max(
        Pos2::new(body_x0, canvas.min.y + 15.0),
        Pos2::new(body_x1, canvas.max.y - 6.0),
    );
    let frame_col = if pct <= 20 { AMBER } else { EMERALD };
    p.rect(
        body,
        8.0,
        Color32::from_rgb(12, 14, 19),
        Stroke::new(1.8_f32, frame_col),
        egui::StrokeKind::Inside,
    );
    body
}

fn draw_cells(
    p: &egui::Painter,
    body: Rect,
    state: &AppState,
    accent: ThemeAccent,
    start_pct: u8,
    stop_pct: u8,
) {
    let inner = body.shrink(11.0);
    let cells = 10usize;
    let gap = 4.5_f32;
    let cell_h = (inner.height() - gap * (cells as f32 - 1.0)) / cells as f32;
    let cur_pct = state.charger.battery_percent;

    for i in 0..cells {
        let from_bottom = cells - 1 - i;
        let band_low = (from_bottom * 10) as u8;
        let band_mid = band_low + 5;
        let y = inner.min.y + i as f32 * (cell_h + gap);
        let crect = Rect::from_min_size(
            Pos2::new(inner.min.x, y),
            Vec2::new(inner.width(), cell_h),
        );

        let (fill_col, stroke) = if band_mid > stop_pct {
            (
                Color32::from_rgb(36, 40, 50),
                Stroke::new(0.8_f32, Color32::from_rgb(56, 62, 76)),
            )
        } else if band_mid > start_pct && state.charger.mode != ChargeMode::Maximum {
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
            (
                Color32::from_rgba_unmultiplied(52, 211, 153, 200),
                Stroke::NONE,
            )
        } else {
            (BG_PANEL_ALT, Stroke::NONE)
        };

        p.rect(crect, 3.0, fill_col, stroke, egui::StrokeKind::Inside);
    }
}

fn draw_threshold_markers(
    p: &egui::Painter,
    body: Rect,
    state: &AppState,
    accent: ThemeAccent,
    start_pct: u8,
    stop_pct: u8,
) {
    let inner = body.shrink(11.0);
    let pct_to_y = |pct: u8| -> f32 { inner.max.y - inner.height() * (pct as f32 / 100.0) };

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
        let label_y = if (start_y - stop_y).abs() < 15.0 {
            stop_y + 15.0
        } else {
            start_y
        };
        p.line_segment(
            [Pos2::new(body.max.x + 2.0, start_y), Pos2::new(body.max.x + 12.0, start_y)],
            Stroke::new(1.4_f32, crate::ui::TEXT_MID),
        );
        p.text(
            Pos2::new(body.max.x + 16.0, label_y),
            egui::Align2::LEFT_CENTER,
            format!("START {start_pct}%"),
            FontId::monospace(9.5),
            crate::ui::TEXT_MID,
        );
    }
}

fn draw_now_marker(p: &egui::Painter, body: Rect, cur_pct: u8) {
    let inner = body.shrink(11.0);
    let now_y = inner.max.y - inner.height() * (cur_pct as f32 / 100.0);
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
}

fn draw_readouts(ui: &mut egui::Ui, state: &AppState, accent: ThemeAccent, stop_pct: u8) {
    ui.columns(2, |scols| {
        scols[0].vertical_centered(|ui| {
            ui.label(
                RichText::new("CURRENT BATTERY")
                    .monospace()
                    .size(9.5)
                    .color(TEXT_LOW),
            );
            ui.label(
                RichText::new(format!("{}%", state.charger.battery_percent))
                    .monospace()
                    .size(28.0)
                    .strong()
                    .color(EMERALD),
            );
        });
        scols[1].vertical_centered(|ui| {
            ui.label(
                RichText::new("CHARGE LIMIT")
                    .monospace()
                    .size(9.5)
                    .color(TEXT_LOW),
            );
            ui.label(
                RichText::new(format!("{stop_pct}%"))
                    .monospace()
                    .size(28.0)
                    .strong()
                    .color(accent.main),
            );
        });
    });
}

fn draw_telemetry_label(ui: &mut egui::Ui, state: &AppState) {
    let telemetry_txt = if state.system_monitor_connected {
        "BATTERY TELEMETRY // LIVE"
    } else {
        "BATTERY TELEMETRY // CONNECTING"
    };
    ui.label(
        RichText::new(telemetry_txt)
            .monospace()
            .size(9.5)
            .color(if state.system_monitor_connected {
                EMERALD
            } else {
                TEXT_LOW
            }),
    );
}
