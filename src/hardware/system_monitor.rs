use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriveReading {
    pub letter: &'static str,
    pub used_pct: u32,
    pub total_gb: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryReadings {
    pub percent: Option<u8>,
    pub is_plugged_in: bool,
    pub is_charging: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LockKeyStates {
    pub caps_lock: bool,
    pub num_lock: bool,
    pub scr_lock: bool,
}

#[derive(Debug, Clone)]
pub struct SystemReadings {
    pub cpu_clock_mhz: Option<u32>,
    pub cpu_usage_pct: Option<u32>,
    pub gpu_active: bool,
    pub gpu_clock_mhz: Option<u32>,
    pub gpu_temp_c: Option<u32>,
    pub gpu_usage_pct: Option<u32>,
    pub mem_usage_pct: u32,
    pub mem_total_gb: u32,
    pub drives: Vec<DriveReading>,
    pub battery: BatteryReadings,
    pub lock_keys: LockKeyStates,
}

pub struct SystemMonitor {
    receiver: Receiver<SystemReadings>,
    _worker: Option<JoinHandle<()>>,
}

impl SystemMonitor {
    pub fn start() -> Self {
        let (sender, receiver) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("system-monitor".to_owned())
            .spawn(move || monitor_system(sender));

        Self {
            receiver,
            _worker: worker.ok(),
        }
    }

    pub fn try_latest(&self) -> Option<SystemReadings> {
        let mut latest = None;
        loop {
            match self.receiver.try_recv() {
                Ok(readings) => latest = Some(readings),
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => return latest,
            }
        }
    }
}

#[cfg(windows)]
fn monitor_system(sender: mpsc::Sender<SystemReadings>) {
    let mut cpu_times = CpuTimesSampler::new();
    let cpu_dll = CpuSpeedDll::load();
    let gpu_dll = NvGpuDll::load();

    loop {
        let cpu_clock_mhz = cpu_dll.as_ref().and_then(|d| d.read_clock_mhz());
        let cpu_usage_pct = cpu_times.sample_usage_pct();

        let (gpu_active, gpu_clock_mhz, gpu_temp_c, gpu_usage_pct) = match &gpu_dll {
            Some(gpu) => gpu.sample(),
            None => (false, None, None, None),
        };

        let (mem_usage_pct, mem_total_gb) = read_memory_status();
        let drives = read_drives();
        let battery = read_battery_status();
        let lock_keys = read_lock_keys();

        let readings = SystemReadings {
            cpu_clock_mhz,
            cpu_usage_pct,
            gpu_active,
            gpu_clock_mhz,
            gpu_temp_c,
            gpu_usage_pct,
            mem_usage_pct,
            mem_total_gb,
            drives,
            battery,
            lock_keys,
        };

        if sender.send(readings).is_err() {
            return;
        }
        thread::sleep(Duration::from_secs(1));
    }
}

#[cfg(not(windows))]
fn monitor_system(_sender: mpsc::Sender<SystemReadings>) {}

// -----------------------------------------------------------------------------
// Win32 Native Samplers (CPU Usage, RAM, Storage, Battery, Lock Keys)
// -----------------------------------------------------------------------------

#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FileTime {
    low: u32,
    high: u32,
}

#[cfg(windows)]
impl FileTime {
    fn as_u64(self) -> u64 {
        ((self.high as u64) << 32) | (self.low as u64)
    }
}

#[cfg(windows)]
struct CpuTimesSampler {
    prev_idle: u64,
    prev_total: u64,
    initialized: bool,
}

#[cfg(windows)]
impl CpuTimesSampler {
    fn new() -> Self {
        let mut sampler = Self {
            prev_idle: 0,
            prev_total: 0,
            initialized: false,
        };
        let _ = sampler.sample_usage_pct();
        sampler
    }

    fn sample_usage_pct(&mut self) -> Option<u32> {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetSystemTimes(
                idle_time: *mut FileTime,
                kernel_time: *mut FileTime,
                user_time: *mut FileTime,
            ) -> i32;
        }

        let mut idle = FileTime::default();
        let mut kernel = FileTime::default();
        let mut user = FileTime::default();

        let ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) };
        if ok == 0 {
            return None;
        }

        let idle_u = idle.as_u64();
        let total_u = kernel.as_u64().saturating_add(user.as_u64());

        if !self.initialized {
            self.prev_idle = idle_u;
            self.prev_total = total_u;
            self.initialized = true;
            return Some(0);
        }

        let delta_idle = idle_u.saturating_sub(self.prev_idle);
        let delta_total = total_u.saturating_sub(self.prev_total);
        self.prev_idle = idle_u;
        self.prev_total = total_u;

        if delta_total == 0 {
            return Some(0);
        }

        let busy = delta_total.saturating_sub(delta_idle);
        let pct = ((busy * 100 + delta_total / 2) / delta_total).min(100) as u32;
        Some(pct)
    }
}

