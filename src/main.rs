#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod hardware;
mod logger;
mod state;
mod ui;

use eframe::egui::{self, Color32, CornerRadius, Margin, Pos2, Rect, RichText, Stroke, Vec2};
use config::Settings;
use hardware::{
    apply_charge_threshold, apply_fan_duty, apply_fan_mode, apply_power_mode, apply_switch,
    FanMonitor, FanReadings, GlobalHotkeys, HotkeyEvent, KeyboardController, OsdIcon, OsdMessage,
    OsdOverlay, SystemMonitor, SystemReadings,
};
use state::{ActiveTab, AppState, ChargeMode, FanMode, KeyboardEffectKind, StorageDrive};
use ui::charger::ChargerAction;
use ui::components::charger::{ChargeRequest, StartupRequest};
use ui::components::system::SwitchEvent;
use ui::keyboard::KeyboardAction;
use ui::system::SystemAction;
use ui::{
    paint_hud_grid, ThemeAccent, BG_PANEL, BG_PANEL_ALT, BG_VOID, BORDER_BRIGHT, BORDER_DIM,
    EMERALD, TEXT_HI, TEXT_LOW, TEXT_MID,
};

struct PongoControlCenter {
    state: AppState,
    settings: Settings,
    fan_monitor: FanMonitor,
    system_monitor: SystemMonitor,
    keyboard_ctrl: KeyboardController,
    hotkeys: GlobalHotkeys,
    osd: OsdOverlay,
}

