use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Shape, Stroke, Vec2};

use crate::state::{AppState, KeyboardEffectKind};
use crate::ui::{
    hud_header, hud_panel, ThemeAccent, BG_PANEL_ALT, BORDER_BRIGHT, BORDER_DIM, TEXT_HI,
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

#[derive(Clone, Copy)]
enum KeyGlyph {
    Text(&'static str),
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    WinLogo,
}

#[derive(Clone, Copy)]
struct KeyDef {
    glyph: KeyGlyph,
    width: f32,
}

const fn k(label: &'static str, width: f32) -> KeyDef {
    KeyDef {
        glyph: KeyGlyph::Text(label),
        width,
    }
}

const fn kg(glyph: KeyGlyph, width: f32) -> KeyDef {
    KeyDef { glyph, width }
}

pub enum KeyboardAction {
    ApplyStatic([u8; 3]),
    StartEffect(KeyboardEffectKind),
    StopLighting,
    SetBrightness(u8),
    SetSleepTimer {
        enabled: bool,
        hours: u8,
        minutes: u8,
        seconds: u8,
    },
}

pub fn render(
    ui: &mut egui::Ui,
    state: &mut AppState,
    accent: ThemeAccent,
) -> Vec<KeyboardAction> {
    let mut actions = Vec::new();
    let time_sec = ui.input(|i| i.time);
    let is_dynamic_running =
        state.keyboard.effect_running && state.keyboard.selected_effect != KeyboardEffectKind::Static;
    if is_dynamic_running && state.keyboard.brightness > 0 {
        ui.ctx().request_repaint();
    }

    // 1. Hero Keyboard Deck Chassis with full Pongo 725 6-row layout
    hud_panel(ui, accent, true, |ui| {
        let glow = state.keyboard.preview_color(time_sec);
        let live_tag = if state.keyboard.controller_connected {
            "LIVE"
        } else {
            "PREVIEW"
        };
        let active_hex = match state.keyboard.live_output_rgb {
            Some([r, g, b]) => format!("#{:02X}{:02X}{:02X}", r, g, b),
            None => format!(
                "#{:02X}{:02X}{:02X}",
                state.keyboard.color[0], state.keyboard.color[1], state.keyboard.color[2]
            ),
        };
        let status_badge = if state.keyboard.selected_effect == KeyboardEffectKind::Static {
            format!(
                "{live_tag} // STATIC {active_hex}  //  LVL {}/4",
                state.keyboard.brightness
            )
        } else {
            format!(
                "{live_tag} // FX: {} ({}) {active_hex}  //  LVL {}/4",
                state.keyboard.selected_effect.label().to_uppercase(),
                if state.keyboard.effect_running { "ON" } else { "OFF" },
                state.keyboard.brightness
            )
        };
        hud_header(ui, accent, "RGB //", "PONGO 725 KEYBOARD DECK", Some(&status_badge));

        let avail_w = ui.available_width();
        let (deck_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 204.0), egui::Sense::hover());
        let p = ui.painter();

        let halo = Color32::from_rgba_unmultiplied(glow.r(), glow.g(), glow.b(), 30);
        p.rect_filled(deck_rect, 10.0, halo);
        let chassis = deck_rect.shrink(4.0);
        p.rect(
            chassis,
            8.0,
            Color32::from_rgb(12, 13, 18),
            Stroke::new(1.5_f32, glow),
            egui::StrokeKind::Inside,
        );

        paint_pongo_keyboard(p, chassis.shrink(12.0), glow, state.keyboard.brightness > 0);

        ui.add_space(12.0);

        // Interactive Rainbow Spectrum Strip
        let (spec_rect, spec_resp) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), 16.0),
            egui::Sense::click_and_drag(),
        );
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
        sp.rect_stroke(
            spec_rect,
            3.0,
            Stroke::new(1.0_f32, BORDER_BRIGHT),
            egui::StrokeKind::Inside,
        );

        if spec_resp.clicked() || spec_resp.dragged() {
            if let Some(pos) = spec_resp.interact_pointer_pos() {
                let t = ((pos.x - spec_rect.min.x) / spec_rect.width()).clamp(0.0, 0.999);
                let picked = hsv_to_rgb(t, 0.95, 1.0);
                if state.keyboard.color != picked
                    || state.keyboard.selected_effect != KeyboardEffectKind::Static
                {
                    state.keyboard.color = picked;
                    state.keyboard.selected_effect = KeyboardEffectKind::Static;
                    state.keyboard.effect_running = false;
                    actions.push(KeyboardAction::ApplyStatic(picked));
                }
            }
        }
    });

    ui.add_space(10.0);

    // 2. Dynamic Effects Deck (All 8 effects from Keyboard-effect + Static Color)
    hud_panel(ui, accent, false, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("FX //").monospace().size(10.5).strong().color(accent.main));
            ui.label(RichText::new("KEYBOARD EFFECTS").size(13.0).strong().color(TEXT_HI));
            ui.add_space(10.0);
            ui.label(
                RichText::new(format!(
                    "{}  (Shortcut: Ctrl+Alt + Left/Right)",
                    state.keyboard.selected_effect.description()
                ))
                .size(11.0)
                .color(TEXT_MID),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let running = state.keyboard.effect_running;
                let (r, resp) =
                    ui.allocate_exact_size(Vec2::new(96.0, 24.0), egui::Sense::click());
                let stop_col = Color32::from_rgb(239, 68, 68);
                let is_static = state.keyboard.selected_effect == KeyboardEffectKind::Static;
                let (btn_text, btn_col, btn_fill) = if is_static {
                    ("TURN OFF", stop_col, Color32::from_rgb(56, 20, 24))
                } else if running {
                    ("STOP FX", stop_col, Color32::from_rgb(56, 20, 24))
                } else {
                    ("START FX", accent.main, accent.dim)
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
                    if is_static || running {
                        state.keyboard.effect_running = false;
                        actions.push(KeyboardAction::StopLighting);
                    } else {
                        state.keyboard.effect_running = true;
                        actions.push(KeyboardAction::StartEffect(state.keyboard.selected_effect));
                    }
                }
            });
        });

        ui.add_space(8.0);

        // 3x3 Effects Grid
        let mut iter = KeyboardEffectKind::ALL.into_iter();
        for row in 0..3 {
            ui.columns(3, |ecols| {
                for col in ecols.iter_mut() {
                    if let Some(kind) = iter.next() {
                        let sel = state.keyboard.selected_effect == kind;
                        let w = col.available_width();
                        let (r, resp) = col.allocate_exact_size(Vec2::new(w, 34.0), egui::Sense::click());
                        let p = col.painter();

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

                        // Tinted SVG icon on the left
                        let icon_rect = Rect::from_min_size(
                            Pos2::new(r.min.x + 10.0, r.center().y - 9.0),
                            Vec2::splat(18.0),
                        );
                        let icon_col = if sel { accent.main } else { TEXT_MID };
                        egui::Image::new(effect_icon(kind))
                            .tint(icon_col)
                            .paint_at(col, icon_rect);

                        col.painter().text(
                            Pos2::new(r.min.x + 36.0, r.center().y),
                            egui::Align2::LEFT_CENTER,
                            kind.label(),
                            FontId::proportional(12.0),
                            if sel { TEXT_HI } else { TEXT_MID },
                        );
                        col.painter().circle_filled(
                            Pos2::new(r.max.x - 10.0, r.center().y),
                            3.0,
                            if sel { accent.main } else { BORDER_DIM },
                        );

                        if resp.clicked() {
                            state.keyboard.selected_effect = kind;
                            if kind == KeyboardEffectKind::Static {
                                state.keyboard.effect_running = false;
                                actions.push(KeyboardAction::ApplyStatic(state.keyboard.color));
                            } else {
                                state.keyboard.effect_running = true;
                                actions.push(KeyboardAction::StartEffect(kind));
                            }
                        }
                    }
                }
            });
            if row < 2 {
                ui.add_space(6.0);
            }
        }
    });

    ui.add_space(10.0);

    // 3. Bottom Controls: Color Swatches (left) | Brightness + Sleep Timer (right)
    ui.columns(2, |cols| {
        hud_panel(&mut cols[0], accent, false, |ui| {
            hud_header(ui, accent, "CLR //", "COLOR PRESETS", Some("CLICK TO APPLY"));

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                for rgb in SWATCHES {
                    let is_sel = state.keyboard.color == rgb;
                    let col = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                    let (r, resp) =
                        ui.allocate_exact_size(Vec2::new(36.0, 28.0), egui::Sense::click());
                    let border = if is_sel {
                        Stroke::new(2.2_f32, Color32::WHITE)
                    } else {
                        Stroke::new(1.0_f32, BORDER_DIM)
                    };
                    ui.painter().rect(r, 4.0, col, border, egui::StrokeKind::Inside);
                    if resp.clicked() {
                        state.keyboard.color = rgb;
                        state.keyboard.selected_effect = KeyboardEffectKind::Static;
                        state.keyboard.effect_running = false;
                        actions.push(KeyboardAction::ApplyStatic(rgb));
                    }
                }
            });

            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("FINE PICKER").monospace().size(10.5).color(TEXT_MID));
                if ui.color_edit_button_srgb(&mut state.keyboard.color).changed() {
                    state.keyboard.selected_effect = KeyboardEffectKind::Static;
                    state.keyboard.effect_running = false;
                    actions.push(KeyboardAction::ApplyStatic(state.keyboard.color));
                }
                ui.add_space(12.0);
                ui.checkbox(
                    &mut state.keyboard.override_boot_effect,
                    RichText::new("Override Boot Effect").size(12.0).color(TEXT_HI),
                );
            });
        });

        hud_panel(&mut cols[1], accent, false, |ui| {
            hud_header(ui, accent, "LUM //", "BRIGHTNESS & SLEEP", None);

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
                        actions.push(KeyboardAction::SetBrightness(i as u8));
                    }
                }
            });

            ui.add_space(14.0);
            let mut timer_changed = false;
            ui.horizontal(|ui| {
                ui.label(RichText::new("SLEEP TIMER").monospace().size(10.5).color(TEXT_LOW));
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
        });
    });

    actions
}

