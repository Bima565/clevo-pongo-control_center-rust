use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke, Vec2};

use crate::state::AppState;
use crate::ui::components::common::{hud_header, hud_panel};
use crate::ui::{display_font, ThemeAccent, BG_PANEL_ALT, BORDER_DIM, CYBER_ICE, TEXT_HI, TEXT_MID};

const DOWN_COLOR: Color32 = CYBER_ICE;
const UP_COLOR: Color32 = Color32::from_rgb(251, 191, 36);

/// Network telemetry: live throughput plus a rolling area graph.
pub fn vram_usage_panel(ui: &mut egui::Ui, state: &AppState, accent: ThemeAccent) {
    let down = state.network_down_mbps;
    let up = state.network_up_mbps;
    let peak = state
        .network_down_history
        .iter()
        .chain(state.network_up_history.iter())
        .copied()
        .fold(down.max(up), f32::max);
    let scale = graph_scale(peak);

    hud_panel(ui, accent, false, |ui| {
        hud_header(ui, accent, "NET //", "NETWORK TELEMETRY", Some("Mbps"));

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(format!("{down:.2} Mbps"))
                        .font(display_font(16.0))
                        .strong()
                        .color(TEXT_HI),
                );
                ui.add_space(2.0);
                ui.label(
                    RichText::new("DOWNLOAD // ACTIVE ADAPTERS")
                        .monospace()
                        .size(9.0)
                        .color(TEXT_MID),
                );
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{up:.2} Mbps"))
                        .font(display_font(22.0))
                        .strong()
                        .color(UP_COLOR),
                );
            });
        });

        ui.add_space(8.0);
        let w = ui.available_width();
        let h = 54.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, 3.0, BG_PANEL_ALT);
        p.rect_stroke(
            rect,
            3.0,
            Stroke::new(1.0_f32, BORDER_DIM),
            egui::StrokeKind::Inside,
        );

        let inner = rect.shrink(4.0);
        grid_lines(p, inner);
        area_graph(p, inner, &state.network_down_history, scale, DOWN_COLOR);
        area_graph(p, inner, &state.network_up_history, scale, UP_COLOR);

        p.text(
            Pos2::new(inner.max.x - 4.0, inner.min.y + 2.0),
            egui::Align2::RIGHT_TOP,
            format!("MAX {scale:.1}"),
            egui::FontId::monospace(8.5),
            TEXT_MID,
        );
    });
}

/// Round the graph ceiling to a readable step so the scale is stable.
fn graph_scale(peak: f32) -> f32 {
    let steps = [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0, 1000.0];
    steps
        .into_iter()
        .find(|step| peak <= *step)
        .unwrap_or(1000.0)
}

fn grid_lines(p: &egui::Painter, rect: Rect) {
    let stroke = Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(120, 130, 150, 30));
    for i in 1..4 {
        let y = rect.min.y + rect.height() * (i as f32 / 4.0);
        p.line_segment([Pos2::new(rect.min.x, y), Pos2::new(rect.max.x, y)], stroke);
    }
    for i in 1..6 {
        let x = rect.min.x + rect.width() * (i as f32 / 6.0);
        p.line_segment([Pos2::new(x, rect.min.y), Pos2::new(x, rect.max.y)], stroke);
    }
}

fn area_graph(p: &egui::Painter, rect: Rect, history: &[f32], scale: f32, color: Color32) {
    if history.len() < 2 || rect.width() <= 0.0 {
        return;
    }
    let step = rect.width() / (history.len() - 1) as f32;
    let points: Vec<Pos2> = history
        .iter()
        .enumerate()
        .map(|(i, value)| {
            let y = rect.max.y - (value / scale).clamp(0.0, 1.0) * rect.height();
            Pos2::new(rect.min.x + step * i as f32, y)
        })
        .collect();

    let mut fill = points.clone();
    fill.push(Pos2::new(rect.max.x, rect.max.y));
    fill.push(Pos2::new(rect.min.x, rect.max.y));
    p.add(egui::Shape::convex_polygon(
        fill,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 28),
        Stroke::NONE,
    ));
    p.add(egui::Shape::line(
        points,
        Stroke::new(1.4_f32, color),
    ));
}
