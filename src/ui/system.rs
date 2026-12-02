use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Stroke, Vec2};

use crate::state::{AppState, FanMode, PowerMode};
use crate::ui::{
    arc_gauge, display_font, hud_header, hud_panel, paint_fan_icon, segmented_bar, ThemeAccent,
    AMBER, BG_PANEL_ALT, BORDER_BRIGHT, BORDER_DIM, CYBER_ICE, EMERALD, TEXT_HI, TEXT_MID,
};
use std::f32::consts::{PI, TAU};

pub enum SystemAction {
    SetRefreshRate(u32),
}

pub fn render(ui: &mut egui::Ui, state: &mut AppState, accent: ThemeAccent) -> Option<SystemAction> {
    let mut action = None;
    let dt = ui.input(|i| i.stable_dt).clamp(0.0, 0.05);
    let airflow_speed = match state.power_mode {
        PowerMode::Quiet => 0.24_f32,
        PowerMode::PowerSaving => 0.42,
        PowerMode::Entertainment => 0.88,
        PowerMode::Performance => 1.65,
    };
    state.airflow_phase = (state.airflow_phase + dt * airflow_speed * 2.0).rem_euclid(TAU);
    let fan_rpm = match (state.cpu_fan_rpm, state.gpu_fan_rpm) {
        (Some(cpu), Some(gpu)) => (cpu + gpu) as f32 * 0.5,
        (Some(rpm), None) | (None, Some(rpm)) => rpm as f32,
        (None, None) => 0.0,
    };
    state.fan_icon_phase =
        (state.fan_icon_phase + dt * fan_rpm / 6000.0 * TAU * 5.0).rem_euclid(TAU);
    let airflow_phase = state.airflow_phase;
    let gpu_is_active = state.gpu_active && state.power_mode != PowerMode::PowerSaving;
    let gpu_clock = if gpu_is_active {
        state.gpu_clock_mhz.to_string()
    } else {
        "OFF".to_owned()
    };
    let gpu_clock_unit = if gpu_is_active { "MHz" } else { "" };
    ui.ctx().request_repaint();

    // Floating, symmetrical CPU and GPU telemetry inspired by the RedMagic HUD.
    let telemetry_rect =
        Rect::from_min_size(ui.cursor().min, Vec2::new(ui.available_width(), 274.0));
    ui.columns(2, |cols| {
        floating_telemetry(
            &mut cols[0],
            "CPU",
            "i7-12650H  //  10C / 16T",
            &format!("{:.2}", state.cpu_clock_mhz as f32 / 1000.0),
            "GHz",
            state.cpu_usage_pct,
            state.cpu_temp_c,
            airflow_phase,
            state.power_mode,
            true,
            accent.main,
        );
        floating_telemetry(
            &mut cols[1],
            "GPU",
            "RTX 2050  //  4GB GDDR6",
            &gpu_clock,
            gpu_clock_unit,
            state.gpu_usage_pct,
            state.gpu_temp_c,
            airflow_phase,
            state.power_mode,
            gpu_is_active,
            EMERALD,
        );
    });
    paint_airflow_particles(
        &ui.painter().with_clip_rect(telemetry_rect),
        telemetry_rect,
        airflow_phase,
        airflow_speed,
        accent.main,
        EMERALD,
    );

    ui.add_space(6.0);

    // Borderless power profile strip below the telemetry modules.
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("PWR //")
                .font(display_font(11.0))
                .strong()
                .color(accent.main),
        );
        ui.label(
            RichText::new("DRIVE MODE")
                .font(display_font(13.0))
                .strong()
                .color(TEXT_HI),
        );
    });
    ui.add_space(4.0);
    ui.columns(4, |cols| {
        for (col, mode) in cols.iter_mut().zip(PowerMode::ALL) {
            power_profile_button(col, &mut state.power_mode, mode);
        }
    });

    ui.add_space(12.0);

    // ROW 3: Cooling / Fan Control Deck (left) | Hardware Switches (right)
    ui.columns(2, |cols| {
        cols[0].vertical(|ui| {
            hud_panel(ui, accent, false, |ui| {
                ui.horizontal(|ui| {
                    let (icon_r, _) =
                        ui.allocate_exact_size(Vec2::splat(18.0), egui::Sense::hover());
                    paint_fan_icon(
                        ui.painter(),
                        icon_r.center(),
                        8.0,
                        state.fan_icon_phase,
                        accent.main,
                    );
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
                            let (r, resp) =
                                ui.allocate_exact_size(Vec2::new(66.0, 22.0), egui::Sense::click());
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
                    &format!(
                        "CPU FAN  //  {}",
                        state
                            .cpu_fan_rpm
                            .map_or_else(|| "N/A".to_owned(), |rpm| format!("{rpm} RPM"))
                    ),
                    &state
                        .cpu_fan_pct
                        .map_or_else(|| "N/A".to_owned(), |pct| format!("{pct}%")),
                    state.cpu_fan_pct.unwrap_or(0) as f32 / 100.0,
                    accent.main,
                );
                ui.add_space(8.0);
                segmented_bar(
                    ui,
                    &format!(
                        "GPU FAN  //  {}",
                        state
                            .gpu_fan_rpm
                            .map_or_else(|| "N/A".to_owned(), |rpm| format!("{rpm} RPM"))
                    ),
                    &state
                        .gpu_fan_pct
                        .map_or_else(|| "N/A".to_owned(), |pct| format!("{pct}%")),
                    state.gpu_fan_pct.unwrap_or(0) as f32 / 100.0,
                    accent.main,
                );
                ui.add_space(4.0);
                let (status, color) = if state.fan_monitor_connected {
                    ("HARDWARE TELEMETRY // LIVE", EMERALD)
                } else if state.fan_monitor_error.is_some() {
                    ("HARDWARE TELEMETRY // UNAVAILABLE", TEXT_MID)
                } else {
                    ("HARDWARE TELEMETRY // CONNECTING", TEXT_MID)
                };
                let response = ui.label(RichText::new(status).monospace().size(9.0).color(color));
                if let Some(error) = &state.fan_monitor_error {
                    response.on_hover_text(error);
                }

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

        // Right Column: 9 Tactical Hardware Toggle Switches + Display Refresh Rate
        cols[1].vertical(|ui| {
            hud_panel(ui, accent, false, |ui| {
                hud_header(ui, accent, "IO //", "HARDWARE SWITCHES", Some("9 CHANNELS"));

                let switches: [(egui::ImageSource<'static>, &str, &mut bool); 9] = [
                    (
                        egui::include_image!("../../assets/beranda/win_lock.svg"),
                        "Win Lock",
                        &mut state.prefs.win_key_lock,
                    ),
                    (
                        egui::include_image!("../../assets/beranda/swap_win_fn.svg"),
                        "Swap Win-Fn",
                        &mut state.prefs.swap_win_fn,
                    ),
                    (
                        egui::include_image!("../../assets/beranda/fn_lock.svg"),
                        "Fn Lock",
                        &mut state.prefs.fn_key_lock,
                    ),
                    (
                        egui::include_image!("../../assets/beranda/touchpad.svg"),
                        "Touch Pad",
                        &mut state.prefs.touchpad,
                    ),
                    (
                        egui::include_image!("../../assets/beranda/camera.svg"),
                        "Camera",
                        &mut state.prefs.camera,
                    ),
                    (
                        egui::include_image!("../../assets/beranda/airplane.svg"),
                        "Airplane",
                        &mut state.prefs.airplane,
                    ),
                    (
                        egui::include_image!("../../assets/beranda/caps_lock.svg"),
                        "Caps Lock",
                        &mut state.prefs.caps_lock,
                    ),
                    (
                        egui::include_image!("../../assets/beranda/num_lock.svg"),
                        "Num Lock",
                        &mut state.prefs.num_lock,
                    ),
                    (
                        egui::include_image!("../../assets/beranda/scr_lock.svg"),
                        "Scr Lock",
                        &mut state.prefs.scr_lock,
                    ),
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

            ui.add_space(10.0);

            // Display Refresh Rate Sensor & Switcher (60 Hz / 144 Hz)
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
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("CURRENT RATE")
                                .monospace()
                                .size(9.5)
                                .color(TEXT_MID),
                        );
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{current_hz}"))
                                    .font(display_font(26.0))
                                    .strong()
                                    .color(TEXT_HI),
                            );
                            ui.label(
                                RichText::new("HZ")
                                    .font(display_font(12.0))
                                    .strong()
                                    .color(accent.main),
                            );
                        });
                    });

                    ui.add_space(14.0);

                    ui.columns(2, |hcols| {
                        if refresh_rate_button(
                            &mut hcols[0],
                            accent,
                            60,
                            "POWER SAVER",
                            current_hz == 60,
                        ) {
                            action = Some(SystemAction::SetRefreshRate(60));
                        }
                        if refresh_rate_button(
                            &mut hcols[1],
                            accent,
                            144,
                            "SMOOTH GAMING",
                            current_hz == 144,
                        ) {
                            action = Some(SystemAction::SetRefreshRate(144));
                        }
                    });
                });
            });
        });
    });

    ui.add_space(10.0);

    // ROW 4: Extended dGPU Thermal Sensors (HWiNFO-style: Core, VRAM Junction, Hot Spot, Limit)
    hud_panel(ui, accent, false, |ui| {
        let badge = if gpu_is_active && state.gpu_core_temp_f.is_some() {
            "RTX 2050 // NVAPI LIVE"
        } else if gpu_is_active {
            "RTX 2050 // PROBING"
        } else {
            "RTX 2050 // SUSPENDED"
        };
        hud_header(ui, accent, "THM //", "GPU THERMAL SENSORS", Some(badge));

        let limit_c = state.gpu_thermal_limit_f.unwrap_or(87.0).max(60.0);
        let core_c = if gpu_is_active {
            state.gpu_core_temp_f.or_else(|| {
                (state.gpu_temp_c > 0).then_some(state.gpu_temp_c as f32)
            })
        } else {
            None
        };
        let vram_c = if gpu_is_active {
            state.gpu_vram_temp_f
        } else {
            None
        };
        let hotspot_c = if gpu_is_active {
            state.gpu_hotspot_temp_f
        } else {
            None
        };
        let thermal_limit = if gpu_is_active {
            state.gpu_thermal_limit_f
        } else {
            None
        };

        ui.columns(4, |cols| {
            thermal_sensor_tile(
                &mut cols[0],
                "GPU TEMPERATURE",
                "CORE DIE",
                core_c,
                limit_c,
                false,
                EMERALD,
            );
            thermal_sensor_tile(
                &mut cols[1],
                "VRAM JUNCTION",
                "MEMORY TEMP",
                vram_c,
                limit_c,
                false,
                CYBER_ICE,
            );
            thermal_sensor_tile(
                &mut cols[2],
                "GPU HOT SPOT",
                "PEAK SENSOR",
                hotspot_c,
                limit_c,
                false,
                AMBER,
            );
            thermal_sensor_tile(
                &mut cols[3],
                "THERMAL LIMIT",
                "THROTTLE CAP",
                thermal_limit,
                100.0,
                true,
                accent.main,
            );
        });
    });

    action
}

