use std::sync::Mutex;

mod bridge;
mod hotkey;
mod keyboard;
mod monitors;
mod osd;
pub mod startup;

/// Global mutex serializing all calls into InsydeDCHU.dll across threads
/// so fan polling and RGB keyboard writes never deadlock inside the OEM DLL.
pub(crate) static DCHU_LOCK: Mutex<()> = Mutex::new(());

pub use bridge::{
    apply_settings, bridge, flexicharger_supported, set_airplane_mode, set_blue_light_filter,
    set_power_mode,
};
pub use bridge::ec::{
    apply_charge_threshold, apply_fan_duty, apply_fan_mode, apply_power_mode, apply_switch,
    WriteOutcome,
};
pub use hotkey::{GlobalHotkeys, HotkeyEvent};
pub use keyboard::KeyboardController;
#[cfg(windows)]
#[allow(unused_imports)]
pub use keyboard::fx as keyboard_fx;
pub use monitors::{FanMonitor, FanReadings, SystemMonitor, SystemReadings};
pub use monitors::system::set_display_refresh_hz;
pub use monitors::system::read_gpu_pstate;
pub use osd::{OsdIcon, OsdMessage, OsdOverlay};

