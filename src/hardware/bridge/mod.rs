pub mod controls;
pub mod ec;
pub mod oem;

pub use controls::{
    apply_settings, bridge, flexicharger_supported, set_airplane_mode, set_blue_light_filter,
    set_power_mode,
};