fn floating_telemetry(
    ui: &mut egui::Ui,
    component: &str,
    model: &str,
    clock: &str,
    clock_unit: &str,
    usage: u32,
    temperature: u32,
    airflow_phase: f32,
    power_mode: PowerMode,
    active: bool,
    color: Color32,
) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 274.0), egui::Sense::hover());
    let painter = ui.painter().with_clip_rect(rect);
    let center = Pos2::new(rect.center().x, rect.min.y + 190.0);
    let rx = (width * 0.34).min(170.0);
    let ry = 29.0;
    let usage = usage.min(100);
    let speed = match power_mode {
        PowerMode::Quiet => 0.20_f32,
        PowerMode::PowerSaving => 0.42,
        PowerMode::Entertainment => 0.78,
        PowerMode::Performance => 1.45,
    };
    let phase = airflow_phase;
    let gust = (phase * 2.1).sin() * 0.5 + 0.5;
    let glow = Color32::from_rgba_unmultiplied(
        color.r(),
        color.g(),
        color.b(),
        (10.0 + speed * 6.0 + gust * 5.0) as u8,
    );

    painter.text(
        Pos2::new(rect.center().x, rect.min.y + 12.0),
        egui::Align2::CENTER_CENTER,
        component,
        display_font(21.0),
        color,
    );
    painter.text(
        Pos2::new(rect.center().x, rect.min.y + 30.0),
        egui::Align2::CENTER_CENTER,
        model,
        display_font(13.0),
        TEXT_MID,
    );
    if active {
        let clock_rect = painter.text(
            Pos2::new(rect.center().x, rect.min.y + 66.0),
            egui::Align2::CENTER_CENTER,
            clock,
            display_font(47.0),
            TEXT_HI,
        );
        painter.text(
            Pos2::new(clock_rect.max.x + 7.0, clock_rect.center().y + 5.0),
            egui::Align2::LEFT_CENTER,
            clock_unit,
            display_font(13.0),
            color,
        );
    } else {
        let off_alpha = (175.0 + gust * 80.0) as u8;
        painter.text(
            Pos2::new(rect.center().x, rect.min.y + 66.0),
            egui::Align2::CENTER_CENTER,
            "OFF",
            display_font(40.0),
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), off_alpha / 3),
        );
        painter.text(
            Pos2::new(rect.center().x, rect.min.y + 66.0),
            egui::Align2::CENTER_CENTER,
            "OFF",
            display_font(38.0),
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), off_alpha),
        );
    }

    for (scale_x, scale_y, line_width, alpha) in [
        (1.0_f32, 1.0_f32, 2.0_f32, 50),
        (0.78_f32, 0.68_f32, 1.5_f32, 75),
        (0.55_f32, 0.42_f32, 1.2_f32, 55),
    ] {
        let points = ellipse_arc_points(center, rx * scale_x, ry * scale_y, 0.0, TAU, 72);
        painter.add(egui::Shape::line(
            points,
            Stroke::new(
                line_width,
                Color32::from_rgba_unmultiplied(
                    color.r(),
                    color.g(),
                    color.b(),
                    if active { alpha } else { alpha / 4 },
                ),
            ),
        ));
    }

    let progress_sweep = if active {
        TAU * usage as f32 / 100.0
    } else {
        0.0
    };
    if progress_sweep > 0.0 {
        let progress = ellipse_arc_points(
            center,
            rx * 0.78,
            ry * 0.68,
            -PI / 2.0,
            progress_sweep,
            (progress_sweep * 20.0).ceil().max(2.0) as usize,
        );
        painter.add(egui::Shape::line(progress, Stroke::new(2.4_f32, color)));
    }

    if active {
        let spinner_phase = phase - PI / 2.0;
        let spinner = ellipse_arc_points(center, rx, ry, spinner_phase, 1.4 + gust * 0.45, 28);
        painter.add(egui::Shape::line(
            spinner.clone(),
            Stroke::new(5.5_f32, glow),
        ));
        painter.add(egui::Shape::line(spinner, Stroke::new(3.2_f32, color)));
        painter.text(
            center - Vec2::new(0.0, 3.0),
            egui::Align2::CENTER_CENTER,
            format!("{usage}%"),
            display_font(21.0),
            TEXT_HI,
        );
        painter.text(
            center + Vec2::new(0.0, 15.0),
            egui::Align2::CENTER_CENTER,
            "LOAD",
            FontId::monospace(11.0),
            color,
        );
        painter.text(
            Pos2::new(rect.center().x, rect.max.y - 12.0),
            egui::Align2::CENTER_CENTER,
            format!("LOAD  {usage:02}%       TEMP  {temperature}°C"),
            display_font(13.0),
            TEXT_MID,
        );
    } else {
        let off_center = Pos2::new(center.x, rect.max.y - 14.0);
        painter.text(
            off_center,
            egui::Align2::CENTER_CENTER,
            "GPU SUSPENDED  //  POWER SAVING",
            display_font(12.0),
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 160),
        );
    }
}

