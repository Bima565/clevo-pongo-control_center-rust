# Clevo Pongo Control Center (Rust)

A lightweight Control Center built with **Rust + `eframe`/`egui`** for the **Axioo Pongo 725 (Clevo chassis)** laptop. It replaces the stock `CC40` Control Center (.NET/WPF) and talks **directly to the Clevo/Insyde OEM DLLs** to read hardware telemetry and control the RGB keyboard, brightness, sleep timer, and display refresh rate.

The UI uses a dark HUD aesthetic ("Obsidian Carbon") with a dynamic accent color that follows the active power mode, a fully vector-drawn Pongo 725 keyboard deck, and a native Win32 OSD overlay.

> Full details on the 16 native DLLs (exports, ABI, role of each file) are in [`DLL_REFERENCE.md`](./DLL_REFERENCE.md).

---

## Features

### Tab 1 — SYSTEM
- **CPU & GPU telemetry** with a floating HUD and airflow animation:
  - CPU: real-time clock (GHz), usage %, temperature (i7-12650H).
  - GPU: NVIDIA RTX 2050 — clock, usage %, temperature, and active/suspended state.
- **Power Modes**: Performance, Entertainment, Power Saving, Quiet (theme accent animates accordingly).
- **Fan Matrix**: CPU/GPU fan RPM & duty cycle from `InsydeDCHU.dll`, with Automatic/Maximum/Custom modes.
- **Resources & Display**: RAM usage, C/D/E storage, Blue Light slider.
- **Hardware Switches**: Win Lock, Swap Win-Fn, Fn Lock, Touch Pad, Camera, Airplane, Caps/Num/Scr Lock.
- **Refresh Rate**: read & switch display refresh rate (60 Hz / 144 Hz) via Win32 `ChangeDisplaySettingsW`.
- **GPU Thermal Sensors** (via NVAPI `nvapi64.dll`): Core Die, VRAM Junction, Hot Spot, and Thermal Limit.

### Tab 2 — RGB DECK (Keyboard LED)
- **Pongo 725 keyboard deck** preview (full 6-row layout + numpad) lit according to the active color/effect.
- **Static color** via an interactive rainbow spectrum, 12 preset swatches, or a color picker.
- **8 dynamic effects**:
  1. Breathe
  2. New Colour Breathe
  3. Colour Transform
  4. Strobe Transform
  5. Music Adaptive (real-time audio visualizer via WASAPI)
  6. RGB Zone Test (R/G/B diagnostic)
  7. Typing Boost (reacts to typing speed via a low-level keyboard hook)
  8. Screen Reactive (Ambilight — matches the dominant on-screen color)
- **Brightness** with 5 levels (OFF, 25%, 50%, 75%, MAX) and a **Sleep Timer** (h:m:s).
- Automatically syncs with hardware state on startup and with the EC's Fn + Numpad `*` toggle.

### Tab 3 — CHARGER (FlexiCharger)
- Segmented 10-cell "Energy Core" battery visualization with `NOW`, `START`, and `STOP` markers.
- Charge policies: **Maximum** (95–100%), **Recommended** (70–80%), **Custom** (manual start/stop limits).
- Live battery telemetry (percentage, AC/DC, charging state) from `GetSystemPowerStatus`.

### System integration
- **Global hotkeys**: `Ctrl+Alt+←/→` to cycle effects, `Ctrl+Alt+Numpad *` to toggle lighting ON/OFF.
- **Native OSD overlay**: a Win32 layered/topmost window showing the effect name, SVG icon, and position indicator.
- **Logger**: writes to `pongo-control-center.log` next to the executable, including panic capture.

---

## Architecture & Project Layout

```text
src/
├── main.rs                     # Entry point, eframe app, top bar, action dispatch
├── state.rs                    # AppState, enums (tab, power mode, fan mode, charge mode, effects)
├── logger.rs                   # File logger + panic hook
├── ui/
│   ├── mod.rs                  # Color palette, ThemeAccent, HUD panel/gauge/bar/fan icon
│   ├── system.rs               # SYSTEM tab (telemetry, power modes, fan, switches, thermal)
│   ├── keyboard.rs             # RGB DECK tab (keycaps, effects, color, brightness, sleep)
│   └── charger.rs              # CHARGER tab (battery visualization & charge policy)
└── hardware/
    ├── mod.rs                  # DCHU_LOCK (global mutex for InsydeDCHU.dll calls)
    ├── fan_monitor.rs          # Thread polling fan/temp sensors + keyboard settings (500 ms)
    ├── system_monitor.rs       # Thread polling CPU/GPU/RAM/disk/battery/refresh (1 s)
    ├── keyboard_controller.rs  # RGB & effect worker thread, writes to InsydeDCHU.dll
    ├── hotkey.rs               # Global RegisterHotKey (Ctrl+Alt+...)
    ├── osd.rs                  # Win32 OSD overlay + SVG icon rendering
    └── keyboard_fx/
        ├── mod.rs              # Colour type
        ├── effects/            # 8 effects + Effect trait
        └── sensors/            # Audio (WASAPI), keyboard hook, screen sampler

assets/
├── beranda/                    # Hardware switch SVG icons (win_lock, touchpad, camera, ...)
├── keyboard/                   # Keyboard effect SVG icons
└── mode/                       # Power mode SVG icons

dlls/                           # 16 Clevo/Insyde OEM DLLs + VC++ runtime (see DLL_REFERENCE.md)
```

