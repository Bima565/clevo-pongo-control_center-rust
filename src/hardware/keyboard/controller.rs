use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::state::KeyboardEffectKind;

#[cfg(windows)]
use super::fx::effects::{self, Effect};

enum KeyboardCmd {
    ApplyStatic { rgb: [u8; 3], persist: bool },
    StartEffect {
        kind: KeyboardEffectKind,
        persist: bool,
    },
    StopLighting,
    SetBrightness {
        level: u8,
        static_rgb: [u8; 3],
        reapply_static: bool,
        persist: bool,
    },
    SetSleepTimer {
        enabled: bool,
        hours: u8,
        minutes: u8,
        seconds: u8,
    },
    Shutdown,
}

pub struct KeyboardController {
    sender: Option<Sender<KeyboardCmd>>,
    brightness: Arc<AtomicU8>,
    live_rgb: Arc<Mutex<Option<[u8; 3]>>>,
    connected: Arc<AtomicBool>,
}

impl KeyboardController {
    pub fn new(initial_brightness: u8) -> Self {
        let brightness = Arc::new(AtomicU8::new(initial_brightness.min(4)));
        let live_rgb = Arc::new(Mutex::new(None));
        let connected = Arc::new(AtomicBool::new(false));
        let (sender, receiver) = mpsc::channel();

        let b_clone = Arc::clone(&brightness);
        let l_clone = Arc::clone(&live_rgb);
        let c_clone = Arc::clone(&connected);

        let _ = thread::Builder::new()
            .name("keyboard-fx-worker".to_owned())
            .spawn(move || keyboard_worker_loop(receiver, b_clone, l_clone, c_clone));

        Self {
            sender: Some(sender),
            brightness,
            live_rgb,
            connected,
        }
    }

    pub fn is_connected(&self) -> bool {
        self.connected.load(Ordering::Relaxed)
    }

    pub fn live_rgb(&self) -> Option<[u8; 3]> {
        self.live_rgb.lock().ok().and_then(|g| *g)
    }

    pub fn set_brightness(
        &mut self,
        level: u8,
        active_effect: KeyboardEffectKind,
        static_rgb: [u8; 3],
        effect_running: bool,
        persist: bool,
    ) {
        let lvl = level.min(4);
        self.brightness.store(lvl, Ordering::Relaxed);
        if let Some(ref tx) = self.sender {
            let _ = tx.send(KeyboardCmd::SetBrightness {
                level: lvl,
                static_rgb,
                reapply_static: active_effect == KeyboardEffectKind::Static || !effect_running,
                persist,
            });
        }
    }

    pub fn set_sleep_timer(&self, enabled: bool, hours: u8, minutes: u8, seconds: u8) {
        if let Some(ref tx) = self.sender {
            let _ = tx.send(KeyboardCmd::SetSleepTimer {
                enabled,
                hours,
                minutes,
                seconds,
            });
        }
    }

    /// Apply a static colour. When `persist` is true the colour is also stored
    /// into the DCHU boot-effect slot so the keyboard powers on with it.
    pub fn apply_static(&mut self, rgb: [u8; 3], persist: bool) {
        if let Some(ref tx) = self.sender {
            let _ = tx.send(KeyboardCmd::ApplyStatic { rgb, persist });
        }
    }

    pub fn start_effect(&mut self, kind: KeyboardEffectKind, persist: bool) {
        if let Some(ref tx) = self.sender {
            let _ = tx.send(KeyboardCmd::StartEffect { kind, persist });
        }
    }

    pub fn stop_lighting(&mut self) {
        if let Some(ref tx) = self.sender {
            let _ = tx.send(KeyboardCmd::StopLighting);
        }
    }
}

impl Drop for KeyboardController {
    fn drop(&mut self) {
        if let Some(tx) = self.sender.take() {
            let _ = tx.send(KeyboardCmd::Shutdown);
        }
    }
}

