use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::hardware::DCHU_LOCK;

const LOAD_WITH_ALTERED_SEARCH_PATH: u32 = 0x0000_0008;

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryExW(file_name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

type FnGetDchuBuffer = unsafe extern "system" fn(i32, *mut u8) -> i32;
type FnGetDchuInt = unsafe extern "system" fn(i32, *mut i32) -> i32;
type FnSetDchuData = unsafe extern "system" fn(i32, *const u8, i32) -> i32;
type FnSetDchuDataEx = unsafe extern "system" fn(i32, *const u8, i32, *mut u8) -> i32;
type FnReadAppSettings = unsafe extern "system" fn(i32, i32, i32, *mut u8) -> i32;
type FnWriteAppSettings = unsafe extern "system" fn(i32, i32, i32, *const u8) -> i32;

type FnPowerlifeGuid = unsafe extern "system" fn(*mut u8) -> i32;
type FnPowerlifeExists = unsafe extern "system" fn() -> i32;
type FnSetAirplaneMode = unsafe extern "system" fn(i32) -> i32;

/// Serialized access to the OEM Insyde DCHU / powerlife surface.
///
/// Every call is routed through [`DCHU_LOCK`] so concurrent fan polling,
/// RGB writes and configuration writes never re-enter the OEM DLL.
pub struct OemBridge {
    dchu: *mut c_void,
    powerlife: *mut c_void,
    airplane: *mut c_void,
    get_buffer: Option<FnGetDchuBuffer>,
    get_int: Option<FnGetDchuInt>,
    set_data: Option<FnSetDchuData>,
    set_data_ex: Option<FnSetDchuDataEx>,
    read_settings: Option<FnReadAppSettings>,
    write_settings: Option<FnWriteAppSettings>,
    power_guid_get: Option<FnPowerlifeGuid>,
    power_guid_set: Option<FnPowerlifeGuid>,
    flexicharger_exists: Option<FnPowerlifeExists>,
    set_airplane: Option<FnSetAirplaneMode>,
}

unsafe impl Send for OemBridge {}
unsafe impl Sync for OemBridge {}

static BRIDGE_READY: AtomicBool = AtomicBool::new(false);

impl OemBridge {
    pub fn load() -> Option<Self> {
        let dchu = load_module("InsydeDCHU.dll");
        let powerlife = load_module("powerlife.dll");
        let airplane = load_module("InsydeAirplanemodehid.dll");

        if dchu.is_null() && powerlife.is_null() && airplane.is_null() {
            return None;
        }

        let mut bridge = Self {
            dchu,
            powerlife,
            airplane,
            get_buffer: None,
            get_int: None,
            set_data: None,
            set_data_ex: None,
            read_settings: None,
            write_settings: None,
            power_guid_get: None,
            power_guid_set: None,
            flexicharger_exists: None,
            set_airplane: None,
        };

        if !dchu.is_null() {
            bridge.get_buffer = symbol(dchu, b"GetDCHU_Data_Buffer\0");
            bridge.get_int = symbol(dchu, b"GetDCHU_Data_Integer\0");
            bridge.set_data = symbol(dchu, b"SetDCHU_Data\0");
            bridge.set_data_ex = symbol(dchu, b"SetDCHU_DataEx\0");
            bridge.read_settings = symbol(dchu, b"ReadAppSettings\0");
            bridge.write_settings = symbol(dchu, b"WriteAppSettings\0");
        }

        if !powerlife.is_null() {
            // CC40 imports powerlife by ordinal: #43 GetActivePowerPlanGUID,
            // #44 SetActivePowerPlanGUID, #57 BatteryUtilityModeExist.
            bridge.power_guid_get = ordinal(powerlife, 43);
            bridge.power_guid_set = ordinal(powerlife, 44);
            bridge.flexicharger_exists = ordinal(powerlife, 57);
        }

        if !airplane.is_null() {
            bridge.set_airplane = symbol(airplane, b"SetAirplaneMode\0");
        }

        let ready = bridge.get_buffer.is_some() || bridge.power_guid_get.is_some();
        BRIDGE_READY.store(ready, Ordering::Relaxed);
        crate::logger::info(
            "OEM",
            &format!(
                "OemBridge loaded (dchu={}, powerlife={}, airplane={}, ready={ready})",
                !bridge.dchu.is_null(),
                !bridge.powerlife.is_null(),
                !bridge.airplane.is_null()
            ),
        );
        Some(bridge)
    }

    /// Raw EC/ACPI command write through `SetDCHU_Data`.
    pub fn set_command(&self, cmd: i32, payload: &[u8]) -> Option<i32> {
        let func = self.set_data?;
        let _guard = DCHU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        Some(unsafe { func(cmd, payload.as_ptr(), payload.len() as i32) })
    }

    /// Raw EC/ACPI command write with a returned buffer through `SetDCHU_DataEx`.
    #[allow(dead_code)]
    pub fn set_command_ex(&self, cmd: i32, payload: &[u8], out_len: usize) -> Option<Vec<u8>> {
        let func = self.set_data_ex?;
        let mut out = vec![0_u8; out_len];
        let _guard = DCHU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let rc = unsafe { func(cmd, payload.as_ptr(), payload.len() as i32, out.as_mut_ptr()) };
        (rc >= 0).then_some(out)
    }

    #[allow(dead_code)]
    pub fn read_buffer(&self, cmd: i32, len: usize) -> Option<Vec<u8>> {
        let func = self.get_buffer?;
        let mut buf = vec![0_u8; len];
        let _guard = DCHU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let rc = unsafe { func(cmd, buf.as_mut_ptr()) };
        (rc == cmd).then_some(buf)
    }

    #[allow(dead_code)]
    pub fn read_integer(&self, cmd: i32) -> Option<i32> {
        let func = self.get_int?;
        let mut value = 0_i32;
        let _guard = DCHU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let rc = unsafe { func(cmd, &mut value) };
        (rc >= 0).then_some(value)
    }

    /// Persisted DCHU application settings (page/offset/len), used by CC40 to
    /// remember power mode, switch flags and keyboard state across reboots.
    pub fn read_settings(&self, page: i32, offset: i32, len: usize) -> Option<Vec<u8>> {
        let func = self.read_settings?;
        let mut buf = vec![0_u8; len];
        let _guard = DCHU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let rc = unsafe { func(page, offset, len as i32, buf.as_mut_ptr()) };
        (rc >= 0).then_some(buf)
    }

    /// Write persisted settings and verify them by reading the value back.
    ///
    /// `WriteAppSettings` returns the stack-cookie check result (always 0), so
    /// its status proves nothing; and the DLL silently skips the IOCTL when
    /// `page*256 + offset + len` exceeds the 4096-byte settings space.
    pub fn write_settings(&self, page: i32, offset: i32, data: &[u8]) -> bool {
        let Some(func) = self.write_settings else {
            return false;
        };
        const SETTINGS_SPACE: i32 = 0x1000;
        let end = (page << 8) + offset + data.len() as i32;
        if page < 0 || offset < 0 || end > SETTINGS_SPACE {
            crate::logger::warn(
                "DCHU",
                &format!(
                    "Refusing to write AppSettings beyond the {SETTINGS_SPACE}-byte space (page {page}, offset {offset}, len {}, end {end})",
                    data.len()
                ),
            );
            return false;
        }
        {
            let _guard = DCHU_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let _ = unsafe { func(page, offset, data.len() as i32, data.as_ptr()) };
        }
        let verified = self
            .read_settings(page, offset, data.len())
            .map(|stored| stored == data)
            .unwrap_or(false);
        if !verified {
            crate::logger::warn(
                "DCHU",
                &format!("AppSettings write not verified at page {page}, offset {offset}"),
            );
        }
        verified
    }

    /// Active Windows power scheme GUID (powerlife `#43`).
    #[allow(dead_code)]
    pub fn active_power_plan_guid(&self) -> Option<[u8; 16]> {
        let func = self.power_guid_get?;
        let mut guid = [0_u8; 16];
        let rc = unsafe { func(guid.as_mut_ptr()) };
        (rc >= 0).then_some(guid)
    }

    /// Switch the active Windows power scheme (powerlife `#44`).
    pub fn set_active_power_plan_guid(&self, guid: &[u8; 16]) -> bool {
        let Some(func) = self.power_guid_set else {
            return false;
        };
        unsafe { func(guid.as_ptr() as *mut u8) >= 0 }
    }

    /// FlexiCharger capability gate (powerlife `#57`).
    pub fn flexicharger_supported(&self) -> bool {
        self.flexicharger_exists
            .map(|func| unsafe { func() != 0 })
            .unwrap_or(false)
    }

    pub fn set_airplane_mode(&self, enabled: bool) -> bool {
        let Some(func) = self.set_airplane else {
            return false;
        };
        unsafe { func(i32::from(enabled)) != 0 }
    }
}

impl Drop for OemBridge {
    fn drop(&mut self) {
        BRIDGE_READY.store(false, Ordering::Relaxed);
        for module in [self.dchu, self.powerlife, self.airplane] {
            if !module.is_null() {
                unsafe {
                    FreeLibrary(module);
                }
            }
        }
    }
}

#[allow(dead_code)]
pub fn bridge_ready() -> bool {
    BRIDGE_READY.load(Ordering::Relaxed)
}

fn load_module(file_name: &str) -> *mut c_void {
    for path in crate::hardware::monitors::fan::dll_candidates(file_name) {
        if !Path::new(&path).is_file() {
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
        if !module.is_null() {
            return module;
        }
    }
    std::ptr::null_mut()
}

fn symbol<T>(module: *mut c_void, name: &[u8]) -> Option<T> {
    let addr = unsafe { GetProcAddress(module, name.as_ptr()) };
    if addr.is_null() {
        None
    } else {
        Some(unsafe { std::mem::transmute_copy(&addr) })
    }
}

fn ordinal<T>(module: *mut c_void, ordinal: u16) -> Option<T> {
    let addr = unsafe { GetProcAddress(module, ordinal as usize as *const u8) };
    if addr.is_null() {
        None
    } else {
        Some(unsafe { std::mem::transmute_copy(&addr) })
    }
}
