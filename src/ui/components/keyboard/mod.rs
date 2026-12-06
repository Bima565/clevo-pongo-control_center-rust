pub mod brightness_sleep;
pub mod color_presets;
pub mod effect_icon;
pub mod effects_grid;
pub mod keyboard_deck;

pub use brightness_sleep::brightness_sleep_panel;
pub use color_presets::color_presets_panel;
pub use effects_grid::effects_grid_panel;
pub use keyboard_deck::keyboard_deck_panel;

use crate::state::KeyboardEffectKind;

pub enum KeyboardAction {
    ApplyStatic([u8; 3]),
    StartEffect(KeyboardEffectKind),
    ToggleLighting,
    SetBrightness(u8),
    SetSleepTimer {
        enabled: bool,
        hours: u8,
        minutes: u8,
        seconds: u8,
    },
    BootOverrideChanged(bool),
}
