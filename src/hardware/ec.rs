use crate::state::{FanMode, PowerMode};

use super::oem::OemBridge;

/// DCHU commands observed in `CC40.exe` IL (`SetDCHU_Data` argument 0).
///
/// Confirmed from the original application's instruction stream:
/// - `103` (`0x67`): keyboard RGB frame, payload `[g, b, r, 0xF0]`.
/// - `121` (`0x79`): thermal/EC feature write, payload `[sub, value…]`.
/// - `118` (`0x76`): auxiliary EC write used by the power-mode path.
#[allow(dead_code)]
pub const CMD_RGB: i32 = 103;
pub const CMD_FEATURE: i32 = 121;
#[allow(dead_code)]
pub const CMD_AUX: i32 = 118;

/// Sub-command footprints inside `CMD_FEATURE` blocks, as observed in IL:
/// - `[121, 24, 2, packed_u16]`  → cooling/power profile write
/// - `[121, 30, 8, duty]`        → manual fan duty write
/// - `[121, 40, packed_u16]`     → hardware switch write
/// The `u16` values are written little-endian as two payload bytes.
pub const SUB_PROFILE: u8 = 24;
pub const SUB_FAN_DUTY: u8 = 30;
pub const SUB_SWITCHES: u8 = 40;
pub const SUB_CHARGE: u8 = 34;

/// AppSettings pages used by CC40 for persistence.
pub const PAGE_SWITCHES: i32 = 2;
pub const OFFSET_POWER_MODE: i32 = (24 * 256) + 2;
pub const OFFSET_FAN_MODE: i32 = (24 * 256) + 3;
pub const OFFSET_FAN_DUTY: i32 = (30 * 256) + 8;
pub const OFFSET_SWITCHES: i32 = (40 * 256) + 1;
pub const OFFSET_CHARGE: i32 = (34 * 256) + 1;

/// Pack an index/value pair exactly like CC40: `(value << 8) + index`,
/// emitted as two little-endian bytes.
pub fn pack_u16(value: u8, index: u8) -> [u8; 2] {
    let packed = ((value as u16) << 8) + index as u16;
    packed.to_le_bytes()
}

/// Power-profile payload `[24, 2, packed]` (CC40 `0x0600004B`).
pub fn profile_payload(mode: PowerMode) -> [u8; 4] {
    let packed = pack_u16(power_mode_value(mode), 0);
    [SUB_PROFILE, 2, packed[0], packed[1]]
}

/// Fan-duty payload `[30, 8, duty]` (CC40 `0x0600004F`).
pub fn fan_duty_payload(duty: u8) -> [u8; 3] {
    [SUB_FAN_DUTY, 8, duty.clamp(20, 100)]
}

/// Hardware-switch payload `[40, packed]` (CC40 `0x0600035B`).
pub fn switch_payload(index: u8, value: bool) -> [u8; 3] {
    let packed = pack_u16(u8::from(value), index);
    [SUB_SWITCHES, packed[0], packed[1]]
}

/// Charger threshold payload using the same feature family.
pub fn charge_payload(start: u8, stop: u8) -> [u8; 4] {
    [SUB_CHARGE, start, stop, 0]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteOutcome {
    /// The OEM DLL confirmed the write.
    Applied,
    /// The Native DLL is present but rejected/failed the call.
    Rejected,
    /// No OEM bridge available (not installed or not yet loaded).
    Unavailable,
}

impl WriteOutcome {
    pub fn applied(self) -> bool {
        self == Self::Applied
    }
}

/// Feature value for each thermal/performance profile.
pub fn power_mode_value(mode: PowerMode) -> u8 {
    match mode {
        PowerMode::Performance => 1,
        PowerMode::Entertainment => 2,
        PowerMode::PowerSaving => 3,
        PowerMode::Quiet => 4,
    }
}

pub fn fan_mode_value(mode: FanMode) -> u8 {
    match mode {
        FanMode::Automatic => 0,
        FanMode::Maximum => 1,
        FanMode::Custom => 2,
    }
}

/// Write the EC thermal profile and persist it to DCHU AppSettings.
pub fn apply_power_mode(bridge: &OemBridge, mode: PowerMode) -> WriteOutcome {
    write_feature(
        bridge,
        &profile_payload(mode),
        OFFSET_POWER_MODE,
        &[power_mode_value(mode)],
    )
}

/// Write the EC fan mode (auto/max/custom) and persist it.
pub fn apply_fan_mode(bridge: &OemBridge, mode: FanMode) -> WriteOutcome {
    let profile = fan_mode_value(mode);
    let packed = pack_u16(profile, 1);
    let payload = [SUB_PROFILE, 2, packed[0], packed[1]];
    write_feature(bridge, &payload, OFFSET_FAN_MODE, &[profile])
}

/// Write a manual fan duty percentage and persist it.
pub fn apply_fan_duty(bridge: &OemBridge, duty: u8) -> WriteOutcome {
    let duty = duty.clamp(20, 100);
    write_feature(
        bridge,
        &fan_duty_payload(duty),
        OFFSET_FAN_DUTY,
        &[duty],
    )
}

/// Write a hardware switch bit and persist it.
pub fn apply_switch(bridge: &OemBridge, index: u8, value: bool) -> WriteOutcome {
    write_feature(
        bridge,
        &switch_payload(index, value),
        OFFSET_SWITCHES + i32::from(index),
        &[u8::from(value)],
    )
}

/// Write the FlexiCharger start/stop thresholds.
pub fn apply_charge_threshold(bridge: &OemBridge, start: u8, stop: u8) -> WriteOutcome {
    write_feature(
        bridge,
        &charge_payload(start, stop),
        OFFSET_CHARGE,
        &[start, stop],
    )
}

fn write_feature(
    bridge: &OemBridge,
    payload: &[u8],
    persist_offset: i32,
    persist_value: &[u8],
) -> WriteOutcome {
    let Some(rc) = bridge.set_command(CMD_FEATURE, payload) else {
        return WriteOutcome::Unavailable;
    };
    if rc < 0 {
        return WriteOutcome::Rejected;
    }
    // Mirror CC40: the EC write is followed by an AppSettings persist so the
    // setting survives a reboot / is applied by the firmware on next boot.
    bridge.write_settings(PAGE_SWITCHES, persist_offset, persist_value);
    WriteOutcome::Applied
}
