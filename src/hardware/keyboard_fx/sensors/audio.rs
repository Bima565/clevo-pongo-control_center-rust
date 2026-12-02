use windows::core::Result;
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{eMultimedia, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
    COINIT_MULTITHREADED,
};

pub struct AudioSensor {
    com_initialized: bool,
    enumerator: Option<IMMDeviceEnumerator>,
    meter: Option<IAudioMeterInformation>,
    current_device_id: Option<String>,
    check_counter: u32,
}

unsafe impl Send for AudioSensor {}

impl AudioSensor {
    pub fn new() -> Self {
        Self {
            com_initialized: false,
            enumerator: None,
            meter: None,
            current_device_id: None,
            check_counter: 0,
        }
    }

    fn ensure_com(&mut self) {
        if !self.com_initialized {
            let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            self.com_initialized = hr.is_ok();
        }
    }

    fn refresh_endpoint(&mut self) -> Result<()> {
        self.ensure_com();

        unsafe {
            if self.enumerator.is_none() {
                let enumerator: IMMDeviceEnumerator =
                    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
                self.enumerator = Some(enumerator);
            }

            let enumerator = self.enumerator.as_ref().unwrap();
            let device = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia)?;

            let id_pwstr = device.GetId()?;
            let device_id = id_pwstr.to_string().unwrap_or_default();
            CoTaskMemFree(Some(id_pwstr.0 as *const _));

            let device_changed = self.current_device_id.as_deref() != Some(device_id.as_str());
            if device_changed || self.meter.is_none() {
                let meter: IAudioMeterInformation = device.Activate(CLSCTX_ALL, None)?;
                self.meter = Some(meter);
                self.current_device_id = Some(device_id);
            }

            Ok(())
        }
    }

    pub fn get_peak_level(&mut self) -> f32 {
        // Check default audio endpoint periodically (~every 300ms at 75ms/frame)
        // so plugging in or switching to a headset/speaker is picked up automatically.
        let should_check = self.meter.is_none() || self.check_counter % 4 == 0;
        self.check_counter = self.check_counter.wrapping_add(1);

        if should_check && self.refresh_endpoint().is_err() {
            self.meter = None;
            self.current_device_id = None;
            return 0.0;
        }

        if let Some(ref meter) = self.meter {
            unsafe {
                if let Ok(peak) = meter.GetPeakValue() {
                    return peak.clamp(0.0, 1.0);
                }
            }
        }

        // Endpoint became invalid mid-cycle; reset and retry next frame.
        self.meter = None;
        self.current_device_id = None;
        let _ = self.refresh_endpoint();
        0.0
    }
}

impl Drop for AudioSensor {
    fn drop(&mut self) {
        self.meter = None;
        self.enumerator = None;
        if self.com_initialized {
            unsafe {
                CoUninitialize();
            }
        }
    }
}
