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

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct GpuThermalReadings {
    pub core_temp_c: Option<f32>,
    pub memory_junction_c: Option<f32>,
    pub hot_spot_c: Option<f32>,
    pub thermal_limit_c: Option<f32>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GpuVramReadings {
    pub used_mb: Option<u32>,
    pub total_mb: Option<u32>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct NetworkThroughput {
    pub rx_mbps: f32,
    pub tx_mbps: f32,
}

#[derive(Debug, Clone)]
pub struct SystemReadings {
    pub cpu_clock_mhz: Option<u32>,
    pub cpu_usage_pct: Option<u32>,
    pub gpu_active: bool,
    pub gpu_clock_mhz: Option<u32>,
    pub gpu_temp_c: Option<u32>,
    pub gpu_usage_pct: Option<u32>,
    pub gpu_thermals: GpuThermalReadings,
    pub gpu_vram: GpuVramReadings,
    pub network_rx_mbps: f32,
    pub network_tx_mbps: f32,
    pub mem_usage_pct: u32,
    pub mem_total_gb: u32,
    pub drives: Vec<DriveReading>,
    pub battery: BatteryReadings,
    pub lock_keys: LockKeyStates,
    pub display_refresh_hz: Option<u32>,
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
struct NetworkSampler {
    prev: Option<(std::time::Instant, u64, u64)>,
}

#[cfg(windows)]
impl NetworkSampler {
    fn new() -> Self {
        Self { prev: None }
    }

    fn sample(&mut self) -> NetworkThroughput {
        use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;

        let (rx_bytes, tx_bytes) = read_interface_octets(IfOperStatusUp);
        let now = std::time::Instant::now();
        let Some((prev_time, prev_rx, prev_tx)) = self.prev.replace((now, rx_bytes, tx_bytes))
        else {
            return NetworkThroughput::default();
        };
        let secs = now.duration_since(prev_time).as_secs_f32();
        if secs <= 0.0 {
            return NetworkThroughput::default();
        }
        let rx = rx_bytes.saturating_sub(prev_rx) as f32 * 8.0 / secs / 1_000_000.0;
        let tx = tx_bytes.saturating_sub(prev_tx) as f32 * 8.0 / secs / 1_000_000.0;
        NetworkThroughput {
            rx_mbps: rx,
            tx_mbps: tx,
        }
    }
}

#[cfg(windows)]
fn read_interface_octets(up: windows::Win32::NetworkManagement::Ndis::IF_OPER_STATUS) -> (u64, u64) {
    use windows::Win32::NetworkManagement::IpHelper::{
        FreeMibTable, GetIfTable2, MIB_IF_TABLE2,
    };

    const IF_TYPE_TUNNEL: u32 = 131;

    let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    if unsafe { GetIfTable2(&mut table) }.0 != 0 || table.is_null() {
        return (0, 0);
    }
    let mut rx = 0_u64;
    let mut tx = 0_u64;
    unsafe {
        let count = (*table).NumEntries as usize;
        let rows = std::slice::from_raw_parts((*table).Table.as_ptr(), count);
        for row in rows {
            if row.OperStatus != up
                || row.Type == windows::Win32::NetworkManagement::IpHelper::IF_TYPE_SOFTWARE_LOOPBACK
                || row.Type == IF_TYPE_TUNNEL
            {
                continue;
            }
            rx += row.InOctets;
            tx += row.OutOctets;
        }
        FreeMibTable(table as *const core::ffi::c_void);
    }
    (rx, tx)
}

#[cfg(not(windows))]
struct NetworkSampler;

#[cfg(not(windows))]
impl NetworkSampler {
    fn new() -> Self {
        Self
    }

    fn sample(&mut self) -> NetworkThroughput {
        NetworkThroughput::default()
    }
}

#[cfg(windows)]
fn monitor_system(sender: mpsc::Sender<SystemReadings>) {
    let mut cpu_times = CpuTimesSampler::new();
    let cpu_dll = CpuSpeedDll::load();
    let gpu_dll = NvGpuDll::load();
    let mut nvapi_thermal: Option<NvApiThermal> = None;
    let mut net_sampler = NetworkSampler::new();

    loop {
        let cpu_clock_mhz = cpu_dll.as_ref().and_then(|d| d.read_clock_mhz());
        let cpu_usage_pct = cpu_times.sample_usage_pct();

        let (mut gpu_active, gpu_clock_mhz, gpu_temp_c, gpu_usage_pct) = match &gpu_dll {
            Some(gpu) => gpu.sample(),
            None => (false, None, None, None),
        };

        // Only poll nvapi64.dll when dGPU is awake (or if NVGPU_DLL is unavailable),
        // so we never wake a sleeping Optimus dGPU on battery.
        let (gpu_thermals, gpu_vram) = if gpu_active || gpu_dll.is_none() {
            if nvapi_thermal.is_none() {
                nvapi_thermal = NvApiThermal::load();
            }
            if let Some(nv) = &nvapi_thermal {
                match nv.sample() {
                    Some((t, vram)) => {
                        if gpu_dll.is_none() && t.core_temp_c.is_some() {
                            gpu_active = true;
                        }
                        (t, vram)
                    }
                    None => {
                        nvapi_thermal = None;
                        (GpuThermalReadings::default(), GpuVramReadings::default())
                    }
                }
            } else {
                (GpuThermalReadings::default(), GpuVramReadings::default())
            }
        } else {
            (GpuThermalReadings::default(), GpuVramReadings::default())
        };

        let (mem_usage_pct, mem_total_gb) = read_memory_status();
        let drives = read_drives();
        let battery = read_battery_status();
        let lock_keys = read_lock_keys();
        let display_refresh_hz = read_display_refresh_hz();
        let network = net_sampler.sample();

        let readings = SystemReadings {
            cpu_clock_mhz,
            cpu_usage_pct,
            gpu_active,
            gpu_clock_mhz,
            gpu_temp_c: gpu_temp_c.or_else(|| gpu_thermals.core_temp_c.map(|t| t.round() as u32)),
            gpu_usage_pct,
            gpu_thermals,
            gpu_vram,
            network_rx_mbps: network.rx_mbps,
            network_tx_mbps: network.tx_mbps,
            mem_usage_pct,
            mem_total_gb,
            drives,
            battery,
            lock_keys,
            display_refresh_hz,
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

#[cfg(windows)]
pub fn read_display_refresh_hz() -> Option<u32> {
    use windows::Win32::Graphics::Gdi::{EnumDisplaySettingsW, DEVMODEW, ENUM_CURRENT_SETTINGS};

    let mut dm = DEVMODEW {
        dmSize: std::mem::size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    let ok = unsafe { EnumDisplaySettingsW(None, ENUM_CURRENT_SETTINGS, &mut dm) }.as_bool();
    if ok && dm.dmDisplayFrequency > 1 {
        Some(dm.dmDisplayFrequency)
    } else {
        None
    }
}

#[cfg(not(windows))]
pub fn read_display_refresh_hz() -> Option<u32> {
    None
}

#[cfg(windows)]
pub fn set_display_refresh_hz(target_hz: u32) -> Result<u32, String> {
    use windows::Win32::Graphics::Gdi::{
        ChangeDisplaySettingsW, EnumDisplaySettingsW, CDS_TEST, CDS_UPDATEREGISTRY, DEVMODEW,
        DISP_CHANGE_SUCCESSFUL, DM_DISPLAYFREQUENCY, ENUM_CURRENT_SETTINGS,
    };

    let mut dm = DEVMODEW {
        dmSize: std::mem::size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    if !unsafe { EnumDisplaySettingsW(None, ENUM_CURRENT_SETTINGS, &mut dm) }.as_bool() {
        return Err("EnumDisplaySettingsW failed".to_owned());
    }
    if dm.dmDisplayFrequency == target_hz {
        return Ok(target_hz);
    }

    dm.dmDisplayFrequency = target_hz;
    dm.dmFields = DM_DISPLAYFREQUENCY;

    let test = unsafe { ChangeDisplaySettingsW(Some(&dm), CDS_TEST) };
    if test != DISP_CHANGE_SUCCESSFUL {
        let msg = format!("Mode {target_hz} Hz unsupported (code {})", test.0);
        crate::logger::warn("DISPLAY", &msg);
        return Err(msg);
    }

    let res = unsafe { ChangeDisplaySettingsW(Some(&dm), CDS_UPDATEREGISTRY) };
    if res != DISP_CHANGE_SUCCESSFUL {
        let msg = format!("Failed to apply {target_hz} Hz (code {})", res.0);
        crate::logger::warn("DISPLAY", &msg);
        return Err(msg);
    }

    crate::logger::info(
        "DISPLAY",
        &format!("Refresh rate switched to {target_hz} Hz"),
    );
    Ok(target_hz)
}

#[cfg(not(windows))]
pub fn set_display_refresh_hz(_target_hz: u32) -> Result<u32, String> {
    Err("Changing display refresh rate is only supported on Windows.".to_owned())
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

    for path in crate::hardware::monitors::fan::dll_candidates(file_name) {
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

// -----------------------------------------------------------------------------
// Direct NVAPI (nvapi64.dll) Extended GPU Thermal Sensors
// Reads GPU Core, VRAM Memory Junction, GPU Hot Spot, and GPU Thermal Limit.
// -----------------------------------------------------------------------------

#[cfg(windows)]
struct NvApiThermal {
    module: *mut std::ffi::c_void,
    gpu_handle: *mut std::ffi::c_void,
    sensor_mask: u32,
    get_sensors: unsafe extern "C" fn(*mut std::ffi::c_void, *mut u8) -> i32,
    get_policy_status: Option<unsafe extern "C" fn(*mut std::ffi::c_void, *mut u8) -> i32>,
    get_memory_info: Option<unsafe extern "C" fn(*mut std::ffi::c_void, *mut u8) -> i32>,
    get_current_pstate: Option<unsafe extern "C" fn(*mut std::ffi::c_void, *mut u32) -> i32>,
    unload: Option<unsafe extern "C" fn() -> i32>,
}

#[cfg(windows)]
impl NvApiThermal {
    const ID_INITIALIZE: u32 = 0x0150_E828;
    const ID_UNLOAD: u32 = 0xD22B_DD7E;
    const ID_ENUM_PHYSICAL_GPUS: u32 = 0xE5AC_921F;
    const ID_THERMAL_GET_SENSORS: u32 = 0x65FE_3AAD;
    const ID_THERMAL_POLICIES_GET_STATUS: u32 = 0xE9C4_25A1;
    const ID_MEMORY_GET_INFO: u32 = 0x774AA982;
    const ID_GET_CURRENT_PSTATE: u32 = 0x927D_A4F6; // NvAPI_GPU_GetCurrentPstate

    const SENSORS_V2_SIZE: usize = 168; // version(4) + mask(4) + reserved(32) + temps[32](128)
    const POLICY_STATUS_V2_SIZE: usize = 56; // version(4) + count(4) + entries[4](48)
    const MEMORY_INFO_V2_SIZE: usize = 64; // NV_DISPLAY_DRIVER_MEMORY_INFO_V2

    fn load() -> Option<Self> {
        use std::ffi::c_void;
        use std::os::windows::ffi::OsStrExt;

        #[link(name = "kernel32")]
        extern "system" {
            fn LoadLibraryW(file_name: *const u16) -> *mut c_void;
            fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
            fn FreeLibrary(module: *mut c_void) -> i32;
        }

        let wide: Vec<u16> = std::ffi::OsStr::new("nvapi64.dll")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        unsafe {
            let module = LoadLibraryW(wide.as_ptr());
            if module.is_null() {
                return None;
            }

            let sym_qi = GetProcAddress(module, b"nvapi_QueryInterface\0".as_ptr());
            if sym_qi.is_null() {
                FreeLibrary(module);
                return None;
            }
            let query: unsafe extern "C" fn(u32) -> *mut c_void = std::mem::transmute(sym_qi);

            let p_init = query(Self::ID_INITIALIZE);
            let p_enum = query(Self::ID_ENUM_PHYSICAL_GPUS);
            let p_sens = query(Self::ID_THERMAL_GET_SENSORS);
            let p_pol = query(Self::ID_THERMAL_POLICIES_GET_STATUS);
            let p_mem = query(Self::ID_MEMORY_GET_INFO);
            let p_pstate = query(Self::ID_GET_CURRENT_PSTATE);
            let p_unload = query(Self::ID_UNLOAD);

            if p_init.is_null() || p_enum.is_null() || p_sens.is_null() {
                FreeLibrary(module);
                return None;
            }

            let init: unsafe extern "C" fn() -> i32 = std::mem::transmute(p_init);
            if init() != 0 {
                FreeLibrary(module);
                return None;
            }

            let enum_gpus: unsafe extern "C" fn(*mut *mut c_void, *mut u32) -> i32 =
                std::mem::transmute(p_enum);
            let mut handles = [std::ptr::null_mut::<c_void>(); 64];
            let mut count = 0_u32;
            if enum_gpus(handles.as_mut_ptr(), &mut count) != 0 || count == 0 {
                if !p_unload.is_null() {
                    let unload: unsafe extern "C" fn() -> i32 = std::mem::transmute(p_unload);
                    let _ = unload();
                }
                FreeLibrary(module);
                return None;
            }

            let gpu_handle = handles[0];
            let get_sensors: unsafe extern "C" fn(*mut c_void, *mut u8) -> i32 =
                std::mem::transmute(p_sens);

            // Discover supported sensor bitmask once (RTX 2050 exposes bits 0..=9 -> 0x3FF)
            let mut sensor_mask = 0_u32;
            let version = (2_u32 << 16) | (Self::SENSORS_V2_SIZE as u32);
            for bit in 0..32_u32 {
                let mut buf = [0_u8; Self::SENSORS_V2_SIZE];
                buf[0..4].copy_from_slice(&version.to_le_bytes());
                buf[4..8].copy_from_slice(&(1_u32 << bit).to_le_bytes());
                if get_sensors(gpu_handle, buf.as_mut_ptr()) == 0 {
                    sensor_mask |= 1_u32 << bit;
                }
            }

            if sensor_mask == 0 {
                if !p_unload.is_null() {
                    let unload: unsafe extern "C" fn() -> i32 = std::mem::transmute(p_unload);
                    let _ = unload();
                }
                FreeLibrary(module);
                return None;
            }

            crate::logger::info(
                "NVAPI",
                &format!("Connected nvapi64.dll thermal sensors (mask=0x{sensor_mask:X})"),
            );

            Some(Self {
                module,
                gpu_handle,
                sensor_mask,
                get_sensors,
                get_policy_status: (!p_pol.is_null()).then(|| std::mem::transmute(p_pol)),
                get_memory_info: (!p_mem.is_null()).then(|| std::mem::transmute(p_mem)),
                get_current_pstate: (!p_pstate.is_null()).then(|| std::mem::transmute(p_pstate)),
                unload: (!p_unload.is_null()).then(|| std::mem::transmute(p_unload)),
            })
        }
    }

    /// Current GPU P-state (0 = maximum performance, 8/12 = idle). Read-only.
    fn current_pstate(&self) -> Option<u32> {
        let func = self.get_current_pstate?;
        let mut pstate = 0_u32;
        (unsafe { func(self.gpu_handle, &mut pstate) } == 0).then_some(pstate)
    }

    fn sample(&self) -> Option<(GpuThermalReadings, GpuVramReadings)> {
        let mut buf = [0_u8; Self::SENSORS_V2_SIZE];
        let version = (2_u32 << 16) | (Self::SENSORS_V2_SIZE as u32);
        buf[0..4].copy_from_slice(&version.to_le_bytes());
        buf[4..8].copy_from_slice(&self.sensor_mask.to_le_bytes());

        let rc = unsafe { (self.get_sensors)(self.gpu_handle, buf.as_mut_ptr()) };
        if rc != 0 {
            return None;
        }

        // Temps start at byte offset 40 (after version[4] + mask[4] + reserved[32]).
        // Fixed-point Q24.8 signed integers (degrees C = raw / 256.0).
        let read_temp = |idx: usize| -> Option<f32> {
            let off = 40 + idx * 4;
            let raw = i32::from_le_bytes(buf[off..off + 4].try_into().ok()?);
            if raw == 0 {
                return None;
            }
            let c = raw as f32 / 256.0;
            (c > 0.0 && c < 130.0).then_some(c)
        };

        let core_temp_c = read_temp(0);
        let hot_spot_c = read_temp(1);
        let memory_junction_c = read_temp(9);

        let thermal_limit_c = self.get_policy_status.and_then(|get_pol| {
            let mut pb = [0_u8; Self::POLICY_STATUS_V2_SIZE];
            let pver = (2_u32 << 16) | (Self::POLICY_STATUS_V2_SIZE as u32);
            pb[0..4].copy_from_slice(&pver.to_le_bytes());
            if unsafe { get_pol(self.gpu_handle, pb.as_mut_ptr()) } == 0 {
                let count = u32::from_le_bytes(pb[4..8].try_into().ok()?);
                if count > 0 {
                    let raw = i32::from_le_bytes(pb[12..16].try_into().ok()?);
                    let c = raw as f32 / 256.0;
                    return (c > 40.0 && c < 130.0).then_some(c);
                }
            }
            None
        });

        let gpu_vram = self.sample_vram();

        Some((
            GpuThermalReadings {
                core_temp_c,
                memory_junction_c,
                hot_spot_c,
                thermal_limit_c,
            },
            gpu_vram,
        ))
    }

    fn sample_vram(&self) -> GpuVramReadings {
        let Some(get_mem) = self.get_memory_info else {
            return GpuVramReadings::default();
        };

        // NV_DISPLAY_DRIVER_MEMORY_INFO_V2 (64 bytes):
        // u32 version; u32 dedicatedVideoMemory; u32 availableDedicatedVideoMemory;
        // u32 systemVideoMemory; u32 sharedSystemMemory; u32 curAvailableDedicatedVideoMemory;
        // u32 dedicatedVideoMemoryEvictionsSize; u32 dedicatedVideoMemoryEvictionCount;
        // u32 dedicatedVideoMemoryPromotionsSize; u32 dedicatedVideoMemoryPromotionCount;
        let mut mbuf = [0_u8; Self::MEMORY_INFO_V2_SIZE];
        let mver = (2_u32 << 16) | (Self::MEMORY_INFO_V2_SIZE as u32);
        mbuf[0..4].copy_from_slice(&mver.to_le_bytes());

        let rc = unsafe { get_mem(self.gpu_handle, mbuf.as_mut_ptr()) };
        if rc != 0 {
            return GpuVramReadings::default();
        }

        let total_kb = u32::from_le_bytes(mbuf[4..8].try_into().unwrap_or([0; 4]));
        let cur_avail_kb = u32::from_le_bytes(mbuf[20..24].try_into().unwrap_or([0; 4]));
        if total_kb == 0 {
            return GpuVramReadings::default();
        }

        let used_kb = total_kb.saturating_sub(cur_avail_kb);
        Some(GpuVramReadings {
            used_mb: Some((used_kb as f64 / 1024.0).round() as u32),
            total_mb: Some((total_kb as f64 / 1024.0).round() as u32),
        })
        .unwrap_or_default()
    }
}

#[cfg(windows)]
impl Drop for NvApiThermal {
    fn drop(&mut self) {
        #[link(name = "kernel32")]
        extern "system" {
            fn FreeLibrary(module: *mut std::ffi::c_void) -> i32;
        }
        if let Some(unload) = self.unload {
            unsafe {
                let _ = unload();
            }
        }
        if !self.module.is_null() {
            unsafe {
                FreeLibrary(self.module);
            }
        }
    }
}

/// Current dGPU P-state through NVAPI (`NvAPI_GPU_GetCurrentPstate`), or
/// `None` when nvapi64 or the GPU is unavailable. Read-only: reports whether
/// Optimus has parked the dGPU without waking it.
#[cfg(windows)]
pub fn read_gpu_pstate() -> Option<u32> {
    NvApiThermal::load().and_then(|nv| nv.current_pstate())
}

#[cfg(not(windows))]
pub fn read_gpu_pstate() -> Option<u32> {
    None
}
