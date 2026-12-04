use eframe::egui::{self, Color32, FontId, Pos2, Rect, Stroke, Vec2};

use crate::state::AppState;
use crate::ui::components::common::{hud_header, hud_panel};
use crate::ui::{ThemeAccent, BG_PANEL_ALT, BORDER_BRIGHT, BORDER_DIM, TEXT_HI, TEXT_MID};

pub fn hardware_switches_panel(ui: &mut egui::Ui, state: &mut AppState, accent: ThemeAccent) {
    hud_panel(ui, accent, false, |ui| {
        hud_header(ui, accent, "IO //", "HARDWARE SWITCHES", Some("9 CHANNELS"));

        let switches: [(egui::ImageSource<'static>, &str, &mut bool); 9] = [
            (
                egui::include_image!("../../../../assets/beranda/win_lock.svg"),
                "Win Lock",
                &mut state.prefs.win_key_lock,
            ),
            (
                egui::include_image!("../../../../assets/beranda/swap_win_fn.svg"),
                "Swap Win-Fn",
                &mut state.prefs.swap_win_fn,
            ),
            (
                egui::include_image!("../../../../assets/beranda/fn_lock.svg"),
                "Fn Lock",
                &mut state.prefs.fn_key_lock,
            ),
            (
                egui::include_image!("../../../../assets/beranda/touchpad.svg"),
                "Touch Pad",
                &mut state.prefs.touchpad,
            ),
            (
                egui::include_image!("../../../../assets/beranda/camera.svg"),
                "Camera",
                &mut state.prefs.camera,
            ),
            (
                egui::include_image!("../../../../assets/beranda/airplane.svg"),
                "Airplane",
                &mut state.prefs.airplane,
            ),
            (
                egui::include_image!("../../../../assets/beranda/caps_lock.svg"),
                "Caps Lock",
                &mut state.prefs.caps_lock,
            ),
            (
                egui::include_image!("../../../../assets/beranda/num_lock.svg"),
                "Num Lock",
                &mut state.prefs.num_lock,
            ),
            (
                egui::include_image!("../../../../assets/beranda/scr_lock.svg"),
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

    let icon_rect = Rect::from_min_size(
        Pos2::new(rect.min.x + 11.0, rect.min.y + 10.0),
        Vec2::splat(24.0),
    );
    let icon_col = if is_on { accent.main } else { TEXT_MID };
    egui::Image::new(icon)
        .tint(icon_col)
        .paint_at(ui, icon_rect);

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