#[cfg(windows)]
fn keyboard_worker_loop(
    receiver: Receiver<KeyboardCmd>,
    brightness: Arc<AtomicU8>,
    live_rgb: Arc<Mutex<Option<[u8; 3]>>>,
    connected: Arc<AtomicBool>,
) {
    let writer = match InsydeKeyboardWriter::connect() {
        Ok(w) => {
            crate::logger::info("KB-CTRL", "Connected to InsydeDCHU.dll keyboard RGB");
            Some(w)
        }
        Err(err) => {
            crate::logger::error("KB-CTRL", &format!("InsydeDCHU.dll connect failed: {err}"));
            None
        }
    };
    connected.store(writer.is_some(), Ordering::Relaxed);

    let mut active_effect: Option<Box<dyn Effect>> = None;
    let mut next_frame_at = Instant::now();

    loop {
        // Wait for next command (blocking when idle, timed when running an effect)
        let first_cmd = if active_effect.is_some() {
            let now = Instant::now();
            if now >= next_frame_at {
                match receiver.try_recv() {
                    Ok(cmd) => Some(cmd),
                    Err(TryRecvError::Empty) => None,
                    Err(TryRecvError::Disconnected) => return,
                }
            } else {
                let wait = (next_frame_at - now).min(Duration::from_millis(25));
                match receiver.recv_timeout(wait) {
                    Ok(cmd) => Some(cmd),
                    Err(mpsc::RecvTimeoutError::Timeout) => None,
                    Err(mpsc::RecvTimeoutError::Disconnected) => return,
                }
            }
        } else {
            match receiver.recv() {
                Ok(cmd) => Some(cmd),
                Err(_) => return,
            }
        };

        // Drain all queued commands so rapid clicks/drags never lag
        let mut pending = Vec::new();
        if let Some(cmd) = first_cmd {
            pending.push(cmd);
            while let Ok(more) = receiver.try_recv() {
                pending.push(more);
            }
        }

        for cmd in pending {
            match cmd {
                KeyboardCmd::Shutdown => return,
                KeyboardCmd::ApplyStatic { rgb, persist } => {
                    active_effect = None;
                    let lvl = brightness.load(Ordering::Relaxed);
                    let scaled = scale_rgb(rgb, lvl);
                    if let Some(ref w) = writer {
                        w.write_static_color(scaled, rgb, persist);
                    }
                    if let Ok(mut live) = live_rgb.lock() {
                        *live = Some(scaled);
                    }
                }
                KeyboardCmd::StartEffect { kind, persist } => {
                    let theme_id = match kind {
                        KeyboardEffectKind::Static => {
                            active_effect = None;
                            continue;
                        }
                        KeyboardEffectKind::Breathe => "breathe",
                        KeyboardEffectKind::NewColourBreathe => "newcolourbreathe",
                        KeyboardEffectKind::ColourTransform => "colourtransform",
                        KeyboardEffectKind::Strobe => "strobe",
                        KeyboardEffectKind::MusicAdaptive => "musicadaptive",
                        KeyboardEffectKind::RgbZones => "rgbzones",
                        KeyboardEffectKind::TypingBoost => "fireflicker",
                        KeyboardEffectKind::ScreenReactive => "screenreactive",
                    };
                    active_effect = effects::create_effect(theme_id);
                    if active_effect.is_some() {
                        crate::logger::info("KB-CTRL", &format!("Started effect: {theme_id}"));
                        if persist {
                            // Store the effect id as the boot-effect selector so the
                            // firmware resumes the same mode on the next power-on.
                            if let Some(ref w) = writer {
                                w.write_boot_effect(theme_id);
                            }
                        }
                    } else {
                        crate::logger::error("KB-CTRL", &format!("Unknown effect id: {theme_id}"));
                    }
                    next_frame_at = Instant::now();
                }
                KeyboardCmd::StopLighting => {
                    active_effect = None;
                    if let Some(ref w) = writer {
                        w.write_static_color([0, 0, 0], [0, 0, 0], false);
                    }
                    if let Ok(mut live) = live_rgb.lock() {
                        *live = Some([0, 0, 0]);
                    }
                }
                KeyboardCmd::SetBrightness {
                    level,
                    static_rgb,
                    reapply_static,
                    persist,
                } => {
                    if let Some(ref w) = writer {
                        w.write_brightness(level);
                        if reapply_static {
                            let scaled = scale_rgb(static_rgb, level);
                            w.write_static_color(scaled, static_rgb, persist);
                            if let Ok(mut live) = live_rgb.lock() {
                                *live = Some(scaled);
                            }
                        }
                    }
                }
                KeyboardCmd::SetSleepTimer {
                    enabled,
                    hours,
                    minutes,
                    seconds,
                } => {
                    if let Some(ref w) = writer {
                        w.write_sleep_timer(enabled, hours, minutes, seconds);
                    }
                }
            }
        }

        // Advance active effect frame if due
        if let Some(ref mut effect) = active_effect {
            if Instant::now() >= next_frame_at {
                if let Some(frame) = effect.next_frame() {
                    let lvl = brightness.load(Ordering::Relaxed);
                    let raw = [frame.colour.r, frame.colour.g, frame.colour.b];
                    let scaled = scale_rgb(raw, lvl);

                    if let Some(ref w) = writer {
                        w.write_frame_color(scaled);
                    }
                    if let Ok(mut live) = live_rgb.lock() {
                        *live = Some(scaled);
                    }

                    next_frame_at = Instant::now() + frame.duration.max(Duration::from_millis(16));
                } else {
                    active_effect = None;
                }
            }
        }
    }
}

