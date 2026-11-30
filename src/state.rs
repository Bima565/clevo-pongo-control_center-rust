use eframe::egui::Color32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    System,
    KeyboardLed,
    FlexiCharger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerMode {
    Performance,
    Entertainment,
    PowerSaving,
    Quiet,
}

impl PowerMode {
    pub const ALL: [Self; 4] = [
        Self::Performance,
        Self::Entertainment,
        Self::PowerSaving,
        Self::Quiet,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Performance => "Performance",
            Self::Entertainment => "Entertainment",
            Self::PowerSaving => "Power Saving",
            Self::Quiet => "Quiet",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Self::Performance => "Max CPU/GPU boost & aggressive cooling",
            Self::Entertainment => "Balanced power for gaming & media",
            Self::PowerSaving => "Extended battery life, lower clocks",
            Self::Quiet => "Low acoustics with gentle fan curve",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FanMode {
    Automatic,
    Maximum,
    Custom,
}

impl FanMode {
    pub const ALL: [Self; 3] = [Self::Automatic, Self::Maximum, Self::Custom];

    pub fn label(self) -> &'static str {
        match self {
            Self::Automatic => "Automatic",
            Self::Maximum => "Maximum",
            Self::Custom => "Custom",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChargeMode {
    Maximum,
    Recommended,
    Custom,
}

pub struct PreferencesState {
    pub win_key_lock: bool,
    pub swap_win_fn: bool,
    pub fn_key_lock: bool,
    pub touchpad: bool,
    pub camera: bool,
    pub airplane: bool,
    pub caps_lock: bool,
    pub num_lock: bool,
    pub scr_lock: bool,
}

pub struct KeyboardState {
    pub override_boot_effect: bool,
    pub color: [u8; 3],
    pub sleep_timer_enabled: bool,
    pub sleep_hours: u8,
    pub sleep_minutes: u8,
    pub sleep_seconds: u8,
    pub brightness: u8, // 0 = OFF, 1..=4
}

pub struct ChargerState {
    pub battery_percent: u8,
    pub is_plugged_in: bool,
    pub mode: ChargeMode,
    pub custom_start: u8,
    pub custom_stop: u8,
}

pub struct AppState {
    pub active_tab: ActiveTab,

    // System tab (mock telemetry only — no hardware calls yet)
    pub power_mode: PowerMode,
    pub fan_mode: FanMode,
    pub custom_fan_duty: u8,
    pub cpu_clock_mhz: u32,
    pub cpu_temp_c: u32,
    pub cpu_usage_pct: u32,
    pub gpu_clock_mhz: u32,
    pub gpu_temp_c: u32,
    pub gpu_usage_pct: u32,
    pub cpu_fan_rpm: u32,
    pub cpu_fan_pct: u32,
    pub gpu_fan_rpm: u32,
    pub gpu_fan_pct: u32,
    pub mem_usage_pct: u32,
    pub mem_total_gb: u32,
    pub storage_usage_pct: u32,
    pub storage_total_gb: u32,
    pub blue_light_filter: u8,
    pub prefs: PreferencesState,

    // LED Keyboard tab
    pub keyboard: KeyboardState,

    // FlexiCharger tab
    pub charger: ChargerState,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            active_tab: ActiveTab::System,
            power_mode: PowerMode::Quiet,
            fan_mode: FanMode::Automatic,
            custom_fan_duty: 55,
            cpu_clock_mhz: 2655,
            cpu_temp_c: 55,
            cpu_usage_pct: 19,
            gpu_clock_mhz: 210,
            gpu_temp_c: 48,
            gpu_usage_pct: 0,
            cpu_fan_rpm: 2319,
            cpu_fan_pct: 32,
            gpu_fan_rpm: 2319,
            gpu_fan_pct: 32,
            mem_usage_pct: 71,
            mem_total_gb: 16,
            storage_usage_pct: 84,
            storage_total_gb: 94,
            blue_light_filter: 0,
            prefs: PreferencesState {
                win_key_lock: false,
                swap_win_fn: false,
                fn_key_lock: false,
                touchpad: true,
                camera: true,
                airplane: false,
                caps_lock: false,
                num_lock: false,
                scr_lock: false,
            },
            keyboard: KeyboardState {
                override_boot_effect: false,
                color: [255, 59, 92], // Electric Crimson default matching HUD
                sleep_timer_enabled: false,
                sleep_hours: 0,
                sleep_minutes: 0,
                sleep_seconds: 30,
                brightness: 4,
            },
            charger: ChargerState {
                battery_percent: 100,
                is_plugged_in: true,
                mode: ChargeMode::Maximum,
                custom_start: 95,
                custom_stop: 100,
            },
        }
    }
}

impl KeyboardState {
    pub fn preview_color(&self) -> Color32 {
        if self.brightness == 0 {
            return Color32::from_rgb(42, 46, 54);
        }
        let scale = self.brightness as f32 / 4.0;
        let r = (self.color[0] as f32 * scale) as u8;
        let g = (self.color[1] as f32 * scale) as u8;
        let b = (self.color[2] as f32 * scale) as u8;
        Color32::from_rgb(r, g, b)
    }
}