impl PongoControlCenter {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_display_font(&cc.egui_ctx);
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let settings = Settings::load();
        let mut state = AppState::default();
        restore_from_settings(&mut state, &settings);
        let keyboard_ctrl = KeyboardController::new(state.keyboard.brightness);
        state.keyboard.controller_connected = keyboard_ctrl.is_connected();
        let accent = ThemeAccent::from_rgb(state.current_accent_rgb);
        apply_visuals(&cc.egui_ctx, accent);
        let mut app = Self {
            state,
            settings,
            fan_monitor: FanMonitor::start(),
            system_monitor: SystemMonitor::start(),
            keyboard_ctrl,
            hotkeys: GlobalHotkeys::start(cc.egui_ctx.clone()),
            osd: OsdOverlay::start(),
        };
        if hardware::bridge().is_some() {
            logger::info(
                "OEM",
                &format!(
                    "Control bridge online (FlexiCharger supported: {})",
                    hardware::flexicharger_supported()
                ),
            );
        } else {
            logger::warn("OEM", "Control bridge unavailable: OEM DLLs not found");
        }
        if app.settings.apply_on_startup {
            logger::info("BOOT", "Apply on startup enabled -> re-applying saved profile");
            app.apply_saved_settings(true);
        }
        app
    }

    fn capture_settings(&mut self) {
        self.settings.power_mode = self.state.power_mode;
        self.settings.fan_mode = self.state.fan_mode;
        self.settings.custom_fan_duty = self.state.custom_fan_duty;
        self.settings.charge_mode = self.state.charger.mode;
        self.settings.custom_charge_start = self.state.charger.custom_start;
        self.settings.custom_charge_stop = self.state.charger.custom_stop;
        self.settings.win_key_lock = self.state.prefs.win_key_lock;
        self.settings.swap_win_fn = self.state.prefs.swap_win_fn;
        self.settings.fn_key_lock = self.state.prefs.fn_key_lock;
        self.settings.touchpad = self.state.prefs.touchpad;
        self.settings.camera = self.state.prefs.camera;
        self.settings.airplane = self.state.prefs.airplane;
        self.settings.blue_light_filter = self.state.blue_light_filter;
        self.settings.apply_on_startup = self.state.apply_on_startup;
        if let Err(err) = self.settings.save() {
            logger::error("CFG", &format!("Could not save settings: {err}"));
        }
    }

    fn apply_saved_settings(&mut self, announce: bool) {
        self.capture_settings();
        let report = hardware::apply_settings(&self.settings);
        let mut errors = Vec::new();
        if let Some(bridge) = hardware::bridge() {
            if !apply_power_mode(bridge, self.settings.power_mode).applied() {
                errors.push("power mode".to_owned());
            }
            let outcome = match self.settings.fan_mode {
                FanMode::Custom => apply_fan_duty(bridge, self.settings.custom_fan_duty),
                mode => apply_fan_mode(bridge, mode),
            };
            if !outcome.applied() {
                errors.push("fan mode".to_owned());
            }
        } else {
            errors.push("OEM bridge unavailable".to_owned());
        }
        if !report.power_plan {
            errors.push("windows power plan".to_owned());
        }
        if !report.blue_light {
            errors.push("blue light".to_owned());
        }

        self.state.last_apply_ok = errors.is_empty();
        self.state.last_apply_error = if errors.is_empty() {
            None
        } else {
            Some(errors.join(", "))
        };

        if announce {
            logger::info(
                "BOOT",
                &format!(
                    "Applied startup profile (ok={}, issues={:?})",
                    self.state.last_apply_ok, self.state.last_apply_error
                ),
            );
        }
    }

    fn handle_switch(&mut self, event: SwitchEvent, value: bool) {
        match event {
            SwitchEvent::Airplane => {
                hardware::set_airplane_mode(value);
            }
            SwitchEvent::CapsLock | SwitchEvent::NumLock | SwitchEvent::ScrLock => {
                // Indicator keys: the toggle is a user preference only, the
                // real state keeps coming from GetKeyState telemetry.
            }
            SwitchEvent::WinKeyLock
            | SwitchEvent::SwapWinFn
            | SwitchEvent::FnKeyLock
            | SwitchEvent::Touchpad
            | SwitchEvent::Camera => {
                // EC feature bit write, persisted through AppSettings so the
                // firmware keeps the switch state across reboots.
                if let Some(bridge) = hardware::bridge() {
                    apply_switch(bridge, switch_index(event), value);
                }
            }
        }
    }

    fn apply_charge_request(&mut self, request: ChargeRequest) {
        self.state.charger.mode = request.mode;
        self.state.charger.custom_start = request.start;
        self.state.charger.custom_stop = request.stop;
        if !hardware::flexicharger_supported() {
            logger::warn("CHG", "FlexiCharger firmware capability not reported by powerlife");
        }
        if let Some(bridge) = hardware::bridge() {
            let (start, stop) = match request.mode {
                ChargeMode::Maximum => (95_u8, 100_u8),
                ChargeMode::Recommended => (70, 80),
                ChargeMode::Custom => (request.start, request.stop),
            };
            apply_charge_threshold(bridge, start, stop);
        }
    }

    fn show_effect_osd(&self, icon: OsdIcon, accent: ThemeAccent, title: &str, subtitle: &str) {
        let idx = KeyboardEffectKind::ALL
            .iter()
            .position(|k| *k == self.state.keyboard.selected_effect)
            .unwrap_or(0);
        self.osd.show(OsdMessage {
            icon,
            subtitle: subtitle.to_owned(),
            title: title.to_owned(),
            accent_rgb: [accent.main.r(), accent.main.g(), accent.main.b()],
            index: idx,
            total: KeyboardEffectKind::ALL.len(),
        });
    }

    fn resume_active_effect(&mut self, accent: ThemeAccent, show_osd: bool) {
        self.state.keyboard.lighting_off = false;
        if self.state.keyboard.brightness == 0 {
            self.state.keyboard.brightness = 4;
            self.keyboard_ctrl.set_brightness(
                4,
                self.state.keyboard.selected_effect,
                self.state.keyboard.color,
                self.state.keyboard.effect_running,
            );
        }

        let active = self.state.keyboard.selected_effect;
        if active == KeyboardEffectKind::Static {
            self.state.keyboard.effect_running = false;
            self.keyboard_ctrl.apply_static(self.state.keyboard.color);
        } else {
            self.state.keyboard.effect_running = true;
            self.keyboard_ctrl.start_effect(active);
        }

        if show_osd {
            let idx = KeyboardEffectKind::ALL
                .iter()
                .position(|k| *k == active)
                .unwrap_or(0);
            self.show_effect_osd(
                OsdIcon::from(active),
                accent,
                &active.label().to_uppercase(),
                &format!(
                    "BACKLIGHT ON  //  {}/{}",
                    idx + 1,
                    KeyboardEffectKind::ALL.len()
                ),
            );
        }
    }

    fn turn_off_lighting(&mut self, accent: ThemeAccent, show_osd: bool) {
        self.state.keyboard.lighting_off = true;
        self.state.keyboard.effect_running = false;
        self.keyboard_ctrl.stop_lighting();
        if show_osd {
            self.show_effect_osd(
                OsdIcon::Backlight,
                accent,
                "BACKLIGHT KEYBOARD OFF",
                "KEYBOARD FX  //  OFF",
            );
        }
    }

    fn toggle_lighting(&mut self, accent: ThemeAccent) {
        if self.state.keyboard.lighting_off {
            logger::info("KB-CTRL", "Toggle lighting -> ON (resuming active effect)");
            self.resume_active_effect(accent, true);
        } else {
            logger::info("KB-CTRL", "Toggle lighting -> OFF");
            self.turn_off_lighting(accent, true);
        }
    }

    fn cycle_effect(&mut self, delta: isize, accent: ThemeAccent) {
        let all = KeyboardEffectKind::ALL;
        let cur = all
            .iter()
            .position(|k| *k == self.state.keyboard.selected_effect)
            .unwrap_or(0) as isize;
        let next_idx = (cur + delta).rem_euclid(all.len() as isize) as usize;
        let next = all[next_idx];

        self.state.keyboard.selected_effect = next;
        self.state.keyboard.lighting_off = false;
        if self.state.keyboard.brightness == 0 {
            self.state.keyboard.brightness = 4;
            self.keyboard_ctrl.set_brightness(4, next, self.state.keyboard.color, false);
        }
        if next == KeyboardEffectKind::Static {
            self.state.keyboard.effect_running = false;
            self.keyboard_ctrl.apply_static(self.state.keyboard.color);
        } else {
            self.state.keyboard.effect_running = true;
            self.keyboard_ctrl.start_effect(next);
        }

        self.show_effect_osd(
            OsdIcon::from(next),
            accent,
            &next.label().to_uppercase(),
            &format!("KEYBOARD FX  //  {}/{}", next_idx + 1, all.len()),
        );
    }
}

