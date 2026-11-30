use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Stroke, Vec2};

use crate::state::AppState;
use crate::ui::{
    hud_header, hud_panel, ACCENT, ACCENT_DIM, BG_PANEL_ALT, BORDER_BRIGHT, BORDER_DIM, TEXT_HI,
    TEXT_LOW, TEXT_MID,
};

const SWATCHES: [[u8; 3]; 12] = [
    [255, 59, 92],   // Crimson
    [255, 115, 29],  // Orange
    [251, 191, 36],  // Amber
    [163, 230, 53],  // Lime
    [34, 197, 94],   // Emerald
    [20, 184, 166],  // Teal
    [56, 189, 248],  // Ice Blue
    [59, 130, 246],  // Cobalt
    [139, 92, 246],  // Violet
    [217, 70, 239],  // Magenta
    [244, 114, 182], // Rose
    [245, 247, 252], // Pure White
];

pub fn render(ui: &mut egui::Ui, state: &mut AppState) {
    // 1. Hero Keyboard Deck Chassis with underglow aura
    hud_panel(ui, true, |ui| {
        let glow = state.keyboard.preview_color();
        let hex = format!(
            "#{:02X}{:02X}{:02X}  //  LVL {}/4",
            state.keyboard.color[0],
            state.keyboard.color[1],
            state.keyboard.color[2],
            state.keyboard.brightness
        );
        hud_header(ui, "RGB //", "SINGLE-ZONE ILLUMINATION DECK", Some(&hex));

        let avail_w = ui.available_width();
        let (deck_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 200.0), egui::Sense::hover());
        let p = ui.painter();

        // Outer neon underglow halo
        let halo = Color32::from_rgba_unmultiplied(glow.r(), glow.g(), glow.b(), 32);
        p.rect_filled(deck_rect, 10.0, halo);
        let chassis = deck_rect.shrink(4.0);
        p.rect(
            chassis,
            8.0,
            Color32::from_rgb(12, 13, 18),
            Stroke::new(1.5_f32, glow),
            egui::StrokeKind::Inside,
        );

        let inner = chassis.shrink(14.0);
        let rows: [&[f32]; 5] = [
            &[1.0; 15],
            &[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0],
            &[1.5, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.5],
            &[1.8, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.2],
            &[1.3, 1.2, 1.2, 5.8, 1.2, 1.2, 1.0, 1.0, 1.1],
        ];

        let main_w = inner.width() * 0.78;
        let num_x = inner.min.x + main_w + 12.0;
        let num_w = inner.max.x - num_x;
        let gap = 4.5_f32;
        let row_h = (inner.height() - gap * 4.0) / 5.0;

        let cap_bg = Color32::from_rgb(22, 25, 33);
        let cap_glow = Color32::from_rgba_unmultiplied(glow.r(), glow.g(), glow.b(), 60);

        for (r_idx, weights) in rows.iter().enumerate() {
            let y = inner.min.y + r_idx as f32 * (row_h + gap);
            let total_w: f32 = weights.iter().sum();
            let usable_w = main_w - gap * (weights.len() as f32 - 1.0);
            let mut x = inner.min.x;

            for &w in *weights {
                let kw = usable_w * (w / total_w);
                let kr = Rect::from_min_size(Pos2::new(x, y), Vec2::new(kw, row_h));
                p.rect_filled(kr.expand(0.8), 4.0, cap_glow);
                p.rect(kr, 3.5, cap_bg, Stroke::new(1.0_f32, glow), egui::StrokeKind::Inside);
                x += kw + gap;
            }

            let nw = (num_w - gap * 3.0) / 4.0;
            for c in 0..4 {
                let nx = num_x + c as f32 * (nw + gap);
                let nr = Rect::from_min_size(Pos2::new(nx, y), Vec2::new(nw, row_h));
                p.rect_filled(nr.expand(0.8), 4.0, cap_glow);
                p.rect(nr, 3.5, cap_bg, Stroke::new(1.0_f32, glow), egui::StrokeKind::Inside);
            }
        }

        ui.add_space(12.0);

        // Interactive Rainbow Spectrum Strip (click or drag to pick hue)
        let (spec_rect, spec_resp) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 16.0), egui::Sense::click_and_drag());
        let sp = ui.painter();
        let segs = 72usize;
        let seg_w = spec_rect.width() / segs as f32;
        for i in 0..segs {
            let hue = i as f32 / segs as f32;
            let c = hsv_to_rgb(hue, 0.95, 1.0);
            let sr = Rect::from_min_size(
                Pos2::new(spec_rect.min.x + i as f32 * seg_w, spec_rect.min.y),
                Vec2::new(seg_w + 0.6, spec_rect.height()),
            );
            sp.rect_filled(sr, 0.0, Color32::from_rgb(c[0], c[1], c[2]));
        }
        sp.rect_stroke(spec_rect, 3.0, Stroke::new(1.0_f32, BORDER_BRIGHT), egui::StrokeKind::Inside);

        if spec_resp.clicked() || spec_resp.dragged() {
            if let Some(pos) = spec_resp.interact_pointer_pos() {
                let t = ((pos.x - spec_rect.min.x) / spec_rect.width()).clamp(0.0, 0.999);
                state.keyboard.color = hsv_to_rgb(t, 0.95, 1.0);
            }
        }
    });

    ui.add_space(12.0);

    // 2. Bottom Controls: Color Swatches (left) | Brightness + Sleep Timer (right)
    ui.columns(2, |cols| {
        hud_panel(&mut cols[0], false, |ui| {
            hud_header(ui, "CLR //", "COLOR PRESETS", Some("CLICK TO APPLY"));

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
                    }
                }
            });

            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("FINE PICKER").monospace().size(10.5).color(TEXT_MID));
                ui.color_edit_button_srgb(&mut state.keyboard.color);
                ui.add_space(12.0);
                ui.checkbox(
                    &mut state.keyboard.override_boot_effect,
                    RichText::new("Override Boot Effect").size(12.0).color(TEXT_HI),
                );
            });
        });

        hud_panel(&mut cols[1], false, |ui| {
            hud_header(ui, "LUM //", "BRIGHTNESS & SLEEP", None);

            // 5-Step Equalizer Brightness Selector
            ui.columns(5, |bcols| {
                let labels = ["OFF", "25%", "50%", "75%", "MAX"];
                for (i, lbl) in labels.iter().enumerate() {
                    let sel = state.keyboard.brightness == i as u8;
                    let (r, resp) = bcols[i]
                        .allocate_exact_size(Vec2::new(bcols[i].available_width(), 34.0), egui::Sense::click());
                    let p = bcols[i].painter();
                    p.rect(
                        r,
                        4.0,
                        if sel { ACCENT_DIM } else { BG_PANEL_ALT },
                        Stroke::new(1.2_f32, if sel { ACCENT } else { BORDER_DIM }),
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
                    }
                }
            });

            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("SLEEP TIMER").monospace().size(10.5).color(TEXT_LOW));
                ui.add_space(8.0);
                ui.radio_value(
                    &mut state.keyboard.sleep_timer_enabled,
                    false,
                    RichText::new("OFF").monospace().size(11.0).color(TEXT_HI),
                );
                ui.radio_value(
                    &mut state.keyboard.sleep_timer_enabled,
                    true,
                    RichText::new("ON").monospace().size(11.0).color(TEXT_HI),
                );
            });

            ui.add_space(6.0);
            ui.add_enabled_ui(state.keyboard.sleep_timer_enabled, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("H").monospace().color(TEXT_MID));
                    ui.add(egui::DragValue::new(&mut state.keyboard.sleep_hours).range(0..=23));
                    ui.label(RichText::new(":").monospace().color(TEXT_LOW));
                    ui.label(RichText::new("M").monospace().color(TEXT_MID));
                    ui.add(egui::DragValue::new(&mut state.keyboard.sleep_minutes).range(0..=59));
                    ui.label(RichText::new(":").monospace().color(TEXT_LOW));
                    ui.label(RichText::new("S").monospace().color(TEXT_MID));
                    ui.add(egui::DragValue::new(&mut state.keyboard.sleep_seconds).range(0..=59));
                });
            });
        });
    });
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let i = (h * 6.0).floor() as i32;
    let f = h * 6.0 - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    let (r, g, b) = match i.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    [(r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8]
}