fn paint_pongo_keyboard(p: &egui::Painter, inner: Rect, glow: Color32, is_lit: bool) {
    // Exact 6-row Axioo Pongo 725 / Clevo compact 100% layout
    let main_rows: [&[KeyDef]; 6] = [
        // Row 0: Function keys (16 keys)
        &[
            k("Esc", 1.0), k("F1", 1.0), k("F2", 1.0), k("F3", 1.0), k("F4", 1.0),
            k("F5", 1.0), k("F6", 1.0), k("F7", 1.0), k("F8", 1.0), k("F9", 1.0),
            k("F10", 1.0), k("F11", 1.0), k("F12", 1.0), k("PrtSc", 1.0), k("Ins", 1.0),
            k("Del", 1.0),
        ],
        // Row 1: Number row (15u total)
        &[
            k("~", 1.0), k("1", 1.0), k("2", 1.0), k("3", 1.0), k("4", 1.0),
            k("5", 1.0), k("6", 1.0), k("7", 1.0), k("8", 1.0), k("9", 1.0),
            k("0", 1.0), k("-", 1.0), k("=", 1.0), k("Bksp", 2.0),
        ],
        // Row 2: QWERTY (15u total)
        &[
            k("Tab", 1.5), k("Q", 1.0), k("W", 1.0), k("E", 1.0), k("R", 1.0),
            k("T", 1.0), k("Y", 1.0), k("U", 1.0), k("I", 1.0), k("O", 1.0),
            k("P", 1.0), k("[", 1.0), k("]", 1.0), k("\\", 1.5),
        ],
        // Row 3: ASDF (15u total)
        &[
            k("Caps", 1.75), k("A", 1.0), k("S", 1.0), k("D", 1.0), k("F", 1.0),
            k("G", 1.0), k("H", 1.0), k("J", 1.0), k("K", 1.0), k("L", 1.0),
            k(";", 1.0), k("'", 1.0), k("Enter", 2.25),
        ],
        // Row 4: ZXCV + Up arrow (15u total)
        &[
            k("Shift", 2.25), k("Z", 1.0), k("X", 1.0), k("C", 1.0), k("V", 1.0),
            k("B", 1.0), k("N", 1.0), k("M", 1.0), k(",", 1.0), k(".", 1.0),
            k("/", 1.0), k("Shift", 1.75), kg(KeyGlyph::ArrowUp, 1.0),
        ],
        // Row 5: Modifiers + Space + Left/Down arrows (15u total)
        &[
            k("Ctrl", 1.25), k("Fn", 1.0), kg(KeyGlyph::WinLogo, 1.0), k("Alt", 1.0),
            k("", 5.75), k("Alt", 1.0), k("Menu", 1.0), k("Ctrl", 1.0),
            kg(KeyGlyph::ArrowLeft, 1.0), kg(KeyGlyph::ArrowDown, 1.0),
        ],
    ];

    let gap = 4.0_f32;
    let main_w = inner.width() * 0.785;
    let num_x = inner.min.x + main_w + 8.0;
    let num_w = inner.max.x - num_x;
    let num_col_w = (num_w - gap * 3.0) / 4.0;

    // Row 0 (F-keys) is slightly shorter than normal rows (0.74x)
    let row_weights: [f32; 6] = [0.74, 1.0, 1.0, 1.0, 1.0, 1.0];
    let total_row_weight: f32 = row_weights.iter().sum();
    let usable_h = inner.height() - gap * 5.0;

    let mut row_y = [0.0_f32; 6];
    let mut row_h = [0.0_f32; 6];
    let mut cur_y = inner.min.y;
    for r in 0..6 {
        row_y[r] = cur_y;
        row_h[r] = usable_h * (row_weights[r] / total_row_weight);
        cur_y += row_h[r] + gap;
    }

    // Draw main block
    for (r, keys) in main_rows.iter().enumerate() {
        let total_u: f32 = keys.iter().map(|kd| kd.width).sum();
        let usable_w = main_w - gap * (keys.len() as f32 - 1.0);
        let mut x = inner.min.x;

        for kd in *keys {
            let kw = usable_w * (kd.width / total_u);
            let rect = Rect::from_min_size(Pos2::new(x, row_y[r]), Vec2::new(kw, row_h[r]));
            draw_keycap(p, rect, kd.glyph, glow, is_lit, r == 0);
            x += kw + gap;
        }
    }

    // Draw Numpad block (including Right arrow at Row 5 Col 0, tall '+' and tall 'Enter')
    let num_cell = |col: usize, row: usize, row_span: usize| -> Rect {
        let x = num_x + col as f32 * (num_col_w + gap);
        let y0 = row_y[row];
        let y1 = row_y[row + row_span - 1] + row_h[row + row_span - 1];
        Rect::from_min_max(Pos2::new(x, y0), Pos2::new(x + num_col_w, y1))
    };

    // Row 0 Numpad: Home, End, PgUp, PgDn
    for (c, lbl) in ["Home", "End", "PgUp", "PgDn"].iter().enumerate() {
        draw_keycap(p, num_cell(c, 0, 1), KeyGlyph::Text(lbl), glow, is_lit, true);
    }
    // Row 1 Numpad: Num, /, *, -
    for (c, lbl) in ["Num", "/", "*", "-"].iter().enumerate() {
        draw_keycap(p, num_cell(c, 1, 1), KeyGlyph::Text(lbl), glow, is_lit, false);
    }
    // Row 2 Numpad: 7, 8, 9 + tall '+' (spans Row 2..=3)
    for (c, lbl) in ["7", "8", "9"].iter().enumerate() {
        draw_keycap(p, num_cell(c, 2, 1), KeyGlyph::Text(lbl), glow, is_lit, false);
    }
    draw_keycap(p, num_cell(3, 2, 2), KeyGlyph::Text("+"), glow, is_lit, false);

    // Row 3 Numpad: 4, 5, 6
    for (c, lbl) in ["4", "5", "6"].iter().enumerate() {
        draw_keycap(p, num_cell(c, 3, 1), KeyGlyph::Text(lbl), glow, is_lit, false);
    }
    // Row 4 Numpad: 1, 2, 3 + tall 'Enter' (spans Row 4..=5)
    for (c, lbl) in ["1", "2", "3"].iter().enumerate() {
        draw_keycap(p, num_cell(c, 4, 1), KeyGlyph::Text(lbl), glow, is_lit, false);
    }
    draw_keycap(p, num_cell(3, 4, 2), KeyGlyph::Text("Ent"), glow, is_lit, false);

    // Row 5 Numpad: Right Arrow, 0, .
    draw_keycap(p, num_cell(0, 5, 1), KeyGlyph::ArrowRight, glow, is_lit, false);
    draw_keycap(p, num_cell(1, 5, 1), KeyGlyph::Text("0"), glow, is_lit, false);
    draw_keycap(p, num_cell(2, 5, 1), KeyGlyph::Text("."), glow, is_lit, false);
}