### How it works
1. `main.rs` creates `FanMonitor`, `SystemMonitor`, `KeyboardController`, `GlobalHotkeys`, and `OsdOverlay`.
2. Each monitor runs on its own thread and sends readings over an `mpsc` channel; the UI pulls the latest values (`try_latest`) without blocking rendering.
3. All calls into `InsydeDCHU.dll` are serialized via `DCHU_LOCK` so fan polling and RGB writes never deadlock inside the OEM DLL.
4. UI actions (change color/effect/brightness, change refresh rate) are either sent as commands to the worker or invoked directly against Win32 APIs.

---

## Requirements

- **Windows 10/11 x64** (all hardware modules are behind `#[cfg(windows)]`; non-Windows builds are stubs only).
- **Rust toolchain** (edition 2021).
- Kernel driver **`AcpiBridge.sys`** (`CLEVO-acpibridge1.inf`) and service **`CCDCHUService`** (`DCHUService.exe`) already installed — used by `InsydeDCHU.dll`.
- NVIDIA driver installed (`nvapi64.dll`) for extended GPU thermal sensors.
- The DLLs in [`dlls/`](./dlls) must be available at runtime (the loader searches `dlls/` relative to the executable and the working directory).

---

## Build & Run

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release

# Run
cargo run --release
```

Build output: `target/release/pongo-control-center.exe`.

Make sure the `dlls/` folder sits next to the executable (or in the working directory) so `InsydeDCHU.dll`, `GetCurrentCpuSpeed.dll`, `NVGPU_DLL.dll`, and the C++ runtime (`msvcp140.dll`, `vcruntime140*.dll`) can be loaded.

Running tests:

```bash
cargo test
```

---

## Dependencies

| Crate / Component | Purpose |
| :--- | :--- |
| `eframe` / `egui` 0.31 | Immediate-mode UI framework & native window |
| `egui_extras` (`svg`) | Render SVG assets (effect icons, buttons, modes) |
| `windows` 0.61 | Win32 bindings: hotkeys, OSD/GDI, audio (WASAPI), display settings, GDI |
| `InsydeDCHU.dll` | Read fan/temp sensors, read/write keyboard settings (DCHU/EC) |
| `GetCurrentCpuSpeed.dll` | Real-time CPU base clock + performance ratio |
| `NVGPU_DLL.dll` + `nvapi64.dll` | NVIDIA GPU clock, temperature, utilization, thermal sensors |
| Win32 API (`kernel32`, `user32`, `gdi32`) | RAM, disk, battery, lock keys, refresh rate, gamma |

---

## Implementation Notes

- **Hardware write paths implemented**: RGB keyboard color/effects, brightness and sleep timer (via `SetDCHU_Data` + `WriteAppSettings`); EC power/fan profiles, hardware switches and charge thresholds (via `InsydeDCHU.dll`); Windows power plans, airplane mode, blue-light gamma ramp, and display refresh rate.
- Hardware writes are model-, firmware-, driver-, and DLL-dependent. Live fan/sensor reads have been tested on a Clevo-based system; this does not verify every write path or guarantee support on other devices. Unsupported or rejected actions should be reported by the app instead of being treated as successful.
- Fan sensors are read with buffer command `12` from `GetDCHU_Data_Buffer`, then Clevo tachometer/duty/temperature offsets are mapped in `fan_monitor.rs`; keyboard state is read from `ReadAppSettings` page `2`.
- Temperature/clock/utilization values are range-validated so invalid readings are never displayed.

See [`DLL_REFERENCE.md`](./DLL_REFERENCE.md) for the full mapping of each UI feature to its OEM DLL/API, the complete list of exports, and the verified FFI signatures.