fn paint_airflow_particles(
    painter: &egui::Painter,
    rect: Rect,
    phase: f32,
    speed: f32,
    cpu_color: Color32,
    gpu_color: Color32,
) {
    let width = rect.width().max(1.0);
    let lanes = [rect.min.y + 132.0, rect.min.y + 151.0];
    let particles_per_lane = 18;

    for (lane_index, lane_y) in lanes.iter().enumerate() {
        for particle_index in 0..particles_per_lane {
            let seed = particle_index as f32 / particles_per_lane as f32;
            let lane_offset = lane_index as f32 * 0.43;
            let travel = (seed + phase / TAU + lane_offset).fract();
            let x = rect.min.x + travel * width;
            let wave = (travel * TAU * 2.0 + lane_index as f32 * 0.8).sin();
            let variation = ((particle_index * 17 + lane_index * 11) % 5) as f32 - 2.0;
            let y = *lane_y + variation + wave * 4.0;
            let blend = travel;
            let color = Color32::from_rgb(
                (cpu_color.r() as f32 + (gpu_color.r() as f32 - cpu_color.r() as f32) * blend)
                    as u8,
                (cpu_color.g() as f32 + (gpu_color.g() as f32 - cpu_color.g() as f32) * blend)
                    as u8,
                (cpu_color.b() as f32 + (gpu_color.b() as f32 - cpu_color.b() as f32) * blend)
                    as u8,
            );
            let tail_len = 6.0 + ((particle_index * 7 + lane_index * 3) % 7) as f32 + speed * 1.5;
            let alpha = (58.0 + speed * 14.0) as u8;
            let glow = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha / 5);
            let tail = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha / 2);
            let head = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha);
            let position = Pos2::new(x, y);
            let tail_start = Pos2::new((x - tail_len).max(rect.min.x), y);
            let tail_end = Pos2::new((x - 2.0).max(rect.min.x), y);

            painter.line_segment([tail_start, tail_end], Stroke::new(3.0_f32, glow));
            painter.line_segment([tail_start, tail_end], Stroke::new(1.0_f32, tail));
            painter.circle_filled(position, 3.0 + speed * 0.15, glow);
            painter.circle_filled(position, 1.4 + speed * 0.12, head);
        }
    }
}