#[cfg(not(windows))]
fn keyboard_worker_loop(
    _receiver: Receiver<KeyboardCmd>,
    _brightness: Arc<AtomicU8>,
    _live_rgb: Arc<Mutex<Option<[u8; 3]>>>,
    _connected: Arc<AtomicBool>,
) {
}

fn scale_rgb(rgb: [u8; 3], brightness: u8) -> [u8; 3] {
    if brightness == 0 {
        return [0, 0, 0];
    }
    let scale = (brightness.min(4) as f32) / 4.0;
    [
        (rgb[0] as f32 * scale).round() as u8,
        (rgb[1] as f32 * scale).round() as u8,
        (rgb[2] as f32 * scale).round() as u8,
    ]
}

#[cfg(windows)]
type FnSetDchuData = unsafe extern "system" fn(u32, *const u8, u32) -> u32;

#[cfg(windows)]
type FnWriteAppSettings = unsafe extern "system" fn(u32, u32, u32, *const u8) -> u32;

#[cfg(windows)]
struct InsydeKeyboardWriter {
    module: *mut std::ffi::c_void,
    set_dchu_data: FnSetDchuData,
    write_app_settings: FnWriteAppSettings,
}

#[cfg(windows)]
unsafe impl Send for InsydeKeyboardWriter {}