fn switch_index(event: SwitchEvent) -> u8 {
    match event {
        SwitchEvent::WinKeyLock => 1,
        SwitchEvent::SwapWinFn => 2,
        SwitchEvent::FnKeyLock => 3,
        SwitchEvent::Touchpad => 4,
        SwitchEvent::Camera => 5,
        SwitchEvent::Airplane => 6,
        SwitchEvent::CapsLock => 7,
        SwitchEvent::NumLock => 8,
        SwitchEvent::ScrLock => 9,
    }
}

fn restore_from_settings(state: &mut AppState, settings: &Settings) {
    state.power_mode = settings.power_mode;
    state.current_accent_rgb = settings.power_mode.accent_rgb();
    state.fan_mode = settings.fan_mode;
    state.custom_fan_duty = settings.custom_fan_duty;
    state.charger.mode = settings.charge_mode;
    state.charger.custom_start = settings.custom_charge_start;
    state.charger.custom_stop = settings.custom_charge_stop;
    state.prefs.win_key_lock = settings.win_key_lock;
    state.prefs.swap_win_fn = settings.swap_win_fn;
    state.prefs.fn_key_lock = settings.fn_key_lock;
    state.prefs.touchpad = settings.touchpad;
    state.prefs.camera = settings.camera;
    state.prefs.airplane = settings.airplane;
    state.blue_light_filter = settings.blue_light_filter;
    state.apply_on_startup = settings.apply_on_startup;
}

