use eframe::egui;

use crate::state::KeyboardEffectKind;

pub fn effect_icon(kind: KeyboardEffectKind) -> egui::ImageSource<'static> {
    match kind {
        KeyboardEffectKind::Static => {
            egui::include_image!("../../../../assets/keyboard/static_color.svg")
        }
        KeyboardEffectKind::Breathe => {
            egui::include_image!("../../../../assets/keyboard/breathe.svg")
        }
        KeyboardEffectKind::NewColourBreathe => {
            egui::include_image!("../../../../assets/keyboard/new_colour_breathe.svg")
        }
        KeyboardEffectKind::ColourTransform => {
            egui::include_image!("../../../../assets/keyboard/colour_transform.svg")
        }
        KeyboardEffectKind::Strobe => {
            egui::include_image!("../../../../assets/keyboard/strobe.svg")
        }
        KeyboardEffectKind::MusicAdaptive => {
            egui::include_image!("../../../../assets/keyboard/music_adaptive.svg")
        }
        KeyboardEffectKind::RgbZones => {
            egui::include_image!("../../../../assets/keyboard/rgb_zones.svg")
        }
        KeyboardEffectKind::TypingBoost => {
            egui::include_image!("../../../../assets/keyboard/typing_boost.svg")
        }
        KeyboardEffectKind::ScreenReactive => {
            egui::include_image!("../../../../assets/keyboard/screen_reactive.svg")
        }
    }
}
