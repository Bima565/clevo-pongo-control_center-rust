use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Stroke, Vec2};

use crate::state::{AppState, ChargeMode};
use crate::ui::components::common::{hud_header, hud_panel};
use crate::ui::{ThemeAccent, BG_PANEL_ALT, BORDER_BRIGHT, BORDER_DIM, EMERALD, TEXT_HI, TEXT_LOW, TEXT_MID};

pub fn charge_policy_panel(ui: &mut egui::Ui, state: &mut AppState, accent: ThemeAccent) {
    hud_panel(ui, accent, false, |ui| {
        hud_header(ui, accent, "POL //", "FLEXICHARGER POLICY", Some("3 PROFILES"));

        charge_card(
            ui, accent, state.charger.mode == ChargeMode::Maximum,
            "01", "MAXIMUM CHARGE",
            "Always charge to 100% for maximum unplugged runtime.",
            || state.charger.mode = ChargeMode::Maximum,
        );
        ui.add_space(10.0);

        charge_card(
            ui, accent, state.charger.mode == ChargeMode::Recommended,
            "02", "RECOMMENDED (70% - 80%)",
            "Start charging below 70% and stop at 80% to extend cell health.",
            || state.charger.mode = ChargeMode::Recommended,
        );
        ui.add_space(10.0);

        charge_card(
            ui, accent, state.charger.mode == ChargeMode::Custom,
            "03", "CUSTOM THRESHOLD",
            "Set custom start and stop charge percentage limits.",
            || state.charger.mode = ChargeMode::Custom,
        );

        ui.add_space(14.0);
        custom_threshold_inputs(ui, state);

        ui.add_space(14.0);
        policy_legend(ui, accent);
    });
}

fn custom_threshold_inputs(ui: &mut egui::Ui, state: &mut AppState) {
    ui.add_enabled_ui(state.charger.mode == ChargeMode::Custom, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("START UNDER").monospace().size(11.0).color(TEXT_MID));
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
            ui.label(RichText::new("STOP AT").monospace().size(11.0).color(TEXT_MID));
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
}

fn policy_legend(ui: &mut egui::Ui, accent: ThemeAccent) {
    ui.horizontal_wrapped(|ui| {
        legend_chip(ui, EMERALD, "Active Charge");
        ui.add_space(10.0);
        legend_chip(ui, accent.main, "Start-Stop Window");
        ui.add_space(10.0);
        legend_chip(ui, Color32::from_rgb(56, 62, 76), "Capped (Locked)");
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
