use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Stroke, Vec2};

use crate::state::{AppState, FanMode, PowerMode};
use crate::ui::{
    arc_gauge, hud_header, hud_panel, paint_fan_icon, segmented_bar, ThemeAccent, AMBER,
    BG_PANEL_ALT, BORDER_BRIGHT, BORDER_DIM, CYBER_ICE, EMERALD, TEXT_HI, TEXT_LOW, TEXT_MID,
};

pub fn render(ui: &mut egui::Ui, state: &mut AppState, accent: ThemeAccent) {
    // ROW 1: CPU Arc Telemetry | Center Power Profile Deck | GPU Arc Telemetry
    ui.columns(3, |cols| {
        // Left: CPU HUD Card
        hud_panel(&mut cols[0], accent, true, |ui| {
            hud_header(ui, accent, "CPU //", "i7-12650H", Some("10C / 16T"));
            ui.horizontal(|ui| {
                arc_gauge(
                    ui,
                    138.0,
                    state.cpu_clock_mhz as f32 / 4700.0,
                    &format!("{}", state.cpu_clock_mhz),
                    "MHz",
                    "CLOCK",
                    accent.main,
                );
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.add_space(10.0);
                    ui.label(RichText::new("THERMAL").monospace().size(9.5).color(TEXT_LOW));
                    ui.label(
                        RichText::new(format!("{}°C", state.cpu_temp_c))
                            .monospace()
                            .size(26.0)
                            .strong()
                            .color(accent.main),
                    );
                    ui.add_space(12.0);
                    segmented_bar(
                        ui,
                        "LOAD",
                        &format!("{}%", state.cpu_usage_pct),
                        state.cpu_usage_pct as f32 / 100.0,
                        accent.main,
                    );
                });
            });
        });

        // Center: Power Profile Switchboard (each profile shows its signature color swatch!)
        hud_panel(&mut cols[1], accent, true, |ui| {
            hud_header(ui, accent, "PWR //", "DRIVE MODE", Some("PROFILE"));
            for mode in PowerMode::ALL {
                let active = state.power_mode == mode;
                let mode_theme = ThemeAccent::from_rgb(mode.accent_rgb());
                let (rect, resp) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 30.0),
                    egui::Sense::click(),
                );
                let p = ui.painter();

                let fill = if active {
                    mode_theme.dim
                } else if resp.hovered() {
                    Color32::from_rgb(28, 32, 43)
                } else {
                    BG_PANEL_ALT
                };
                let stroke = if active {
                    Stroke::new(1.3_f32, mode_theme.main)
                } else if resp.hovered() {
                    Stroke::new(1.0_f32, mode_theme.border)
                } else {
                    Stroke::new(1.0_f32, BORDER_DIM)
                };

                p.rect(rect, 4.0, fill, stroke, egui::StrokeKind::Inside);

                // Left LED bar uses that mode's signature color
                let led = Rect::from_min_size(
                    Pos2::new(rect.min.x + 5.0, rect.min.y + 6.0),
                    Vec2::new(3.5, rect.height() - 12.0),
                );
                p.rect_filled(
                    led,
                    1.5,
                    if active {
                        mode_theme.main
                    } else {
                        Color32::from_rgba_unmultiplied(
                            mode_theme.main.r(),
                            mode_theme.main.g(),
                            mode_theme.main.b(),
                            70,
                        )
                    },
                );

                // Mode SVG icon
                let icon_rect = Rect::from_min_size(
                    Pos2::new(rect.min.x + 15.0, rect.center().y - 8.0),
                    Vec2::splat(16.0),
                );
                let icon_col = if active { mode_theme.main } else { TEXT_MID };
                egui::Image::new(power_mode_icon(mode))
                    .tint(icon_col)
                    .paint_at(ui, icon_rect);

                ui.painter().text(
                    Pos2::new(rect.min.x + 38.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    mode.label().to_uppercase(),
                    FontId::monospace(11.5),
                    if active { TEXT_HI } else { TEXT_MID },
                );

                if active {
                    ui.painter().text(
                        Pos2::new(rect.max.x - 10.0, rect.center().y),
                        egui::Align2::RIGHT_CENTER,
                        "ACTIVE",
                        FontId::monospace(9.5),
                        mode_theme.main,
                    );
                }

                if resp.clicked() {
                    state.power_mode = mode;
                }
                ui.add_space(5.0);
            }
        });

        // Right: GPU HUD Card
        hud_panel(&mut cols[2], accent, true, |ui| {
            hud_header(ui, accent, "GPU //", "RTX 2050", Some("4GB GDDR6"));
            ui.horizontal(|ui| {
                arc_gauge(
                    ui,
                    138.0,
                    (state.gpu_clock_mhz as f32 / 1800.0).max(0.12),
                    &format!("{}", state.gpu_clock_mhz),
                    "MHz",
                    "CORE",
                    EMERALD,
                );
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.add_space(10.0);
                    ui.label(RichText::new("THERMAL").monospace().size(9.5).color(TEXT_LOW));
                    ui.label(
                        RichText::new(format!("{}°C", state.gpu_temp_c))
                            .monospace()
                            .size(26.0)
                            .strong()
                            .color(EMERALD),
                    );
                    ui.add_space(12.0);
                    segmented_bar(
                        ui,
                        "LOAD",
                        &format!("{}%", state.gpu_usage_pct),
                        state.gpu_usage_pct as f32 / 100.0,
                        EMERALD,
                    );
                });
            });
        });
    });

    ui.add_space(12.0);

    // ROW 2: Cooling / Fan Control Deck (left) | Hardware Switches (right)
    ui.columns(2, |cols| {
        cols[0].vertical(|ui| {
            hud_panel(ui, accent, false, |ui| {
                ui.horizontal(|ui| {
                    let (icon_r, _) =
                        ui.allocate_exact_size(Vec2::splat(18.0), egui::Sense::hover());
                    paint_fan_icon(ui.painter(), icon_r.center(), 8.0, accent.main);
                    ui.label(
                        RichText::new("COOLING // FAN MATRIX")
                            .monospace()
                            .size(12.0)
                            .strong()
                            .color(TEXT_HI),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        for mode in FanMode::ALL.into_iter().rev() {
                            let sel = state.fan_mode == mode;
                            let (r, resp) = ui.allocate_exact_size(
                                Vec2::new(66.0, 22.0),
                                egui::Sense::click(),
                            );
                            ui.painter().rect(
                                r,
                                3.0,
                                if sel { accent.dim } else { BG_PANEL_ALT },
                                Stroke::new(1.0_f32, if sel { accent.main } else { BORDER_DIM }),
                                egui::StrokeKind::Inside,
                            );
                            ui.painter().text(
                                r.center(),
                                egui::Align2::CENTER_CENTER,
                                mode.label().to_uppercase(),
                                FontId::monospace(9.5),
                                if sel { TEXT_HI } else { TEXT_MID },
                            );
                            if resp.clicked() {
                                state.fan_mode = mode;
                            }
                            ui.add_space(4.0);
                        }
                    });
                });

                ui.add_space(10.0);
                segmented_bar(
                    ui,
                    &format!("CPU FAN  //  {} RPM", state.cpu_fan_rpm),
                    &format!("{}%", state.cpu_fan_pct),
                    state.cpu_fan_pct as f32 / 100.0,
                    accent.main,
                );
                ui.add_space(8.0);
                segmented_bar(
                    ui,
                    &format!("GPU FAN  //  {} RPM", state.gpu_fan_rpm),
                    &format!("{}%", state.gpu_fan_pct),
                    state.gpu_fan_pct as f32 / 100.0,
                    accent.main,
                );

                if state.fan_mode == FanMode::Custom {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("MANUAL DUTY")
                                .monospace()
                                .size(10.5)
                                .color(accent.main),
                        );
                        ui.add(egui::Slider::new(&mut state.custom_fan_duty, 20..=100).suffix("%"));
                    });
                }
            });

            ui.add_space(10.0);

            // Memory & Storage (C/D/E) + Blue Light
            hud_panel(ui, accent, false, |ui| {
                let total_storage_gb: u32 = state.drives.iter().map(|d| d.total_gb).sum();
                hud_header(
                    ui,
                    accent,
                    "SYS //",
                    "RESOURCES & DISPLAY",
                    Some(&format!("DISK {}GB", total_storage_gb)),
                );
                ui.horizontal(|ui| {
                    arc_gauge(
                        ui,
                        92.0,
                        state.mem_usage_pct as f32 / 100.0,
                        &format!("{}%", state.mem_usage_pct),
                        &format!("{}GB", state.mem_total_gb),
                        "MEMORY",
                        CYBER_ICE,
                    );
                    ui.add_space(10.0);

                    // Multi-drive Storage block (C:, D:, E:)
                    ui.allocate_ui(Vec2::new(192.0, 96.0), |ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("STORAGE (C / D / E)")
                                    .monospace()
                                    .size(10.0)
                                    .color(TEXT_MID),
                            );
                            ui.add_space(5.0);
                            for (idx, drive) in state.drives.iter().enumerate() {
                                let bar_col = if drive.used_pct >= 85 {
                                    accent.main
                                } else {
                                    AMBER
                                };
                                drive_mini_bar(
                                    ui,
                                    drive.letter,
                                    drive.used_pct,
                                    drive.total_gb,
                                    bar_col,
                                );
                                if idx + 1 < state.drives.len() {
                                    ui.add_space(5.0);
                                }
                            }
                        });
                    });

                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("BLUE LIGHT")
                                .monospace()
                                .size(10.0)
                                .color(TEXT_MID),
                        );
                        ui.label(
                            RichText::new(format!("LVL {:02}", state.blue_light_filter))
                                .monospace()
                                .size(20.0)
                                .strong()
                                .color(accent.main),
                        );
                        ui.add_space(6.0);
                        ui.add(
                            egui::Slider::new(&mut state.blue_light_filter, 0..=100)
                                .show_value(false),
                        );
                    });
                });
            });
        });

        // Right Column: 9 Tactical Hardware Toggle Switches with SVG icons
        hud_panel(&mut cols[1], accent, false, |ui| {
            hud_header(ui, accent, "IO //", "HARDWARE SWITCHES", Some("9 CHANNELS"));

            let switches: [(egui::ImageSource<'static>, &str, &mut bool); 9] = [
                (egui::include_image!("../../assets/beranda/win_lock.svg"), "Win Lock", &mut state.prefs.win_key_lock),
                (egui::include_image!("../../assets/beranda/swap_win_fn.svg"), "Swap Win-Fn", &mut state.prefs.swap_win_fn),
                (egui::include_image!("../../assets/beranda/fn_lock.svg"), "Fn Lock", &mut state.prefs.fn_key_lock),
                (egui::include_image!("../../assets/beranda/touchpad.svg"), "Touch Pad", &mut state.prefs.touchpad),
                (egui::include_image!("../../assets/beranda/camera.svg"), "Camera", &mut state.prefs.camera),
                (egui::include_image!("../../assets/beranda/airplane.svg"), "Airplane", &mut state.prefs.airplane),
                (egui::include_image!("../../assets/beranda/caps_lock.svg"), "Caps Lock", &mut state.prefs.caps_lock),
                (egui::include_image!("../../assets/beranda/num_lock.svg"), "Num Lock", &mut state.prefs.num_lock),
                (egui::include_image!("../../assets/beranda/scr_lock.svg"), "Scr Lock", &mut state.prefs.scr_lock),
            ];

            let mut iter = switches.into_iter();
            for row in 0..3 {
                ui.columns(3, |rcols| {
                    for col in rcols.iter_mut() {
                        if let Some((icon, name, flag)) = iter.next() {
                            tactical_switch(col, accent, icon, name, flag);
                        }
                    }
                });
                if row < 2 {
                    ui.add_space(8.0);
                }
            }
        });
    });
}