#[cfg(windows)]
fn read_memory_status() -> (u32, u32) {
    #[repr(C)]
    struct MemoryStatusEx {
        length: u32,
        memory_load: u32,
        total_phys: u64,
        avail_phys: u64,
        total_page_file: u64,
        avail_page_file: u64,
        total_virtual: u64,
        avail_virtual: u64,
        avail_extended_virtual: u64,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalMemoryStatusEx(buffer: *mut MemoryStatusEx) -> i32;
    }

    let mut status = MemoryStatusEx {
        length: std::mem::size_of::<MemoryStatusEx>() as u32,
        memory_load: 0,
        total_phys: 0,
        avail_phys: 0,
        total_page_file: 0,
        avail_page_file: 0,
        total_virtual: 0,
        avail_virtual: 0,
        avail_extended_virtual: 0,
    };

    if unsafe { GlobalMemoryStatusEx(&mut status) } != 0 {
        let total_gb = ((status.total_phys as f64) / (1024.0 * 1024.0 * 1024.0)).round() as u32;
        (status.memory_load.min(100), total_gb.max(1))
    } else {
        (0, 16)
    }
}

#[cfg(windows)]
fn read_drives() -> Vec<DriveReading> {
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetDiskFreeSpaceExW(
            directory_name: *const u16,
            free_bytes_available: *mut u64,
            total_number_of_bytes: *mut u64,
            total_number_of_free_bytes: *mut u64,
        ) -> i32;
    }

    const LETTERS: [(&str, &str); 3] = [("C:", "C:\\"), ("D:", "D:\\"), ("E:", "E:\\")];
    let mut out = Vec::with_capacity(3);

    for (label, root) in LETTERS {
        let wide: Vec<u16> = std::ffi::OsStr::new(root)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let mut avail = 0_u64;
        let mut total = 0_u64;
        let mut free = 0_u64;
        if unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut avail, &mut total, &mut free) } != 0
            && total > 0
        {
            let used = total.saturating_sub(free);
            let used_pct = ((used as f64 / total as f64) * 100.0).round() as u32;
            let total_gb = ((total as f64) / (1024.0 * 1024.0 * 1024.0)).round() as u32;
            out.push(DriveReading {
                letter: label,
                used_pct: used_pct.min(100),
                total_gb,
            });
        }
    }

    out
}

#[cfg(windows)]
fn read_battery_status() -> BatteryReadings {
    #[repr(C)]
    struct SystemPowerStatus {
        ac_line_status: u8,
        battery_flag: u8,
        battery_life_percent: u8,
        system_status_flag: u8,
        battery_life_time: u32,
        battery_full_life_time: u32,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemPowerStatus(status: *mut SystemPowerStatus) -> i32;
    }

    let mut st = SystemPowerStatus {
        ac_line_status: 0,
        battery_flag: 0,
        battery_life_percent: 255,
        system_status_flag: 0,
        battery_life_time: 0,
        battery_full_life_time: 0,
    };

    if unsafe { GetSystemPowerStatus(&mut st) } != 0 {
        let percent = if st.battery_life_percent <= 100 {
            Some(st.battery_life_percent)
        } else {
            None
        };
        BatteryReadings {
            percent,
            is_plugged_in: st.ac_line_status == 1,
            is_charging: (st.battery_flag & 8) != 0,
        }
    } else {
        BatteryReadings {
            percent: None,
            is_plugged_in: true,
            is_charging: false,
        }
    }
}

#[cfg(windows)]
fn read_lock_keys() -> LockKeyStates {
    #[link(name = "user32")]
    extern "system" {
        fn GetKeyState(vkey: i32) -> i16;
    }

    const VK_CAPITAL: i32 = 0x14;
    const VK_NUMLOCK: i32 = 0x90;
    const VK_SCROLL: i32 = 0x91;

    unsafe {
        LockKeyStates {
            caps_lock: (GetKeyState(VK_CAPITAL) & 1) != 0,
            num_lock: (GetKeyState(VK_NUMLOCK) & 1) != 0,
            scr_lock: (GetKeyState(VK_SCROLL) & 1) != 0,
        }
    }
}

// -----------------------------------------------------------------------------
// OEM DLL Loaders: GetCurrentCpuSpeed.dll & NVGPU_DLL.dll (Read-Only)
// -----------------------------------------------------------------------------

#[cfg(windows)]
unsafe fn load_dll(file_name: &str) -> Option<*mut std::ffi::c_void> {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;

    const LOAD_WITH_ALTERED_SEARCH_PATH: u32 = 0x0000_0008;

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryExW(file_name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
    }

    for path in super::fan_monitor::dll_candidates(file_name) {
        if !path.is_file() {
            continue;
        }
        let wide: Vec<u16> = path
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let handle = LoadLibraryExW(
            wide.as_ptr(),
            std::ptr::null_mut(),
            LOAD_WITH_ALTERED_SEARCH_PATH,
        );
        if !handle.is_null() {
            return Some(handle);
        }
    }
    None
}

#[cfg(windows)]
struct CpuSpeedDll {
    module: *mut std::ffi::c_void,
    base_mhz: u32,
    get_perf: unsafe extern "system" fn() -> f64,
}

