use std::fs;
use std::path::PathBuf;

use crate::state::{ChargeMode, FanMode, PowerMode};

/// User-facing configuration that survives restarts.
///
/// Stored as a tiny `key=value` file next to the executable (no external
/// dependency). `apply_on_startup` makes the app re-apply the saved hardware
/// state on launch instead of only restoring the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub apply_on_startup: bool,
    pub power_mode: PowerMode,
    pub fan_mode: FanMode,
    pub custom_fan_duty: u8,
    pub charge_mode: ChargeMode,
    pub custom_charge_start: u8,
    pub custom_charge_stop: u8,
    pub win_key_lock: bool,
    pub swap_win_fn: bool,
    pub fn_key_lock: bool,
    pub touchpad: bool,
    pub camera: bool,
    pub airplane: bool,
    pub blue_light_filter: u8,
    pub override_boot_effect: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            apply_on_startup: false,
            power_mode: PowerMode::Quiet,
            fan_mode: FanMode::Automatic,
            custom_fan_duty: 55,
            charge_mode: ChargeMode::Maximum,
            custom_charge_start: 95,
            custom_charge_stop: 100,
            win_key_lock: false,
            swap_win_fn: false,
            fn_key_lock: false,
            touchpad: true,
            camera: true,
            airplane: false,
            blue_light_filter: 0,
            override_boot_effect: false,
        }
    }
}

pub fn settings_path() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.join("pongo_settings.ini");
        }
    }
    PathBuf::from("pongo_settings.ini")
}

impl Settings {
    pub fn load() -> Self {
        let mut settings = Self::default();
        let Ok(text) = fs::read_to_string(settings_path()) else {
            return settings;
        };
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let value = value.trim();
            match key {
                "apply_on_startup" => settings.apply_on_startup = value == "1",
                "power_mode" => settings.power_mode = parse_power_mode(value),
                "fan_mode" => settings.fan_mode = parse_fan_mode(value),
                "custom_fan_duty" => settings.custom_fan_duty = clamp_u8(value, 20, 100),
                "charge_mode" => settings.charge_mode = parse_charge_mode(value),
                "custom_charge_start" => settings.custom_charge_start = clamp_u8(value, 40, 95),
                "custom_charge_stop" => settings.custom_charge_stop = clamp_u8(value, 50, 100),
                "win_key_lock" => settings.win_key_lock = value == "1",
                "swap_win_fn" => settings.swap_win_fn = value == "1",
                "fn_key_lock" => settings.fn_key_lock = value == "1",
                "touchpad" => settings.touchpad = value == "1",
                "camera" => settings.camera = value == "1",
                "airplane" => settings.airplane = value == "1",
                "blue_light_filter" => settings.blue_light_filter = clamp_u8(value, 0, 100),
                "override_boot_effect" => settings.override_boot_effect = value == "1",
                _ => {}
            }
        }
        settings
    }

    pub fn save(&self) -> std::io::Result<()> {
        let body = format!(
            "apply_on_startup={}\npower_mode={}\nfan_mode={}\ncustom_fan_duty={}\ncharge_mode={}\ncustom_charge_start={}\ncustom_charge_stop={}\nwin_key_lock={}\nswap_win_fn={}\nfn_key_lock={}\ntouchpad={}\ncamera={}\nairplane={}\nblue_light_filter={}\noverride_boot_effect={}\n",
            flag(self.apply_on_startup),
            power_mode_key(self.power_mode),
            fan_mode_key(self.fan_mode),
            self.custom_fan_duty,
            charge_mode_key(self.charge_mode),
            self.custom_charge_start,
            self.custom_charge_stop,
            flag(self.win_key_lock),
            flag(self.swap_win_fn),
            flag(self.fn_key_lock),
            flag(self.touchpad),
            flag(self.camera),
            flag(self.airplane),
            self.blue_light_filter,
            flag(self.override_boot_effect),
        );
        fs::write(settings_path(), body)
    }
}

fn flag(value: bool) -> &'static str {
    if value {
        "1"
    } else {
        "0"
    }
}

fn clamp_u8(raw: &str, min: u8, max: u8) -> u8 {
    raw.parse::<u8>().unwrap_or(min).clamp(min, max)
}

fn power_mode_key(mode: PowerMode) -> &'static str {
    match mode {
        PowerMode::Performance => "performance",
        PowerMode::Entertainment => "entertainment",
        PowerMode::PowerSaving => "power_saving",
        PowerMode::Quiet => "quiet",
    }
}

fn parse_power_mode(raw: &str) -> PowerMode {
    match raw {
        "performance" => PowerMode::Performance,
        "entertainment" => PowerMode::Entertainment,
        "power_saving" => PowerMode::PowerSaving,
        _ => PowerMode::Quiet,
    }
}

fn fan_mode_key(mode: FanMode) -> &'static str {
    match mode {
        FanMode::Automatic => "automatic",
        FanMode::Maximum => "maximum",
        FanMode::Custom => "custom",
    }
}

fn parse_fan_mode(raw: &str) -> FanMode {
    match raw {
        "maximum" => FanMode::Maximum,
        "custom" => FanMode::Custom,
        _ => FanMode::Automatic,
    }
}

fn charge_mode_key(mode: ChargeMode) -> &'static str {
    match mode {
        ChargeMode::Maximum => "maximum",
        ChargeMode::Recommended => "recommended",
        ChargeMode::Custom => "custom",
    }
}

fn parse_charge_mode(raw: &str) -> ChargeMode {
    match raw {
        "recommended" => ChargeMode::Recommended,
        "custom" => ChargeMode::Custom,
        _ => ChargeMode::Maximum,
    }
}