fn drive_mini_bar(
    ui: &mut egui::Ui,
    letter: &str,
    used_pct: u32,
    total_gb: u32,
    fill_col: Color32,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(letter)
                .monospace()
                .size(10.5)
                .strong()
                .color(TEXT_HI),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{}% · {}GB", used_pct, total_gb))
                    .monospace()
                    .size(10.0)
                    .color(TEXT_MID),
            );
        });
    });
    ui.add_space(2.0);
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 5.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 2.0, BG_PANEL_ALT);
    let mut fill_rect = rect;
    fill_rect.max.x = rect.min.x + w * (used_pct as f32 / 100.0).clamp(0.0, 1.0);
    if fill_rect.width() > 1.0 {
        p.rect_filled(fill_rect, 2.0, fill_col);
    }
}

fn power_mode_icon(mode: PowerMode) -> egui::ImageSource<'static> {
    match mode {
        PowerMode::Performance => egui::include_image!("../../assets/mode/performance.svg"),
        PowerMode::Entertainment => egui::include_image!("../../assets/mode/entertainment.svg"),
        PowerMode::PowerSaving => egui::include_image!("../../assets/mode/power_saving.svg"),
        PowerMode::Quiet => egui::include_image!("../../assets/mode/quiet.svg"),
    }
}

