use eframe::egui::{self, Color32, FontId, Pos2, Rect, Stroke, Vec2};
use std::f32::consts::{PI, TAU};

use crate::state::{AppState, PowerMode};
use crate::ui::{display_font, ThemeAccent, EMERALD, TEXT_HI, TEXT_MID};

pub fn telemetry_hud(ui: &mut egui::Ui, state: &AppState, accent: ThemeAccent) {
    let airflow_phase = state.airflow_phase;
    let gpu_is_active = state.gpu_active && state.power_mode != PowerMode::PowerSaving;
    let gpu_clock = if gpu_is_active {
        state.gpu_clock_mhz.to_string()
    } else {
        "OFF".to_owned()
    };
    let gpu_clock_unit = if gpu_is_active { "MHz" } else { "" };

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

    let airflow_speed = airflow_speed(state.power_mode);
    paint_airflow_particles(
        &ui.painter().with_clip_rect(telemetry_rect),
        telemetry_rect,
        airflow_phase,
        airflow_speed,
        accent.main,
        EMERALD,
    );
}

pub fn airflow_speed(mode: PowerMode) -> f32 {
    match mode {
        PowerMode::Quiet => 0.24,
        PowerMode::PowerSaving => 0.42,
        PowerMode::Entertainment => 0.88,
        PowerMode::Performance => 1.65,
    }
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

    let progress_sweep = if active { TAU * usage as f32 / 100.0 } else { 0.0 };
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
        let reason = if power_mode == PowerMode::PowerSaving {
            "GPU SUSPENDED  //  POWER SAVING"
        } else {
            "GPU IDLE  //  OPTIMUS PARKED"
        };
        painter.text(
            off_center,
            egui::Align2::CENTER_CENTER,
            reason,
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