fn install_display_font(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let mut display_fonts = vec!["Ubuntu-Light".to_owned()];

    if let Some(windows_dir) = std::env::var_os("WINDIR") {
        let font_path = std::path::Path::new(&windows_dir)
            .join("Fonts")
            .join("bahnschrift.ttf");
        match std::fs::read(&font_path) {
            Ok(data) => {
                fonts.font_data.insert(
                    "pongo_bahnschrift".to_owned(),
                    std::sync::Arc::new(egui::FontData::from_owned(data)),
                );
                display_fonts.insert(0, "pongo_bahnschrift".to_owned());
            }
            Err(error) => {
                logger::warn(
                    "FONT",
                    &format!(
                        "Could not load {} ({error}); using egui built-in font",
                        font_path.display()
                    ),
                );
            }
        }
    } else {
        logger::warn("FONT", "WINDIR is unset; using egui built-in font");
    }

    fonts
        .families
        .insert(egui::FontFamily::Name("HudDisplay".into()), display_fonts);
    ctx.set_fonts(fonts);
}

fn apply_visuals(ctx: &egui::Context, accent: ThemeAccent) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG_VOID;
    visuals.window_fill = BG_VOID;
    visuals.extreme_bg_color = BG_PANEL_ALT;
    visuals.selection.bg_fill = accent.dim;
    visuals.selection.stroke = Stroke::new(1.0_f32, accent.main);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_DIM);
    visuals.widgets.inactive.bg_fill = BG_PANEL_ALT;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, accent.main);
    ctx.set_visuals(visuals);
}

impl eframe::App for PongoControlCenter {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut ec_hw_toggle: Option<bool> = None;
        if let Some(result) = self.fan_monitor.try_latest() {
            match result {
                Ok(readings) => {
                    // Detect hardware Fn + Numpad * backlight toggle from EC brightness transition
                    if let (Some(prev_b), Some(kb)) =
                        (self.state.keyboard.hw_brightness, readings.keyboard)
                    {
                        if prev_b > 0 && kb.brightness == 0 && !self.state.keyboard.lighting_off {
                            ec_hw_toggle = Some(false);
                        } else if prev_b == 0 && kb.brightness > 0 && self.state.keyboard.lighting_off
                        {
                            ec_hw_toggle = Some(true);
                        }
                    }
                    apply_fan_readings(&mut self.state, readings);
                }
                Err(error) => {
                    if self.state.fan_monitor_error.as_deref() != Some(error.as_str()) {
                        logger::error("FAN-MON", &error);
                    }
                    self.state.cpu_fan_rpm = None;
                    self.state.cpu_fan_pct = None;
                    self.state.gpu_fan_rpm = None;
                    self.state.gpu_fan_pct = None;
                    self.state.fan_monitor_connected = false;
                    self.state.fan_monitor_error = Some(error);
                }
            }
        }

        if let Some(sys) = self.system_monitor.try_latest() {
            apply_system_readings(&mut self.state, sys);
        }

        // Mirror real-time outgoing RGB color & connection status from KeyboardController
        self.state.keyboard.controller_connected = self.keyboard_ctrl.is_connected();
        if let Some(live_rgb) = self.keyboard_ctrl.live_rgb() {
            self.state.keyboard.live_output_rgb = Some(live_rgb);
        }

        // Smoothly animate accent color when PowerMode changes
        let target = self.state.power_mode.accent_rgb();
        let mut animating = false;
        let dt = ctx.input(|i| i.stable_dt).clamp(0.008, 0.05);
        let speed = (dt * 10.0).min(1.0);
        for c in 0..3 {
            let diff = target[c] - self.state.current_accent_rgb[c];
            if diff.abs() > 0.6 {
                self.state.current_accent_rgb[c] += diff * speed;
                animating = true;
            } else {
                self.state.current_accent_rgb[c] = target[c];
            }
        }
        if animating {
            ctx.request_repaint();
        }

        let accent = ThemeAccent::from_rgb(self.state.current_accent_rgb);
        apply_visuals(ctx, accent);