fn draw_keycap(
    p: &egui::Painter,
    rect: Rect,
    glyph: KeyGlyph,
    glow: Color32,
    is_lit: bool,
    compact_row: bool,
) {
    let cap_bg = Color32::from_rgb(20, 23, 30);
    if is_lit {
        let cap_glow = Color32::from_rgba_unmultiplied(glow.r(), glow.g(), glow.b(), 52);
        p.rect_filled(rect.expand(0.7), 3.5, cap_glow);
    }
    p.rect(
        rect,
        3.0,
        cap_bg,
        Stroke::new(1.0_f32, glow),
        egui::StrokeKind::Inside,
    );

    // Legend color glows brighter than the keycap border when lit
    let legend_col = if is_lit {
        Color32::from_rgb(
            glow.r().saturating_add(40),
            glow.g().saturating_add(40),
            glow.b().saturating_add(40),
        )
    } else {
        Color32::from_rgb(82, 90, 108)
    };

    let c = rect.center();
    match glyph {
        KeyGlyph::Text(txt) => {
            if !txt.is_empty() {
                let font_size = if compact_row {
                    8.5
                } else if txt.len() > 2 {
                    9.0
                } else {
                    10.5
                };
                p.text(
                    c,
                    egui::Align2::CENTER_CENTER,
                    txt,
                    FontId::monospace(font_size),
                    legend_col,
                );
            }
        }
        KeyGlyph::ArrowUp => {
            let s = 3.5_f32;
            p.add(Shape::convex_polygon(
                vec![
                    Pos2::new(c.x, c.y - s),
                    Pos2::new(c.x + s, c.y + s * 0.8),
                    Pos2::new(c.x - s, c.y + s * 0.8),
                ],
                legend_col,
                Stroke::NONE,
            ));
        }
        KeyGlyph::ArrowDown => {
            let s = 3.5_f32;
            p.add(Shape::convex_polygon(
                vec![
                    Pos2::new(c.x - s, c.y - s * 0.8),
                    Pos2::new(c.x + s, c.y - s * 0.8),
                    Pos2::new(c.x, c.y + s),
                ],
                legend_col,
                Stroke::NONE,
            ));
        }
        KeyGlyph::ArrowLeft => {
            let s = 3.5_f32;
            p.add(Shape::convex_polygon(
                vec![
                    Pos2::new(c.x - s, c.y),
                    Pos2::new(c.x + s * 0.8, c.y - s),
                    Pos2::new(c.x + s * 0.8, c.y + s),
                ],
                legend_col,
                Stroke::NONE,
            ));
        }
        KeyGlyph::ArrowRight => {
            let s = 3.5_f32;
            p.add(Shape::convex_polygon(
                vec![
                    Pos2::new(c.x + s, c.y),
                    Pos2::new(c.x - s * 0.8, c.y - s),
                    Pos2::new(c.x - s * 0.8, c.y + s),
                ],
                legend_col,
                Stroke::NONE,
            ));
        }
        KeyGlyph::WinLogo => {
            // Crisp 4-pane vector Windows keycap icon
            let sz = 3.2_f32;
            let g = 1.2_f32;
            let offsets = [(-sz - g * 0.5, -sz - g * 0.5), (g * 0.5, -sz - g * 0.5), (-sz - g * 0.5, g * 0.5), (g * 0.5, g * 0.5)];
            for (dx, dy) in offsets {
                let pr = Rect::from_min_size(Pos2::new(c.x + dx, c.y + dy), Vec2::splat(sz));
                p.rect_filled(pr, 0.5, legend_col);
            }
        }
    }
}

fn effect_icon(kind: KeyboardEffectKind) -> egui::ImageSource<'static> {
    match kind {
        KeyboardEffectKind::Static => egui::include_image!("../../assets/keyboard/static_color.svg"),
        KeyboardEffectKind::Breathe => egui::include_image!("../../assets/keyboard/breathe.svg"),
        KeyboardEffectKind::NewColourBreathe => {
            egui::include_image!("../../assets/keyboard/new_colour_breathe.svg")
        }
        KeyboardEffectKind::ColourTransform => {
            egui::include_image!("../../assets/keyboard/colour_transform.svg")
        }
        KeyboardEffectKind::Strobe => egui::include_image!("../../assets/keyboard/strobe.svg"),
        KeyboardEffectKind::MusicAdaptive => {
            egui::include_image!("../../assets/keyboard/music_adaptive.svg")
        }
        KeyboardEffectKind::RgbZones => egui::include_image!("../../assets/keyboard/rgb_zones.svg"),
        KeyboardEffectKind::TypingBoost => {
            egui::include_image!("../../assets/keyboard/typing_boost.svg")
        }
        KeyboardEffectKind::ScreenReactive => {
            egui::include_image!("../../assets/keyboard/screen_reactive.svg")
        }
    }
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
