use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyboardReadings {
    pub color: [u8; 3],
    pub brightness: u8,
    pub sleep_enabled: bool,
    pub sleep_hours: u8,
    pub sleep_minutes: u8,
    pub sleep_seconds: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FanReadings {
    pub cpu_rpm: Option<u32>,
    pub cpu_duty_pct: u32,
    pub gpu_rpm: Option<u32>,
    pub gpu_duty_pct: u32,
    pub cpu_temp_c: Option<u32>,
    pub gpu_temp_c: Option<u32>,
    pub keyboard: Option<KeyboardReadings>,
}

pub struct FanMonitor {
    receiver: Receiver<Result<FanReadings, String>>,
    _worker: Option<JoinHandle<()>>,
}

impl FanMonitor {
    pub fn start() -> Self {
        let (sender, receiver) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("dchu-monitor".to_owned())
            .spawn(move || monitor_fans(sender));

        match worker {
            Ok(worker) => Self {
                receiver,
                _worker: Some(worker),
            },
            Err(error) => {
                drop(receiver);
                let (sender, receiver) = mpsc::channel();
                let _ = sender.send(Err(format!("Could not start DCHU monitor: {error}")));
                Self {
                    receiver,
                    _worker: None,
                }
            }
        }
    }

    pub fn try_latest(&self) -> Option<Result<FanReadings, String>> {
        let mut latest = None;
        loop {
            match self.receiver.try_recv() {
                Ok(readings) => latest = Some(readings),
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => return latest,
            }
        }
    }
}

fn monitor_fans(sender: mpsc::Sender<Result<FanReadings, String>>) {
    loop {
        let mut reader = match FanReader::connect() {
            Ok(reader) => reader,
            Err(error) => {
                if sender.send(Err(error)).is_err() {
                    return;
                }
                thread::sleep(Duration::from_secs(5));
                continue;
            }
        };

        loop {
            match reader.read() {
                Ok(readings) => {
                    if sender.send(Ok(readings)).is_err() {
                        return;
                    }
                    thread::sleep(Duration::from_millis(500));
                }
                Err(error) => {
                    if sender.send(Err(error)).is_err() {
                        return;
                    }
                    thread::sleep(Duration::from_secs(5));
                    break;
                }
            }
        }
    }
}

#[cfg(windows)]
struct FanReader {
    module: *mut std::ffi::c_void,
    get_buffer: GetDchuBuffer,
    read_app_settings: Option<ReadAppSettingsFn>,
}

#[cfg(windows)]
type GetDchuBuffer = unsafe extern "system" fn(i32, *mut u8) -> i32;

#[cfg(windows)]
type ReadAppSettingsFn = unsafe extern "system" fn(i32, i32, i32, *mut u8) -> i32;

#[cfg(windows)]
impl FanReader {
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

        let paths = dll_candidates("InsydeDCHU.dll");
        let mut searched = Vec::new();

        for path in paths {
            if !path.is_file() {
                continue;
            }
            searched.push(path.display().to_string());

            let wide_path = path
                .as_os_str()
                .encode_wide()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>();
            let module = unsafe {
                LoadLibraryExW(
                    wide_path.as_ptr(),
                    std::ptr::null_mut(),
                    LOAD_WITH_ALTERED_SEARCH_PATH,
                )
            };
            if module.is_null() {
                continue;
            }

            let symbol = unsafe { GetProcAddress(module, b"GetDCHU_Data_Buffer\0".as_ptr()) };
            if symbol.is_null() {
                unsafe {
                    FreeLibrary(module);
                }
                return Err("InsydeDCHU.dll does not export GetDCHU_Data_Buffer.".to_owned());
            }

            let get_buffer: GetDchuBuffer = unsafe { std::mem::transmute(symbol) };
            let read_sym = unsafe { GetProcAddress(module, b"ReadAppSettings\0".as_ptr()) };
            let read_app_settings = if read_sym.is_null() {
                None
            } else {
                Some(unsafe { std::mem::transmute::<_, ReadAppSettingsFn>(read_sym) })
            };

            return Ok(Self {
                module,
                get_buffer,
                read_app_settings,
            });
        }

        if searched.is_empty() {
            return Err(format!(
                "DCHU monitoring unavailable: InsydeDCHU.dll was not found. Searched locations: {}",
                dll_candidates("InsydeDCHU.dll")
                    .iter()
                    .map(|path| path.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }

        Err(format!(
            "DCHU monitoring unavailable: could not load InsydeDCHU.dll from {}. Check that the DLL and its runtime dependencies are present.",
            searched.join(", ")
        ))
    }

    fn read(&mut self) -> Result<FanReadings, String> {
        const SENSOR_BUFFER_COMMAND: i32 = 12;

        let mut buffer = [0_u8; 256];
        let mut kb_buf = [0_u8; 100];
        let (status, kb_status) = {
            let _guard = crate::hardware::DCHU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let s = unsafe { (self.get_buffer)(SENSOR_BUFFER_COMMAND, buffer.as_mut_ptr()) };
            let ks = if s == SENSOR_BUFFER_COMMAND {
                self.read_app_settings.map(|read_settings| unsafe {
                    read_settings(2, 0, kb_buf.len() as i32, kb_buf.as_mut_ptr())
                })
            } else {
                None
            };
            (s, ks)
        };

        // This DLL returns the command ID on a successful sensor-buffer read.
        if status != SENSOR_BUFFER_COMMAND {
            return Err(format!(
                "InsydeDCHU sensor read failed with status {status}."
            ));
        }

        let mut readings = parse_sensor_buffer(&buffer);
        if let Some(ks) = kb_status {
            if ks >= 0 {
                readings.keyboard = Some(parse_keyboard_settings(&kb_buf));
            }
        }

        Ok(readings)
    }
}

#[cfg(windows)]
impl Drop for FanReader {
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

#[cfg(windows)]
pub(crate) fn dll_candidates(file_name: &str) -> Vec<std::path::PathBuf> {
    use std::path::PathBuf;

    let mut candidates = Vec::new();
    if let Ok(executable) = std::env::current_exe() {
        for ancestor in executable.ancestors().skip(1) {
            candidates.push(ancestor.join("dlls").join(file_name));
            candidates.push(ancestor.join(file_name));
        }
    }
    if let Ok(current_dir) = std::env::current_dir() {
        candidates.push(current_dir.join("dlls").join(file_name));
        candidates.push(current_dir.join(file_name));
    }

    let mut unique = Vec::<PathBuf>::new();
    for candidate in candidates {
        if !unique.contains(&candidate) {
            unique.push(candidate);
        }
    }
    unique
}

#[cfg(not(windows))]
struct FanReader;

#[cfg(not(windows))]
impl FanReader {
    fn connect() -> Result<Self, String> {
        Err("DCHU monitoring through InsydeDCHU.dll is only supported on Windows.".to_owned())
    }

    fn read(&mut self) -> Result<FanReadings, String> {
        Err("DCHU monitoring is unavailable on this platform.".to_owned())
    }
}

#[cfg(windows)]
fn parse_sensor_buffer(buffer: &[u8; 256]) -> FanReadings {
    const CPU_TACHOMETER_OFFSET: usize = 2;
    const GPU_TACHOMETER_OFFSET: usize = 4;
    const CPU_DUTY_OFFSET: usize = 16;
    const CPU_TEMP_OFFSET: usize = 17;
    const GPU_DUTY_OFFSET: usize = 19;
    const GPU_TEMP_OFFSET: usize = 20;

    FanReadings {
        cpu_rpm: tachometer_rpm(buffer, CPU_TACHOMETER_OFFSET),
        cpu_duty_pct: duty_percent(buffer[CPU_DUTY_OFFSET]),
        gpu_rpm: tachometer_rpm(buffer, GPU_TACHOMETER_OFFSET),
        gpu_duty_pct: duty_percent(buffer[GPU_DUTY_OFFSET]),
        cpu_temp_c: sanitize_temp(buffer[CPU_TEMP_OFFSET]),
        gpu_temp_c: sanitize_temp(buffer[GPU_TEMP_OFFSET]),
        keyboard: None,
    }
}

#[cfg(windows)]
fn parse_keyboard_settings(buf: &[u8; 100]) -> KeyboardReadings {
    KeyboardReadings {
        color: [buf[81], buf[82], buf[83]],
        brightness: buf[35].min(4),
        sleep_enabled: buf[36] != 0,
        sleep_hours: buf[37].min(23),
        sleep_minutes: buf[38].min(59),
        sleep_seconds: buf[39].min(59),
    }
}

#[cfg(windows)]
fn sanitize_temp(raw: u8) -> Option<u32> {
    if raw > 0 && raw < 125 {
        Some(raw as u32)
    } else {
        None
    }
}

#[cfg(windows)]
fn tachometer_rpm(buffer: &[u8; 256], offset: usize) -> Option<u32> {
    let count = u16::from_be_bytes([*buffer.get(offset)?, *buffer.get(offset + 1)?]) as u32;
    if count == 0 {
        return Some(0);
    }

    // Clevo's tachometer count is inverse to RPM; this is the stock-app conversion.
    let rpm = (2_156_000 + count / 2) / count;
    (rpm <= 15_000).then_some(rpm)
}

#[cfg(windows)]
fn duty_percent(raw: u8) -> u32 {
    (raw as u32 * 100 + 127) / 255
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(windows)]
    fn parses_clevo_sensor_buffer() {
        let mut buffer = [0_u8; 256];
        buffer[2..4].copy_from_slice(&463_u16.to_be_bytes());
        buffer[4..6].copy_from_slice(&464_u16.to_be_bytes());
        buffer[16] = 128;
        buffer[17] = 52;
        buffer[19] = 255;
        buffer[20] = 48;

        let readings = parse_sensor_buffer(&buffer);
        assert_eq!(readings.cpu_rpm, Some(4_657));
        assert_eq!(readings.gpu_rpm, Some(4_647));
        assert_eq!(readings.cpu_duty_pct, 50);
        assert_eq!(readings.gpu_duty_pct, 100);
        assert_eq!(readings.cpu_temp_c, Some(52));
        assert_eq!(readings.gpu_temp_c, Some(48));
    }

    #[test]
    #[cfg(windows)]
    fn parses_keyboard_app_settings() {
        let mut buf = [0_u8; 100];
        buf[35] = 4;
        buf[36] = 0;
        buf[39] = 30;
        buf[81] = 23;
        buf[82] = 0;
        buf[83] = 38;

        let kb = parse_keyboard_settings(&buf);
        assert_eq!(kb.color, [23, 0, 38]);
        assert_eq!(kb.brightness, 4);
        assert!(!kb.sleep_enabled);
        assert_eq!(kb.sleep_seconds, 30);
    }

    #[test]
    #[cfg(windows)]
    fn reports_stopped_fans_as_zero_rpm() {
        assert_eq!(tachometer_rpm(&[0; 256], 2), Some(0));
        assert_eq!(duty_percent(0), 0);
    }

    #[test]
    #[cfg(windows)]
    #[ignore = "requires a Clevo system with InsydeDCHU.dll"]
    fn reads_live_fan_data_without_writing_to_the_ec() {
        let mut reader = FanReader::connect().expect("connect to InsydeDCHU.dll");
        let readings = reader.read().expect("read fan sensor buffer");
        println!("{readings:?}");
    }
}