#[cfg(windows)]
impl InsydeKeyboardWriter {
    fn connect() -> Result<Self, String> {
        use std::ffi::c_void;
        use std::os::windows::ffi::OsStrExt;

        const LOAD_WITH_ALTERED_SEARCH_PATH: u32 = 0x0000_0008;

        #[link(name = "kernel32")]
        extern "system" {
            fn LoadLibraryExW(file_name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
            fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
            fn FreeLibrary(module: *mut c_void) -> i32;
        }

        for path in crate::hardware::monitors::fan::dll_candidates("InsydeDCHU.dll") {
            if !path.is_file() {
                continue;
            }
            let wide: Vec<u16> = path
                .as_os_str()
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();
            let module = unsafe {
                LoadLibraryExW(
                    wide.as_ptr(),
                    std::ptr::null_mut(),
                    LOAD_WITH_ALTERED_SEARCH_PATH,
                )
            };
            if module.is_null() {
                continue;
            }

            let sym_set = unsafe { GetProcAddress(module, b"SetDCHU_Data\0".as_ptr()) };
            let sym_write = unsafe { GetProcAddress(module, b"WriteAppSettings\0".as_ptr()) };
            if sym_set.is_null() || sym_write.is_null() {
                unsafe {
                    FreeLibrary(module);
                }
                continue;
            }

            return Ok(Self {
                module,
                set_dchu_data: unsafe { std::mem::transmute(sym_set) },
                write_app_settings: unsafe { std::mem::transmute(sym_write) },
            });
        }

        Err("InsydeDCHU.dll not found for keyboard RGB control".to_owned())
    }

    /// Fast per-frame LED update for dynamic animations (only calls SetDCHU_Data under DCHU_LOCK).
    fn write_frame_color(&self, scaled_rgb: [u8; 3]) {
        let dchu_data = [scaled_rgb[1], scaled_rgb[0], scaled_rgb[2], 0xF0];
        let _guard = crate::hardware::DCHU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        unsafe {
            (self.set_dchu_data)(103, dchu_data.as_ptr(), dchu_data.len() as u32);
        }
    }

    /// Static colour update. With `persist` the raw colour and the boot-effect
    /// mode byte are written into DCHU AppSettings so the firmware restores the
    /// colour in the next boot-effect cycle; without it the write is live only.
    fn write_static_color(&self, scaled_rgb: [u8; 3], raw_rgb: [u8; 3], persist: bool) {
        let dchu_data = [scaled_rgb[1], scaled_rgb[0], scaled_rgb[2], 0xF0];
        let mode: u8 = 8;
        let _guard = crate::hardware::DCHU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        unsafe {
            (self.set_dchu_data)(103, dchu_data.as_ptr(), dchu_data.len() as u32);
            if persist {
                (self.write_app_settings)(2, 81, raw_rgb.len() as u32, raw_rgb.as_ptr());
                (self.write_app_settings)(2, 32, 1, &mode);
            }
        }
    }

    /// Persist the selected effect id into the DCHU boot-effect slot.
    fn write_boot_effect(&self, effect_id: &str) {
        // Map effect id -> firmware mode code. `8` is the static-colour mode
        // used by CC40; animated modes use their own code in the same slot.
        let mode: u8 = match effect_id {
            "breathe" => 0,
            "newcolourbreathe" => 1,
            "colourtransform" => 2,
            "strobe" => 3,
            "musicadaptive" => 4,
            "rgbzones" => 5,
            "fireflicker" => 6,
            "screenreactive" => 7,
            _ => 8,
        };
        let _guard = crate::hardware::DCHU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        unsafe {
            (self.write_app_settings)(2, 32, 1, &mode);
        }
    }

    fn write_brightness(&self, level: u8) {
        let lvl = level.min(4);
        let _guard = crate::hardware::DCHU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        unsafe {
            (self.write_app_settings)(2, 35, 1, &lvl);
        }
    }

    fn write_sleep_timer(&self, enabled: bool, hours: u8, minutes: u8, seconds: u8) {
        let buf = [
            enabled as u8,
            hours.min(23),
            minutes.min(59),
            seconds.min(59),
        ];
        let _guard = crate::hardware::DCHU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        unsafe {
            (self.write_app_settings)(2, 36, buf.len() as u32, buf.as_ptr());
        }
    }
}

#[cfg(windows)]
impl Drop for InsydeKeyboardWriter {
    fn drop(&mut self) {
        #[link(name = "kernel32")]
        extern "system" {
            fn FreeLibrary(module: *mut std::ffi::c_void) -> i32;
        }
        if !self.module.is_null() {
            unsafe {
                FreeLibrary(self.module);
            }
        }
    }
}