#[cfg(windows)]
impl CpuSpeedDll {
    fn load() -> Option<Self> {
        use std::ffi::c_void;

        #[link(name = "kernel32")]
        extern "system" {
            fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
            fn FreeLibrary(module: *mut c_void) -> i32;
        }

        let module = unsafe { load_dll("GetCurrentCpuSpeed.dll")? };
        let sym_base = unsafe { GetProcAddress(module, b"GetBaseSpeed\0".as_ptr()) };
        let sym_perf = unsafe { GetProcAddress(module, b"GetProcessorPerformance\0".as_ptr()) };
        if sym_base.is_null() || sym_perf.is_null() {
            unsafe {
                FreeLibrary(module);
            }
            return None;
        }

        let get_base: unsafe extern "system" fn() -> i32 = unsafe { std::mem::transmute(sym_base) };
        let get_perf: unsafe extern "system" fn() -> f64 = unsafe { std::mem::transmute(sym_perf) };
        let base = unsafe { get_base() };
        if base <= 0 {
            unsafe {
                FreeLibrary(module);
            }
            return None;
        }

        Some(Self {
            module,
            base_mhz: base as u32,
            get_perf,
        })
    }

    fn read_clock_mhz(&self) -> Option<u32> {
        let perf = unsafe { (self.get_perf)() };
        if !perf.is_finite() || perf <= 0.0 {
            return None;
        }
        // On Pongo 725, GetProcessorPerformance returns a multiplier (e.g. 1.19 -> 119%),
        // but guard against >10.0 in case another system returns percentage (e.g. 119.0).
        let multiplier = if perf > 10.0 { perf / 100.0 } else { perf };
        let mhz = (self.base_mhz as f64 * multiplier).round() as u32;
        (mhz >= 300 && mhz <= 7000).then_some(mhz)
    }
}

#[cfg(windows)]
impl Drop for CpuSpeedDll {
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
struct NvGpuDll {
    module: *mut std::ffi::c_void,
    check_status: unsafe extern "system" fn() -> i32,
    get_clock: unsafe extern "system" fn() -> i32,
    get_temp: unsafe extern "system" fn() -> i32,
    get_util: unsafe extern "system" fn() -> i32,
    close_api: Option<unsafe extern "system" fn() -> i32>,
}

#[cfg(windows)]
impl NvGpuDll {
    fn load() -> Option<Self> {
        use std::ffi::c_void;

        #[link(name = "kernel32")]
        extern "system" {
            fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
            fn FreeLibrary(module: *mut c_void) -> i32;
        }

        let module = unsafe { load_dll("NVGPU_DLL.dll")? };
        unsafe {
            let sym_init = GetProcAddress(module, b"InitGPU_API\0".as_ptr());
            let sym_sel = GetProcAddress(module, b"Set_GPU_Number\0".as_ptr());
            let sym_status = GetProcAddress(module, b"Check_NVStatus\0".as_ptr());
            let sym_clk = GetProcAddress(module, b"Get_GPU_Graphics_Clock\0".as_ptr());
            let sym_tmp = GetProcAddress(module, b"Get_GPU_Temp\0".as_ptr());
            let sym_utl = GetProcAddress(module, b"Get_GPU_Util\0".as_ptr());
            let sym_close = GetProcAddress(module, b"CloseGPU_API\0".as_ptr());

            if sym_init.is_null()
                || sym_sel.is_null()
                || sym_status.is_null()
                || sym_clk.is_null()
                || sym_tmp.is_null()
                || sym_utl.is_null()
            {
                FreeLibrary(module);
                return None;
            }

            let init_api: unsafe extern "system" fn() -> i32 = std::mem::transmute(sym_init);
            let set_num: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(sym_sel);
            if init_api() != 0 {
                FreeLibrary(module);
                return None;
            }
            let _ = set_num(0);

            Some(Self {
                module,
                check_status: std::mem::transmute(sym_status),
                get_clock: std::mem::transmute(sym_clk),
                get_temp: std::mem::transmute(sym_tmp),
                get_util: std::mem::transmute(sym_utl),
                close_api: (!sym_close.is_null()).then(|| std::mem::transmute(sym_close)),
            })
        }
    }

    fn sample(&self) -> (bool, Option<u32>, Option<u32>, Option<u32>) {
        unsafe {
            let active = (self.check_status)() != 0;
            if !active {
                return (false, None, None, None);
            }
            let clk = (self.get_clock)();
            let tmp = (self.get_temp)();
            let utl = (self.get_util)();

            let clock = (clk > 0 && clk < 5000).then_some(clk as u32);
            let temp = (tmp > 0 && tmp < 125).then_some(tmp as u32);
            let util = (utl >= 0 && utl <= 100).then_some(utl as u32);
            (clock.is_some(), clock, temp, util)
        }
    }
}

#[cfg(windows)]
impl Drop for NvGpuDll {
    fn drop(&mut self) {
        #[link(name = "kernel32")]
        extern "system" {
            fn FreeLibrary(module: *mut std::ffi::c_void) -> i32;
        }
        if let Some(close) = self.close_api {
            unsafe {
                let _ = close();
            }
        }
        if !self.module.is_null() {
            unsafe {
                FreeLibrary(self.module);
            }
        }
    }
}