        // Sync hardware Fn + Numpad * backlight toggle detected from EC
        if let Some(turn_on) = ec_hw_toggle {
            if turn_on {
                logger::info("EC-SYNC", "Hardware Fn+Numpad* ON detected -> resuming effect");
                self.resume_active_effect(accent, true);
            } else {
                logger::info("EC-SYNC", "Hardware Fn+Numpad* OFF detected -> stopping effect");
                self.turn_off_lighting(accent, true);
            }
        }

        // Handle global Ctrl+Alt + Left/Right (cycle FX) and Ctrl+Alt + Numpad* (toggle ON/OFF)
        for ev in self.hotkeys.drain() {
            match ev {
                HotkeyEvent::PrevEffect => self.cycle_effect(-1, accent),
                HotkeyEvent::NextEffect => self.cycle_effect(1, accent),
                HotkeyEvent::ToggleLighting => self.toggle_lighting(accent),
            }
        }

        // Custom Borderless Top Cockpit Bar
        egui::TopBottomPanel::top("hud_topbar")
            .exact_height(56.0)
            .frame(
                egui::Frame::new()
                    .fill(BG_PANEL)
                    .stroke(Stroke::new(1.0_f32, BORDER_DIM))
                    .inner_margin(Margin::symmetric(16, 8)),
            )
            .show(ctx, |ui| {
                let bar_rect = ui.max_rect();
                let drag_resp =
                    ui.interact(bar_rect, ui.id().with("titlebar_drag"), egui::Sense::drag());
                if drag_resp.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }

                ui.horizontal_centered(|ui| {
                    // Brand vertical LED strip tinted with active profile accent
                    let (badge_rect, _) =
                        ui.allocate_exact_size(Vec2::new(6.0, 26.0), egui::Sense::hover());
                    ui.painter().rect_filled(badge_rect, 2.0, accent.main);
                    ui.add_space(4.0);

                    ui.vertical(|ui| {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("PONGO // 725")
                                .monospace()
                                .size(14.5)
                                .strong()
                                .color(TEXT_HI),
                        );
                        ui.label(
                            RichText::new(format!(
                                "MODE // {}",
                                self.state.power_mode.label().to_uppercase()
                            ))
                            .monospace()
                            .size(8.5)
                            .color(accent.main),
                        );
                    });

                    ui.add_space(28.0);

                    // Integrated Cockpit Tab Switcher
                    let tabs = [
                        (ActiveTab::System, "01", "SYSTEM"),
                        (ActiveTab::KeyboardLed, "02", "RGB DECK"),
                        (ActiveTab::FlexiCharger, "03", "CHARGER"),
                    ];

                    for (tab, num, label) in tabs {
                        let sel = self.state.active_tab == tab;
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::new(124.0, 34.0), egui::Sense::click());
                        let p = ui.painter();

                        let fill = if sel {
                            accent.dim
                        } else if resp.hovered() {
                            BG_PANEL_ALT
                        } else {
                            Color32::TRANSPARENT
                        };
                        let stroke = if sel {
                            Stroke::new(1.2_f32, accent.main)
                        } else if resp.hovered() {
                            Stroke::new(1.0_f32, BORDER_BRIGHT)
                        } else {
                            Stroke::new(1.0_f32, BORDER_DIM)
                        };

                        p.rect(rect, 4.0, fill, stroke, egui::StrokeKind::Inside);

                        if sel {
                            let led = Rect::from_min_max(
                                Pos2::new(rect.min.x + 14.0, rect.max.y - 2.5),
                                Pos2::new(rect.max.x - 14.0, rect.max.y),
                            );
                            p.rect_filled(led, 1.0, accent.main);
                        }

                        p.text(
                            Pos2::new(rect.min.x + 12.0, rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            num,
                            egui::FontId::monospace(10.5),
                            if sel { accent.main } else { TEXT_LOW },
                        );
                        p.text(
                            Pos2::new(rect.min.x + 34.0, rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            label,
                            egui::FontId::monospace(11.5),
                            if sel { TEXT_HI } else { TEXT_MID },
                        );

                        if resp.clicked() {
                            self.state.active_tab = tab;
                        }
                        ui.add_space(6.0);
                    }

                    // Right side: Mock badge + custom vector window buttons
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (c_rect, c_resp) =
                            ui.allocate_exact_size(Vec2::splat(30.0), egui::Sense::click());
                        let cp = ui.painter();
                        let close_red = Color32::from_rgb(239, 68, 68);
                        cp.rect(
                            c_rect,
                            4.0,
                            if c_resp.hovered() {
                                close_red
                            } else {
                                BG_PANEL_ALT
                            },
                            Stroke::new(
                                1.0_f32,
                                if c_resp.hovered() {
                                    close_red
                                } else {
                                    BORDER_DIM
                                },
                            ),
                            egui::StrokeKind::Inside,
                        );
                        let c_col = if c_resp.hovered() { TEXT_HI } else { TEXT_MID };
                        let s = 5.0_f32;
                        let cc = c_rect.center();
                        cp.line_segment(
                            [Pos2::new(cc.x - s, cc.y - s), Pos2::new(cc.x + s, cc.y + s)],
                            Stroke::new(1.5_f32, c_col),
                        );
                        cp.line_segment(
                            [Pos2::new(cc.x + s, cc.y - s), Pos2::new(cc.x - s, cc.y + s)],
                            Stroke::new(1.5_f32, c_col),
                        );
                        if c_resp.clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }

                        ui.add_space(6.0);

                        let (m_rect, m_resp) =
                            ui.allocate_exact_size(Vec2::splat(30.0), egui::Sense::click());
                        let mp = ui.painter();
                        mp.rect(
                            m_rect,
                            4.0,
                            if m_resp.hovered() {
                                BORDER_DIM
                            } else {
                                BG_PANEL_ALT
                            },
                            Stroke::new(1.0_f32, BORDER_DIM),
                            egui::StrokeKind::Inside,
                        );
                        let mc = m_rect.center();
                        mp.line_segment(
                            [
                                Pos2::new(mc.x - 5.5, mc.y + 1.0),
                                Pos2::new(mc.x + 5.5, mc.y + 1.0),
                            ],
                            Stroke::new(1.6_f32, TEXT_MID),
                        );
                        if m_resp.clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        }

                        ui.add_space(12.0);

                        let (badge_text, badge_color) =
                            if self.state.fan_monitor_connected && self.state.system_monitor_connected {
                                ("MONITOR // LIVE", EMERALD)
                            } else if self.state.system_monitor_connected {
                                ("MONITOR // PARTIAL", accent.main)
                            } else {
                                ("MONITOR // INIT", TEXT_MID)
                            };
                        egui::Frame::new()
                            .fill(BG_PANEL_ALT)
                            .stroke(Stroke::new(1.0_f32, accent.border))
                            .corner_radius(CornerRadius::same(4))
                            .inner_margin(Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(badge_text)
                                        .monospace()
                                        .size(10.0)
                                        .color(badge_color),
                                );
                            });
                    });
                });
            });

        // Main HUD Canvas
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG_VOID)
                    .stroke(Stroke::new(1.0_f32, BORDER_DIM))
                    .inner_margin(Margin::same(16)),
            )
            .show(ctx, |ui| {
                paint_hud_grid(ui.painter(), ui.max_rect());

                egui::ScrollArea::vertical().show(ui, |ui| match self.state.active_tab {
                    ActiveTab::System => {
                        let actions = ui::system::render(ui, &mut self.state, accent);
                        for action in actions {
                            match action {
                                SystemAction::SetRefreshRate(hz) => {
                                    if let Ok(applied) = hardware::set_display_refresh_hz(hz) {
                                        self.state.display_refresh_hz = applied;
                                    }
                                }
                                SystemAction::SetPowerMode(mode) => {
                                    self.state.power_mode = mode;
                                    if let Some(bridge) = hardware::bridge() {
                                        apply_power_mode(bridge, mode);
                                    }
                                    hardware::set_power_mode(mode);
                                    self.capture_settings();
                                }
                                SystemAction::SetFanMode { mode, duty } => {
                                    self.state.fan_mode = mode;
                                    self.state.custom_fan_duty = duty;
                                    if let Some(bridge) = hardware::bridge() {
                                        if mode == FanMode::Custom {
                                            apply_fan_duty(bridge, duty);
                                        } else {
                                            apply_fan_mode(bridge, mode);
                                        }
                                    }
                                    self.capture_settings();
                                }
                                SystemAction::SetSwitch(event, value) => {
                                    self.handle_switch(event, value);
                                    self.capture_settings();
                                }
                                SystemAction::SetBlueLight(level) => {
                                    hardware::set_blue_light_filter(level);
                                    self.capture_settings();
                                }
                            }
                        }
                    }
                    ActiveTab::KeyboardLed => {
                        let actions = ui::keyboard::render(ui, &mut self.state, accent);
                        for action in actions {
                            match action {
                                KeyboardAction::ApplyStatic(rgb) => {
                                    self.keyboard_ctrl.apply_static(rgb);
                                }
                                KeyboardAction::StartEffect(kind) => {
                                    self.keyboard_ctrl.start_effect(kind);
                                    let idx = KeyboardEffectKind::ALL
                                        .iter()
                                        .position(|k| *k == kind)
                                        .unwrap_or(0);
                                    self.show_effect_osd(
                                        OsdIcon::from(kind),
                                        accent,
                                        &kind.label().to_uppercase(),
                                        &format!(
                                            "KEYBOARD FX  //  {}/{}",
                                            idx + 1,
                                            KeyboardEffectKind::ALL.len()
                                        ),
                                    );
                                }
                                KeyboardAction::ToggleLighting => {
                                    self.toggle_lighting(accent);
                                }
                                KeyboardAction::SetBrightness(lvl) => {
                                    if lvl == 0 {
                                        self.turn_off_lighting(accent, true);
                                    } else {
                                        self.keyboard_ctrl.set_brightness(
                                            lvl,
                                            self.state.keyboard.selected_effect,
                                            self.state.keyboard.color,
                                            self.state.keyboard.effect_running,
                                        );
                                        if self.state.keyboard.selected_effect
                                            != KeyboardEffectKind::Static
                                            && !self.state.keyboard.effect_running
                                        {
                                            self.state.keyboard.effect_running = true;
                                            self.keyboard_ctrl
                                                .start_effect(self.state.keyboard.selected_effect);
                                        }
                                        let title = format!("BRIGHTNESS {}%", lvl * 25);
                                        self.show_effect_osd(
                                            OsdIcon::Backlight,
                                            accent,
                                            &title,
                                            "KEYBOARD LUM // LEVEL",
                                        );
                                    }
                                }
                                KeyboardAction::SetSleepTimer {
                                    enabled,
                                    hours,
                                    minutes,
                                    seconds,
                                } => {
                                    self.keyboard_ctrl
                                        .set_sleep_timer(enabled, hours, minutes, seconds);
                                }
                            }
                        }
                    }
                    ActiveTab::FlexiCharger => {
                        let actions = ui::charger::render(ui, &mut self.state, accent);
                        for action in actions {
                            match action {
                                ChargerAction::ChargePolicy(request) => {
                                    self.apply_charge_request(request);
                                    self.capture_settings();
                                }
                                ChargerAction::Startup(request) => match request {
                                    StartupRequest::ToggleApplyOnStartup(value) => {
                                        self.state.apply_on_startup = value;
                                        self.capture_settings();
                                    }
                                    StartupRequest::ApplyNow => {
                                        self.apply_saved_settings(true);
                                    }
                                    StartupRequest::SaveNow => {
                                        self.capture_settings();
                                        logger::info("CFG", "Profile saved");
                                    }
                                },
                            }
                        }
                    }
                });
            });
    }
}

