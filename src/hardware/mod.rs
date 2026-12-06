use std::sync::Mutex;

mod controls;
pub mod ec;
mod fan_monitor;
mod hotkey;
mod keyboard_controller;
#[cfg(windows)]
pub mod keyboard_fx;
mod oem;
mod osd;
mod system_monitor;

/// Global mutex serializing all calls into InsydeDCHU.dll across threads
/// so fan polling and RGB keyboard writes never deadlock inside the OEM DLL.
pub(crate) static DCHU_LOCK: Mutex<()> = Mutex::new(());

pub use controls::{
    apply_settings, bridge, flexicharger_supported, set_airplane_mode, set_blue_light_filter,
    set_power_mode,
};
pub use ec::{
    apply_charge_threshold, apply_fan_duty, apply_fan_mode, apply_power_mode, apply_switch,
    WriteOutcome,
};
pub use fan_monitor::{FanMonitor, FanReadings};
pub use hotkey::{GlobalHotkeys, HotkeyEvent};
pub use keyboard_controller::KeyboardController;
pub use osd::{OsdIcon, OsdMessage, OsdOverlay};
pub use system_monitor::{set_display_refresh_hz, SystemMonitor, SystemReadings};
