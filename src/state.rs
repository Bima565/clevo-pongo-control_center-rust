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

    pub fn accent_rgb(self) -> [f32; 3] {
        match self {
            Self::Performance => [255.0, 152.0, 24.0], // Fiery Orange-Gold
            Self::Entertainment => [28.0, 176.0, 255.0], // Electric Blue
            Self::PowerSaving => [74.0, 222.0, 64.0],  // Neon Green
            Self::Quiet => [86.0, 206.0, 196.0],       // Cool Teal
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyboardEffectKind {
    Static,
    Breathe,
    NewColourBreathe,
    ColourTransform,
    Strobe,
    MusicAdaptive,
    RgbZones,
    TypingBoost,
    ScreenReactive,
}

impl KeyboardEffectKind {
    pub const ALL: [Self; 9] = [
        Self::Static,
        Self::Breathe,
        Self::NewColourBreathe,
        Self::ColourTransform,
        Self::Strobe,
        Self::MusicAdaptive,
        Self::RgbZones,
        Self::TypingBoost,
        Self::ScreenReactive,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Static => "Static Color",
            Self::Breathe => "Breathe",
            Self::NewColourBreathe => "New Colour Breathe",
            Self::ColourTransform => "Colour Transform",
            Self::Strobe => "Strobe Transform",
            Self::MusicAdaptive => "Music Adaptive",
            Self::RgbZones => "RGB Zone Test",
            Self::TypingBoost => "Typing Boost",
            Self::ScreenReactive => "Screen Reactive",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Static => "Solid single-zone custom RGB color.",
            Self::Breathe => "Classic breathing pulse through primary RGB colors.",
            Self::NewColourBreathe => "Dynamic multi-color breathing cycle.",
            Self::ColourTransform => "Smooth and continuous RGB color wave.",
            Self::Strobe => "Dynamic strobe with smooth fade-in & fade-out.",
            Self::MusicAdaptive => "Real-time audio visualizer reacting to PC music (WASAPI).",
            Self::RgbZones => "Diagnostic test cycling hardware R / G / B zones.",
            Self::TypingBoost => "Typing speed reactive: cycles faster as you type.",
            Self::ScreenReactive => "Ambilight sync matching average on-screen colors.",
        }
    }
}

pub struct KeyboardState {
    pub override_boot_effect: bool,
    pub selected_effect: KeyboardEffectKind,
    pub effect_running: bool,
    pub lighting_off: bool,
    pub color: [u8; 3],
    pub live_output_rgb: Option<[u8; 3]>,
    pub controller_connected: bool,
    pub hw_color: Option<[u8; 3]>,
    pub hw_brightness: Option<u8>,
    pub hw_synced: bool,
    pub sleep_timer_enabled: bool,
    pub sleep_hours: u8,
    pub sleep_minutes: u8,
    pub sleep_seconds: u8,
    pub brightness: u8, // 0 = OFF, 1..=4
}

pub struct ChargerState {
    pub battery_percent: u8,
    pub is_plugged_in: bool,
    pub is_charging: bool,
    pub mode: ChargeMode,
    pub custom_start: u8,
    pub custom_stop: u8,
}

pub struct StorageDrive {
    pub letter: &'static str,
    pub used_pct: u32,
    pub total_gb: u32,
}

pub struct AppState {
    pub active_tab: ActiveTab,
    pub current_accent_rgb: [f32; 3],
    pub airflow_phase: f32,
    pub fan_icon_phase: f32,

    // Telemetry is hardware-backed; action errors remain visible in the HUD.
    pub power_mode: PowerMode,
    pub fan_mode: FanMode,
    pub custom_fan_duty: u8,
    pub cpu_clock_mhz: u32,
    pub cpu_temp_c: u32,
    pub cpu_usage_pct: u32,
    pub gpu_active: bool,
    pub gpu_clock_mhz: u32,
    pub gpu_temp_c: u32,
    pub gpu_usage_pct: u32,
    pub gpu_core_temp_f: Option<f32>,
    pub gpu_vram_temp_f: Option<f32>,
    pub gpu_hotspot_temp_f: Option<f32>,
    pub gpu_thermal_limit_f: Option<f32>,
    pub gpu_vram_used_mb: Option<u32>,
    pub gpu_vram_total_mb: Option<u32>,
    pub network_down_mbps: f32,
    pub network_up_mbps: f32,
    pub network_down_history: Vec<f32>,
    pub network_up_history: Vec<f32>,
    pub cpu_fan_rpm: Option<u32>,
    pub cpu_fan_pct: Option<u32>,
    pub gpu_fan_rpm: Option<u32>,
    pub gpu_fan_pct: Option<u32>,
    pub fan_monitor_connected: bool,
    pub fan_monitor_error: Option<String>,
    pub system_monitor_connected: bool,
    pub hardware_action_error: Option<String>,
    pub mem_usage_pct: u32,
    pub mem_total_gb: u32,
    pub drives: Vec<StorageDrive>,
    pub blue_light_filter: u8,
    pub display_refresh_hz: u32,
    pub prefs: PreferencesState,

    // Startup persistence
    pub apply_on_startup: bool,
    pub last_apply_ok: bool,
    pub last_apply_error: Option<String>,

    // LED Keyboard tab
    pub keyboard: KeyboardState,

    // FlexiCharger tab
    pub charger: ChargerState,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            active_tab: ActiveTab::System,
            current_accent_rgb: PowerMode::Quiet.accent_rgb(),
            airflow_phase: 0.0,
            fan_icon_phase: 0.0,
            power_mode: PowerMode::Quiet,
            fan_mode: FanMode::Automatic,
            custom_fan_duty: 55,
            cpu_clock_mhz: 2300,
            cpu_temp_c: 0,
            cpu_usage_pct: 0,
            gpu_active: true,
            gpu_clock_mhz: 0,
            gpu_temp_c: 0,
            gpu_usage_pct: 0,
            gpu_core_temp_f: None,
            gpu_vram_temp_f: None,
            gpu_hotspot_temp_f: None,
            gpu_thermal_limit_f: None,
            gpu_vram_used_mb: None,
            gpu_vram_total_mb: None,
            network_down_mbps: 0.0,
            network_up_mbps: 0.0,
            network_down_history: Vec::new(),
            network_up_history: Vec::new(),
            cpu_fan_rpm: None,
            cpu_fan_pct: None,
            gpu_fan_rpm: None,
            gpu_fan_pct: None,
            fan_monitor_connected: false,
            fan_monitor_error: None,
            system_monitor_connected: false,
            hardware_action_error: None,
            mem_usage_pct: 0,
            mem_total_gb: 16,
            drives: vec![
                StorageDrive {
                    letter: "C:",
                    used_pct: 0,
                    total_gb: 0,
                },
                StorageDrive {
                    letter: "D:",
                    used_pct: 0,
                    total_gb: 0,
                },
                StorageDrive {
                    letter: "E:",
                    used_pct: 0,
                    total_gb: 0,
                },
            ],
            blue_light_filter: 0,
            display_refresh_hz: 144,
            apply_on_startup: false,
            last_apply_ok: false,
            last_apply_error: None,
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
                selected_effect: KeyboardEffectKind::Static,
                effect_running: false,
                lighting_off: false,
                color: [255, 59, 92],
                live_output_rgb: None,
                controller_connected: false,
                hw_color: None,
                hw_brightness: None,
                hw_synced: false,
                sleep_timer_enabled: false,
                sleep_hours: 0,
                sleep_minutes: 0,
                sleep_seconds: 30,
                brightness: 4,
            },
            charger: ChargerState {
                battery_percent: 100,
                is_plugged_in: true,
                is_charging: false,
                mode: ChargeMode::Maximum,
                custom_start: 95,
                custom_stop: 100,
            },
        }
    }
}

