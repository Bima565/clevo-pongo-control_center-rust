#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod hardware;
mod state;
mod ui;

use eframe::egui::{self, Color32, CornerRadius, Margin, Pos2, Rect, RichText, Stroke, Vec2};
use hardware::{FanMonitor, FanReadings};
use state::{ActiveTab, AppState};
use ui::{
    paint_hud_grid, ThemeAccent, BG_PANEL, BG_PANEL_ALT, BG_VOID, BORDER_BRIGHT, BORDER_DIM,
    TEXT_HI, TEXT_LOW, TEXT_MID,
};

struct PongoControlCenter {
    state: AppState,
    fan_monitor: FanMonitor,
}

impl PongoControlCenter {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_display_font(&cc.egui_ctx);
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let state = AppState::default();
        let accent = ThemeAccent::from_rgb(state.current_accent_rgb);
        apply_visuals(&cc.egui_ctx, accent);
        Self {
            state,
            fan_monitor: FanMonitor::start(),
        }
    }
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
                eprintln!(
                    "Could not load {} ({error}); using egui's built-in display font.",
                    font_path.display()
                );
            }
        }
    } else {
        eprintln!("WINDIR is unset; using egui's built-in display font.");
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
        if let Some(result) = self.fan_monitor.try_latest() {
            match result {
                Ok(readings) => apply_fan_readings(&mut self.state, readings),
                Err(error) => {
                    self.state.cpu_fan_rpm = None;
                    self.state.cpu_fan_pct = None;
                    self.state.gpu_fan_rpm = None;
                    self.state.gpu_fan_pct = None;
                    self.state.fan_monitor_connected = false;
                    self.state.fan_monitor_error = Some(error);
                }
            }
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

                        egui::Frame::new()
                            .fill(BG_PANEL_ALT)
                            .stroke(Stroke::new(1.0_f32, accent.border))
                            .corner_radius(CornerRadius::same(4))
                            .inner_margin(Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new("PREVIEW // MOCK")
                                        .monospace()
                                        .size(10.0)
                                        .color(accent.main),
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
                    ActiveTab::System => ui::system::render(ui, &mut self.state, accent),
                    ActiveTab::KeyboardLed => ui::keyboard::render(ui, &mut self.state, accent),
                    ActiveTab::FlexiCharger => ui::charger::render(ui, &mut self.state, accent),
                });
            });
    }
}

fn apply_fan_readings(state: &mut AppState, readings: FanReadings) {
    state.cpu_fan_rpm = readings.cpu_rpm;
    state.cpu_fan_pct = Some(readings.cpu_duty_pct);
    state.gpu_fan_rpm = readings.gpu_rpm;
    state.gpu_fan_pct = Some(readings.gpu_duty_pct);
    state.fan_monitor_connected = true;
    state.fan_monitor_error = None;
}

fn main() -> eframe::Result {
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