fn apply_fan_readings(state: &mut AppState, readings: FanReadings) {
    state.cpu_fan_rpm = readings.cpu_rpm;
    state.cpu_fan_pct = Some(readings.cpu_duty_pct);
    state.gpu_fan_rpm = readings.gpu_rpm;
    state.gpu_fan_pct = Some(readings.gpu_duty_pct);
    if let Some(temp) = readings.cpu_temp_c {
        state.cpu_temp_c = temp;
    }
    if let Some(temp) = readings.gpu_temp_c {
        state.gpu_temp_c = temp;
    }
    if let Some(kb) = readings.keyboard {
        state.keyboard.hw_color = Some(kb.color);
        state.keyboard.hw_brightness = Some(kb.brightness);

        // Initial hardware sync on startup (never overwrite once user controls RGB here)
        if !state.keyboard.hw_synced {
            state.keyboard.color = kb.color;
            state.keyboard.brightness = kb.brightness;
            state.keyboard.sleep_timer_enabled = kb.sleep_enabled;
            state.keyboard.sleep_hours = kb.sleep_hours;
            state.keyboard.sleep_minutes = kb.sleep_minutes;
            state.keyboard.sleep_seconds = kb.sleep_seconds;
            state.keyboard.hw_synced = true;
        }
    }
    state.fan_monitor_connected = true;
    state.fan_monitor_error = None;
}