fn ellipse_arc_points(
    center: Pos2,
    radius_x: f32,
    radius_y: f32,
    start_angle: f32,
    sweep: f32,
    steps: usize,
) -> Vec<Pos2> {
    (0..=steps)
        .map(|i| {
            let angle = start_angle + sweep * i as f32 / steps as f32;
            Pos2::new(
                center.x + radius_x * angle.cos(),
                center.y + radius_y * angle.sin(),
            )
        })
        .collect()
}

fn power_profile_button(ui: &mut egui::Ui, selected: &mut PowerMode, mode: PowerMode) {
    let active = *selected == mode;
    let theme = ThemeAccent::from_rgb(mode.accent_rgb());
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), egui::Sense::click());
    let fill = if active {
        Color32::from_rgba_unmultiplied(theme.main.r(), theme.main.g(), theme.main.b(), 24)
    } else if response.hovered() {
        Color32::from_rgba_unmultiplied(theme.main.r(), theme.main.g(), theme.main.b(), 12)
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, 5.0, fill);

    let icon_rect = Rect::from_min_size(
        Pos2::new(rect.center().x - 9.0, rect.min.y + 3.0),
        Vec2::splat(18.0),
    );
    egui::Image::new(power_mode_icon(mode))
        .tint(if active { theme.main } else { TEXT_MID })
        .paint_at(ui, icon_rect);
    ui.painter().text(
        Pos2::new(rect.center().x, rect.min.y + 29.0),
        egui::Align2::CENTER_CENTER,
        mode.label().to_uppercase(),
        display_font(12.0),
        if active { TEXT_HI } else { TEXT_MID },
    );
    if active {
        let underline = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.max.y - 1.0),
            Vec2::new(rect.width() * 0.55, 2.0),
        );
        ui.painter().rect_filled(underline, 1.0, theme.main);
        ui.painter().rect_filled(
            underline.expand2(Vec2::new(2.0, 2.0)),
            2.0,
            Color32::from_rgba_unmultiplied(theme.main.r(), theme.main.g(), theme.main.b(), 45),
        );
    }

    if response.clicked() {
        *selected = mode;
    }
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
    egui::Image::new(icon)
        .tint(icon_col)
        .paint_at(ui, icon_rect);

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