impl KeyboardState {
    pub fn preview_color(&self, time_sec: f64) -> Color32 {
        if self.brightness == 0 || self.lighting_off {
            return Color32::from_rgb(42, 46, 54);
        }
        // When the real hardware RGB controller is driving the keyboard, mirror its exact output!
        if let Some([r, g, b]) = self.live_output_rgb {
            if r == 0 && g == 0 && b == 0 {
                return Color32::from_rgb(42, 46, 54);
            }
            return Color32::from_rgb(r, g, b);
        }
        let scale = self.brightness as f32 / 4.0;
        let base = if !self.effect_running || self.selected_effect == KeyboardEffectKind::Static {
            self.color
        } else {
            let t = time_sec as f32;
            match self.selected_effect {
                KeyboardEffectKind::Static => self.color,
                KeyboardEffectKind::Breathe => {
                    let phase = (t * 0.55) % 3.0;
                    let pulse = ((phase.fract() * std::f32::consts::PI).sin()).max(0.08);
                    match phase as u32 {
                        0 => [(255.0 * pulse) as u8, 0, 0],
                        1 => [0, (255.0 * pulse) as u8, 0],
                        _ => [0, 0, (255.0 * pulse) as u8],
                    }
                }
                KeyboardEffectKind::NewColourBreathe => {
                    const PALETTE: [[u8; 3]; 7] = [
                        [255, 220, 0],
                        [255, 45, 45],
                        [180, 60, 255],
                        [40, 235, 110],
                        [245, 247, 255],
                        [45, 130, 255],
                        [210, 120, 40],
                    ];
                    let phase = (t * 0.65) % (PALETTE.len() as f32);
                    let pulse = ((phase.fract() * std::f32::consts::PI).sin()).max(0.1);
                    let c = PALETTE[phase as usize];
                    [
                        (c[0] as f32 * pulse) as u8,
                        (c[1] as f32 * pulse) as u8,
                        (c[2] as f32 * pulse) as u8,
                    ]
                }
                KeyboardEffectKind::ColourTransform => hsv_rgb((t * 0.14) % 1.0, 0.95, 1.0),
                KeyboardEffectKind::Strobe => {
                    let pulse = ((t * 5.0).sin() * 0.5 + 0.5).powf(2.5);
                    let c = hsv_rgb((t * 0.35) % 1.0, 0.9, 1.0);
                    [
                        (c[0] as f32 * pulse) as u8,
                        (c[1] as f32 * pulse) as u8,
                        (c[2] as f32 * pulse) as u8,
                    ]
                }
                KeyboardEffectKind::MusicAdaptive => {
                    // Simulated beat envelope for UI preview
                    let beat = ((t * 3.4).sin().abs() * 0.7 + (t * 7.1).cos().abs() * 0.3)
                        .clamp(0.15, 1.0);
                    hsv_rgb((0.55 - beat * 0.45).rem_euclid(1.0), 0.95, beat)
                }
                KeyboardEffectKind::RgbZones => match ((t * 1.1) as u32) % 3 {
                    0 => [255, 30, 30],
                    1 => [30, 255, 70],
                    _ => [40, 110, 255],
                },
                KeyboardEffectKind::TypingBoost => hsv_rgb((t * 0.45) % 1.0, 0.95, 1.0),
                KeyboardEffectKind::ScreenReactive => {
                    hsv_rgb((0.52 + (t * 0.08).sin() * 0.14).rem_euclid(1.0), 0.65, 0.95)
                }
            }
        };

        let r = (base[0] as f32 * scale) as u8;
        let g = (base[1] as f32 * scale) as u8;
        let b = (base[2] as f32 * scale) as u8;
        Color32::from_rgb(r, g, b)
    }
}

fn hsv_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let i = (h * 6.0).floor() as i32;
    let f = h * 6.0 - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    let (r, g, b) = match i.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    [(r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8]
}