fn apply_system_readings(state: &mut AppState, sys: SystemReadings) {
    state.system_monitor_connected = true;
    if let Some(mhz) = sys.cpu_clock_mhz {
        state.cpu_clock_mhz = mhz;
    }
    if let Some(pct) = sys.cpu_usage_pct {
        state.cpu_usage_pct = pct;
    }
    state.gpu_active = sys.gpu_active;
    if let Some(mhz) = sys.gpu_clock_mhz {
        state.gpu_clock_mhz = mhz;
    }
    if let Some(temp) = sys.gpu_temp_c {
        state.gpu_temp_c = temp;
    }
    if let Some(pct) = sys.gpu_usage_pct {
        state.gpu_usage_pct = pct;
    } else if !sys.gpu_active {
        state.gpu_usage_pct = 0;
    }
    if sys.gpu_active {
        state.gpu_core_temp_f = sys.gpu_thermals.core_temp_c;
        state.gpu_vram_temp_f = sys.gpu_thermals.memory_junction_c;
        state.gpu_hotspot_temp_f = sys.gpu_thermals.hot_spot_c;
        state.gpu_thermal_limit_f = sys.gpu_thermals.thermal_limit_c;
        state.gpu_vram_used_mb = sys.gpu_vram.used_mb;
        state.gpu_vram_total_mb = sys.gpu_vram.total_mb;
    } else {
        state.gpu_core_temp_f = None;
        state.gpu_vram_temp_f = None;
        state.gpu_hotspot_temp_f = None;
        state.gpu_thermal_limit_f = None;
        state.gpu_vram_used_mb = None;
        state.gpu_vram_total_mb = None;
    }
    state.mem_usage_pct = sys.mem_usage_pct;
    state.mem_total_gb = sys.mem_total_gb;
    if !sys.drives.is_empty() {
        state.drives = sys
            .drives
            .into_iter()
            .map(|d| StorageDrive {
                letter: d.letter,
                used_pct: d.used_pct,
                total_gb: d.total_gb,
            })
            .collect();
    }
    if let Some(pct) = sys.battery.percent {
        state.charger.battery_percent = pct;
    }
    state.charger.is_plugged_in = sys.battery.is_plugged_in;
    state.charger.is_charging = sys.battery.is_charging;
    state.prefs.caps_lock = sys.lock_keys.caps_lock;
    state.prefs.num_lock = sys.lock_keys.num_lock;
    state.prefs.scr_lock = sys.lock_keys.scr_lock;
    if let Some(hz) = sys.display_refresh_hz {
        state.display_refresh_hz = hz;
    }
}

fn main() -> eframe::Result {
    logger::init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("PONGO // 725 Control HUD")
            .with_decorations(false)
            .with_inner_size([1040.0, 720.0])
            .with_min_inner_size([920.0, 620.0]),
        ..Default::default()
    };

    eframe::run_native(
        "PONGO // 725 Control HUD",
        options,
        Box::new(|cc| Ok(Box::new(PongoControlCenter::new(cc)))),
    )
}
