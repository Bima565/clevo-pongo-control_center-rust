use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Stroke, Vec2};

use crate::state::{AppState, PowerMode};
use crate::ui::{
    display_font, ThemeAccent, BG_PANEL_ALT, BORDER_BRIGHT, BORDER_DIM, TEXT_HI, TEXT_MID,
};

pub fn power_mode_strip(
    ui: &mut egui::Ui,
    state: &mut AppState,
    accent: ThemeAccent,
) -> Option<PowerMode> {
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
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(state.power_mode.label().to_uppercase())
                    .font(display_font(10.5))
                    .strong()
                    .color(accent.main),
            );
            ui.label(
                RichText::new("ACTIVE")
                    .monospace()
                    .size(9.0)
                    .color(TEXT_MID),
            );
        });
    });
    ui.add_space(8.0);
    let mut picked = None;
    ui.horizontal(|ui| {
        let spacing = 8.0;
        let total_spacing = spacing * 3.0;
        let btn_w = ((ui.available_width() - total_spacing) / 4.0).max(0.0);
        for (i, mode) in PowerMode::ALL.iter().copied().enumerate() {
            if power_profile_button(ui, &mut state.power_mode, mode, btn_w) {
                picked = Some(mode);
            }
            if i < 3 {
                ui.add_space(spacing);
            }
        }
    });
    picked
}

fn power_profile_button(
    ui: &mut egui::Ui,
    selected: &mut PowerMode,
    mode: PowerMode,
    width: f32,
) -> bool {
    let active = *selected == mode;
    let theme = ThemeAccent::from_rgb(mode.accent_rgb());
    let height = 52.0;
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::click());
    let p = ui.painter();

    let fill = if active {
        Color32::from_rgba_unmultiplied(theme.main.r(), theme.main.g(), theme.main.b(), 28)
    } else if response.hovered() {
        Color32::from_rgba_unmultiplied(theme.main.r(), theme.main.g(), theme.main.b(), 14)
    } else {
        BG_PANEL_ALT
    };
    let border = if active {
        Stroke::new(1.2_f32, theme.main)
    } else if response.hovered() {
        Stroke::new(1.0_f32, BORDER_BRIGHT)
    } else {
        Stroke::new(1.0_f32, BORDER_DIM)
    };
    p.rect(rect, 6.0, fill, border, egui::StrokeKind::Inside);

    if active {
        let accent_bar = Rect::from_min_max(
            Pos2::new(rect.min.x + 2.0, rect.min.y + 10.0),
            Pos2::new(rect.min.x + 4.0, rect.max.y - 10.0),
        );
        p.rect_filled(accent_bar, 1.0, theme.main);
    }

    let icon_center = Pos2::new(rect.min.x + 24.0, rect.center().y);
    let icon_rect = Rect::from_center_size(icon_center, Vec2::splat(20.0));
    egui::Image::new(power_mode_icon(mode))
        .tint(if active { theme.main } else { TEXT_MID })
        .paint_at(ui, icon_rect);

    let text_x = rect.min.x + 42.0;
    p.text(
        Pos2::new(text_x, rect.center().y - 7.0),
        egui::Align2::LEFT_CENTER,
        mode.label().to_uppercase(),
        display_font(11.5),
        if active { TEXT_HI } else { TEXT_MID },
    );
    let sub = match mode {
        PowerMode::Performance => "MAX POWER",
        PowerMode::Entertainment => "BALANCED",
        PowerMode::PowerSaving => "EFFICIENT",
        PowerMode::Quiet => "LOW NOISE",
    };
    p.text(
        Pos2::new(text_x, rect.center().y + 8.0),
        egui::Align2::LEFT_CENTER,
        sub,
        FontId::monospace(8.5),
        if active {
            Color32::from_rgba_unmultiplied(theme.main.r(), theme.main.g(), theme.main.b(), 210)
        } else {
            TEXT_MID
        },
    );

    if active {
        p.circle_filled(
            Pos2::new(rect.max.x - 12.0, rect.min.y + 12.0),
            3.0,
            theme.main,
        );
    }

    if response.clicked() {
        *selected = mode;
        return true;
    }
    false
}

fn power_mode_icon(mode: PowerMode) -> egui::ImageSource<'static> {
    match mode {
        PowerMode::Performance => egui::include_image!("../../../../assets/mode/performance.svg"),
        PowerMode::Entertainment => {
            egui::include_image!("../../../../assets/mode/entertainment.svg")
        }
        PowerMode::PowerSaving => egui::include_image!("../../../../assets/mode/power_saving.svg"),
        PowerMode::Quiet => egui::include_image!("../../../../assets/mode/quiet.svg"),
    }
}