fn thermal_sensor_tile(
    ui: &mut egui::Ui,
    title: &str,
    subtitle: &str,
    temp_c: Option<f32>,
    max_c: f32,
    is_limit: bool,
    base_color: Color32,
) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 78.0), egui::Sense::hover());
    let p = ui.painter();

    let accent_col = match temp_c {
        Some(t) if !is_limit && t >= 82.0 => Color32::from_rgb(255, 82, 82),
        Some(t) if !is_limit && t >= 70.0 => AMBER,
        Some(_) => base_color,
        None => BORDER_DIM,
    };

    p.rect(
        rect,
        6.0,
        BG_PANEL_ALT,
        Stroke::new(1.0_f32, BORDER_DIM),
        egui::StrokeKind::Inside,
    );

    // Top-left accent pip
    p.circle_filled(Pos2::new(rect.min.x + 12.0, rect.min.y + 15.0), 3.0, accent_col);

    // Title
    p.text(
        Pos2::new(rect.min.x + 21.0, rect.min.y + 15.0),
        egui::Align2::LEFT_CENTER,
        title,
        FontId::monospace(9.5),
        TEXT_MID,
    );

    // Value
    let val_text = match temp_c {
        Some(t) => format!("{t:.1}°C"),
        None => "--.-°C".to_owned(),
    };
    p.text(
        Pos2::new(rect.min.x + 12.0, rect.min.y + 42.0),
        egui::Align2::LEFT_CENTER,
        val_text,
        display_font(24.0),
        if temp_c.is_some() { TEXT_HI } else { TEXT_MID },
    );

    // Subtitle (right-aligned next to value)
    p.text(
        Pos2::new(rect.max.x - 10.0, rect.min.y + 44.0),
        egui::Align2::RIGHT_CENTER,
        subtitle,
        FontId::monospace(8.5),
        accent_col,
    );

    // Thermal bar at bottom
    let bar_rect = Rect::from_min_max(
        Pos2::new(rect.min.x + 12.0, rect.max.y - 13.0),
        Pos2::new(rect.max.x - 12.0, rect.max.y - 8.0),
    );
    p.rect_filled(bar_rect, 2.0, Color32::from_rgb(18, 21, 29));
    if let Some(t) = temp_c {
        let ratio = (t / max_c.max(1.0)).clamp(0.0, 1.0);
        let fill_w = bar_rect.width() * ratio;
        if fill_w > 1.0 {
            let fill_rect = Rect::from_min_size(bar_rect.min, Vec2::new(fill_w, bar_rect.height()));
            p.rect_filled(fill_rect, 2.0, accent_col);
        }
    }
}

fn refresh_rate_button(
    ui: &mut egui::Ui,
    accent: ThemeAccent,
    hz: u32,
    subtitle: &str,
    active: bool,
) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 48.0), egui::Sense::click());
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