fn tactical_switch(
    ui: &mut egui::Ui,
    accent: ThemeAccent,
    icon: egui::ImageSource<'static>,
    label: &str,
    active: &mut bool,
) {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 74.0), egui::Sense::click());
    let p = ui.painter();

    let is_on = *active;
    let fill = if is_on {
        accent.dim
    } else if resp.hovered() {
        Color32::from_rgb(28, 32, 43)
    } else {
        BG_PANEL_ALT
    };
    let border = if is_on {
        Stroke::new(1.3_f32, accent.main)
    } else if resp.hovered() {
        Stroke::new(1.0_f32, BORDER_BRIGHT)
    } else {
        Stroke::new(1.0_f32, BORDER_DIM)
    };

    p.rect(rect, 6.0, fill, border, egui::StrokeKind::Inside);

    let dot_pos = Pos2::new(rect.max.x - 12.0, rect.min.y + 12.0);
    p.circle_filled(dot_pos, 3.5, if is_on { accent.main } else { BORDER_DIM });

    // Tinted SVG icon (top-left)
    let icon_rect = Rect::from_min_size(
        Pos2::new(rect.min.x + 11.0, rect.min.y + 10.0),
        Vec2::splat(24.0),
    );
    let icon_col = if is_on { accent.main } else { TEXT_MID };
    egui::Image::new(icon).tint(icon_col).paint_at(ui, icon_rect);

    // Label (bottom-left)
    ui.painter().text(
        Pos2::new(rect.min.x + 11.0, rect.max.y - 15.0),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(11.5),
        if is_on { TEXT_HI } else { TEXT_MID },
    );

    if resp.clicked() {
        *active = !*active;
    }
}
