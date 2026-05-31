use crate::types::{DeviceConfig, DeviceStatus, SDRDevice, SpectrumResult};
use parking_lot::Mutex;
use std::sync::Arc;

pub struct DeviceState {
    pub status: Mutex<DeviceStatus>,
    pub current_config: Mutex<Option<DeviceConfig>>,
}

impl Default for DeviceState {
    fn default() -> Self {
        DeviceState {
            status: Mutex::new(DeviceStatus::default()),
            current_config: Mutex::new(None),
        }
    }
}

#[tauri::command]
pub fn list_devices(_state: tauri::State<'_, Arc<DeviceState>>) -> SpectrumResult<Vec<SDRDevice>> {
    log::debug!("Listing SDR devices");

    #[cfg(feature = "soapysdr")]
    {
        match list_soapysdr_devices() {
            Ok(devices) => return Ok(devices),
            Err(e) => log::warn!("SoapySDR device enumeration failed: {}, using mock devices", e),
        }
    }

    Ok(mock_devices())
}

#[cfg(feature = "soapysdr")]
fn list_soapysdr_devices() -> SpectrumResult<Vec<SDRDevice>> {
    use soapysdr::Device;

    let devices = Device::enumerate()
        .map_err(|e| format!("Failed to enumerate SoapySDR devices: {}", e))?;

    let mut result = Vec::new();
    for (i, dev) in devices.iter().enumerate() {
        let id = dev
            .get("serial")
            .unwrap_or_else(|| format!("device_{}", i));
        let name = dev
            .get("label")
            .unwrap_or_else(|| format!("SDR Device {}", i));
        let driver = dev.get("driver").unwrap_or_else(|| "unknown".to_string());

        result.push(SDRDevice {
            id,
            name,
            driver,
            min_freq: 0.0,
            max_freq: 6_000_000_000.0,
            min_sample_rate: 1_000_000.0,
            max_sample_rate: 20_000_000.0,
            gain_min: 0.0,
            gain_max: 70.0,
        });
    }

    Ok(result)
}

fn mock_devices() -> Vec<SDRDevice> {
    vec![
        SDRDevice {
            id: "rtl_sdr_0".to_string(),
            name: "RTL-SDR Dongle".to_string(),
            driver: "rtlsdr".to_string(),
            min_freq: 24_000_000.0,
            max_freq: 1_766_000_000.0,
            min_sample_rate: 225_000.0,
            max_sample_rate: 3_200_000.0,
            gain_min: 0.0,
            gain_max: 49.6,
        },
        SDRDevice {
            id: "hackrf_one_0".to_string(),
            name: "HackRF One".to_string(),
            driver: "hackrf".to_string(),
            min_freq: 1_000_000.0,
            max_freq: 6_000_000_000.0,
            min_sample_rate: 2_000_000.0,
            max_sample_rate: 20_000_000.0,
            gain_min: 0.0,
            gain_max: 40.0,
        },
        SDRDevice {
            id: "blade_rf_0".to_string(),
            name: "BladeRF x40".to_string(),
            driver: "bladerf".to_string(),
            min_freq: 70_000_000.0,
            max_freq: 3_800_000_000.0,
            min_sample_rate: 80_000.0,
            max_sample_rate: 40_000_000.0,
            gain_min: -20.0,
            gain_max: 60.0,
        },
    ]
}

#[tauri::command]
pub fn open_device(
    config: DeviceConfig,
    state: tauri::State<'_, Arc<DeviceState>>,
) -> SpectrumResult<bool> {
    log::info!("Opening device: {}", config.device_id);

    let mut status = state.status.lock();
    let mut current_config = state.current_config.lock();

    status.is_open = true;
    status.frequency = config.frequency;
    status.sample_rate = config.sample_rate;
    status.gain = config.gain;
    *current_config = Some(config.clone());

    log::info!(
        "Device opened successfully: freq={}, rate={}, gain={}",
        config.frequency,
        config.sample_rate,
        config.gain
    );

    Ok(true)
}

#[tauri::command]
pub fn close_device(state: tauri::State<'_, Arc<DeviceState>>) -> SpectrumResult<bool> {
    log::info!("Closing device");

    let mut status = state.status.lock();
    let mut current_config = state.current_config.lock();

    status.is_open = false;
    status.is_streaming = false;
    status.frequency = 0.0;
    status.sample_rate = 0.0;
    status.gain = 0.0;
    *current_config = None;

    log::info!("Device closed successfully");

    Ok(true)
}

#[tauri::command]
pub fn get_device_status(
    state: tauri::State<'_, Arc<DeviceState>>,
) -> SpectrumResult<DeviceStatus> {
    let status = state.status.lock();
    Ok(status.clone())
}

#[tauri::command]
pub fn set_frequency(
    freq: f64,
    state: tauri::State<'_, Arc<DeviceState>>,
) -> SpectrumResult<bool> {
    log::debug!("Setting frequency to: {}", freq);

    let mut status = state.status.lock();
    if !status.is_open {
        return Err("Device is not open".to_string());
    }

    status.frequency = freq;

    if let Some(config) = state.current_config.lock().as_mut() {
        config.frequency = freq;
    }

    log::debug!("Frequency set to: {}", freq);
    Ok(true)
}

#[tauri::command]
pub fn set_sample_rate(
    rate: f64,
    state: tauri::State<'_, Arc<DeviceState>>,
) -> SpectrumResult<bool> {
    log::debug!("Setting sample rate to: {}", rate);

    let mut status = state.status.lock();
    if !status.is_open {
        return Err("Device is not open".to_string());
    }

    status.sample_rate = rate;

    if let Some(config) = state.current_config.lock().as_mut() {
        config.sample_rate = rate;
    }

    log::debug!("Sample rate set to: {}", rate);
    Ok(true)
}

#[tauri::command]
pub fn set_gain(
    gain: f64,
    state: tauri::State<'_, Arc<DeviceState>>,
) -> SpectrumResult<bool> {
    log::debug!("Setting gain to: {}", gain);

    let mut status = state.status.lock();
    if !status.is_open {
        return Err("Device is not open".to_string());
    }

    status.gain = gain;

    if let Some(config) = state.current_config.lock().as_mut() {
        config.gain = gain;
    }

    log::debug!("Gain set to: {}", gain);
    Ok(true)
}

#[tauri::command]
pub fn start_stream(state: tauri::State<'_, Arc<DeviceState>>) -> SpectrumResult<bool> {
    log::info!("Starting stream");

    let mut status = state.status.lock();
    if !status.is_open {
        return Err("Device is not open".to_string());
    }

    status.is_streaming = true;
    log::info!("Stream started successfully");
    Ok(true)
}

#[tauri::command]
pub fn stop_stream(state: tauri::State<'_, Arc<DeviceState>>) -> SpectrumResult<bool> {
    log::info!("Stopping stream");

    let mut status = state.status.lock();
    status.is_streaming = false;
    log::info!("Stream stopped successfully");
    Ok(true)
}
