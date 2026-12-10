use std::sync::OnceLock;

use crate::state::PowerMode;

use super::oem::OemBridge;

/// Windows built-in power scheme GUIDs (stable, documented by Microsoft).
const GUID_BALANCED: [u8; 16] = [
    0x38, 0x19, 0xA7, 0x38, 0x5B, 0x1F, 0x46, 0x6B, 0x9E, 0x6E, 0xE9, 0x8E, 0xE8, 0x9C, 0x09, 0xF5,
];
const GUID_HIGH_PERFORMANCE: [u8; 16] = [
    0x8C, 0x5E, 0xE4, 0x8C, 0x1A, 0xC3, 0x0A, 0x4A, 0x9F, 0x5A, 0x4C, 0xE6, 0x3C, 0x6B, 0x1E, 0x1B,
];
const GUID_POWER_SAVER: [u8; 16] = [
    0xA1, 0x84, 0xBA, 0xA1, 0x93, 0xC5, 0x7B, 0x4A, 0x8F, 0x6C, 0x9A, 0x3A, 0x55, 0xC0, 0x4F, 0x3B,
];

static BRIDGE: OnceLock<Option<OemBridge>> = OnceLock::new();

pub fn bridge() -> Option<&'static OemBridge> {
    BRIDGE
        .get_or_init(|| {
            #[cfg(windows)]
            {
                OemBridge::load()
            }
            #[cfg(not(windows))]
            {
                None
            }
        })
        .as_ref()
}

/// Re-apply every saved hardware setting. Called once at startup when the
/// user enabled "Apply on startup", and used by the manual Apply button.
pub fn apply_settings(settings: &crate::config::Settings) -> ApplyReport {
    let mut report = ApplyReport::default();

    report.power_plan = set_power_mode(settings.power_mode);
    report.blue_light = set_blue_light_filter(settings.blue_light_filter);
    if let Some(bridge) = bridge() {
        report.airplane = Some(bridge.set_airplane_mode(settings.airplane));
    }
    report
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ApplyReport {
    pub power_plan: bool,
    pub blue_light: bool,
    pub airplane: Option<bool>,
}

impl ApplyReport {
    #[allow(dead_code)]
    pub fn ok_count(&self) -> u32 {
        let mut n = 0;
        if self.power_plan {
            n += 1;
        }
        if self.blue_light {
            n += 1;
        }
        if self.airplane == Some(true) {
            n += 1;
        }
        n
    }
}

/// Switch the active Windows power scheme to match a thermal profile.
/// Quiet keeps the balanced plan (low fan noise comes from the EC profile
/// itself) while Power Saving goes to the saver plan.
pub fn set_power_mode(mode: PowerMode) -> bool {
    let guid = match mode {
        PowerMode::Performance => GUID_HIGH_PERFORMANCE,
        PowerMode::Entertainment | PowerMode::Quiet => GUID_BALANCED,
        PowerMode::PowerSaving => GUID_POWER_SAVER,
    };

    #[cfg(windows)]
    {
        if let Some(bridge) = bridge() {
            if bridge.set_active_power_plan_guid(&guid) {
                crate::logger::info("PWR", &format!("Power plan -> {}", mode.label()));
                return true;
            }
        }
        if set_scheme_guid(&guid) {
            crate::logger::info("PWR", &format!("Power plan (powrprof) -> {}", mode.label()));
            return true;
        }
        crate::logger::warn("PWR", "Could not switch Windows power plan");
        false
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(windows)]
fn set_scheme_guid(guid: &[u8; 16]) -> bool {
    use windows::Win32::System::Power::PowerSetActiveScheme;

    let mut g = windows::core::GUID::from_u128(0);
    g.data1 = u32::from_le_bytes([guid[0], guid[1], guid[2], guid[3]]);
    g.data2 = u16::from_le_bytes([guid[4], guid[5]]);
    g.data3 = u16::from_le_bytes([guid[6], guid[7]]);
    g.data4 = [
        guid[8], guid[9], guid[10], guid[11], guid[12], guid[13], guid[14], guid[15],
    ];
    unsafe { PowerSetActiveScheme(None, Some(&g)).is_ok() }
}

/// Apply a blue-light reduction through the display gamma ramp (0 = off).
///
/// Only logs when the level actually changes or when the failure state flips,
/// so dragging the slider never floods the log.
pub fn set_blue_light_filter(level: u8) -> bool {
    use std::sync::atomic::{AtomicI16, AtomicU8, Ordering};
    static LAST_LEVEL: AtomicU8 = AtomicU8::new(255);
    static LAST_OK: AtomicI16 = AtomicI16::new(-1);

    let level = level.min(100);
    if LAST_LEVEL.swap(level, Ordering::Relaxed) == level {
        return LAST_OK.load(Ordering::Relaxed) == 1;
    }

    #[cfg(windows)]
    {
        let ok = apply_gamma(level);
        let was_ok = LAST_OK.swap(i16::from(ok), Ordering::Relaxed);
        if ok && was_ok != 1 {
            crate::logger::info("DISP", &format!("Blue light filter -> {level}%"));
        } else if !ok && was_ok != 0 {
            crate::logger::warn(
                "DISP",
                "SetDeviceGammaRamp rejected by the driver; blue-light filter is unsupported here",
            );
        }
        ok
    }
    #[cfg(not(windows))]
    {
        let _ = level;
        false
    }
}

#[cfg(windows)]
fn apply_gamma(level: u8) -> bool {
    use windows::Win32::Graphics::Gdi::{GetDC, ReleaseDC};

    #[link(name = "gdi32")]
    extern "system" {
        fn SetDeviceGammaRamp(hdc: *mut std::ffi::c_void, ramp: *const u16) -> i32;
    }

    // Build the ramp from the linear identity curve instead of reading the
    // live ramp: reading it back would compound the reduction on every call
    // and drag the display to black.
    let mut ramp = [0_u16; 768];
    let attenuation = (level as f32 / 100.0) * 0.45;
    for channel in 0..3 {
        // Channel 2 is blue: attenuate it, keep red/green at unity.
        let gain = if channel == 2 { 1.0 - attenuation } else { 1.0 };
        for i in 0..256 {
            let linear = (i as f32 / 255.0) * 65535.0;
            ramp[channel * 256 + i] = (linear * gain).clamp(0.0, 65535.0) as u16;
        }
    }

    let dc = unsafe { GetDC(None) };
    if dc.is_invalid() {
        return false;
    }
    let ok = unsafe { SetDeviceGammaRamp(dc.0, ramp.as_ptr()) != 0 };
    unsafe {
        ReleaseDC(None, dc);
    }
    ok
}

pub fn set_airplane_mode(enabled: bool) -> bool {
    #[cfg(windows)]
    {
        if let Some(bridge) = bridge() {
            let ok = bridge.set_airplane_mode(enabled);
            crate::logger::info(
                "IO",
                &format!("Airplane mode -> {enabled} ({})", if ok { "ok" } else { "failed" }),
            );
            return ok;
        }
        false
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        false
    }
}

/// Whether the FlexiCharger (battery charge threshold) firmware capability exists.
pub fn flexicharger_supported() -> bool {
    #[cfg(windows)]
    {
        bridge().map(|b| b.flexicharger_supported()).unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        false
    }
}
