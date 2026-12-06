pub mod fan_matrix;
pub mod hardware_switches;
pub mod power_mode;
pub mod refresh_rate;
pub mod resources;
pub mod telemetry;
pub mod thermal_sensors;
pub mod vram_usage;

pub use fan_matrix::fan_matrix_panel;
pub use hardware_switches::{hardware_switches_panel, SwitchEvent};
pub use power_mode::power_mode_strip;
pub use refresh_rate::refresh_rate_panel;
pub use resources::resources_panel;
pub use telemetry::telemetry_hud;
pub use thermal_sensors::thermal_sensors_panel;
pub use vram_usage::vram_usage_panel;
