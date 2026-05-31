use super::device::{DeviceError, DeviceInfo, MockDevice, SDRDevice, Result};
use crossbeam::channel::{bounded, Receiver, Sender};
use num_complex::Complex32;
use parking_lot::{Mutex, RwLock};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};

#[derive(Debug, Clone)]
pub struct StreamConfig {
    pub buffer_size: usize,
    pub num_buffers: usize,
    pub sample_rate: u32,
    pub frequency: u64,
    pub gain: f32,
    pub bandwidth: u32,
}

impl Default for StreamConfig {
    fn default() -> Self {
        Self {
            buffer_size: 1024 * 32,
            num_buffers: 16,
            sample_rate: 2_400_000,
            frequency: 100_000_000,
            gain: 40.0,
            bandwidth: 2_000_000,
        }
    }
}

pub enum StreamMessage {
    Data(Vec<Complex32>),
    Error(DeviceError),
    Started,
    Stopped,
}

pub struct DeviceHandle {
    id: String,
    device: Arc<Mutex<Box<dyn SDRDevice>>>,
    info: DeviceInfo,
    streaming: Arc<AtomicBool>,
    stream_thread: Option<JoinHandle<()>>,
    sample_sender: Option<Sender<StreamMessage>>,
    sample_receiver: Option<Receiver<StreamMessage>>,
}

impl DeviceHandle {
    pub fn new(id: String, device: Box<dyn SDRDevice>) -> Self {
        let info = device.get_info();
        Self {
            id,
            device: Arc::new(Mutex::new(device)),
            info,
            streaming: Arc::new(AtomicBool::new(false)),
            stream_thread: None,
            sample_sender: None,
            sample_receiver: None,
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn info(&self) -> &DeviceInfo {
        &self.info
    }

    pub fn is_open(&self) -> bool {
        self.device.lock().is_open()
    }

    pub fn open(&self) -> Result<()> {
        self.device.lock().open()
    }

    pub fn close(&mut self) -> Result<()> {
        self.stop_stream();
        self.device.lock().close()
    }

    pub fn set_frequency(&self, freq_hz: u64) -> Result<u64> {
        self.device.lock().set_frequency(freq_hz)
    }

    pub fn get_frequency(&self) -> Result<u64> {
        self.device.lock().get_frequency()
    }

    pub fn set_sample_rate(&self, rate_hz: u32) -> Result<u32> {
        self.device.lock().set_sample_rate(rate_hz)
    }

    pub fn get_sample_rate(&self) -> Result<u32> {
        self.device.lock().get_sample_rate()
    }

    pub fn set_gain(&self, gain_db: f32) -> Result<f32> {
        self.device.lock().set_gain(gain_db)
    }

    pub fn get_gain(&self) -> Result<f32> {
        self.device.lock().get_gain()
    }

    pub fn set_bandwidth(&self, bandwidth_hz: u32) -> Result<u32> {
        self.device.lock().set_bandwidth(bandwidth_hz)
    }

    pub fn get_bandwidth(&self) -> Result<u32> {
        self.device.lock().get_bandwidth()
    }

    pub fn read_samples(&self, buffer: &mut [Complex32]) -> Result<usize> {
        self.device.lock().read_samples(buffer)
    }

    pub fn start_stream(&mut self, config: StreamConfig) -> Result<Receiver<StreamMessage>> {
        if self.streaming.load(Ordering::SeqCst) {
            return Err(DeviceError::InvalidParameter(
                "Stream already running".to_string(),
            ));
        }

        if !self.is_open() {
            self.open()?;
        }

        {
            let mut dev = self.device.lock();
            dev.set_sample_rate(config.sample_rate)?;
            dev.set_frequency(config.frequency)?;
            dev.set_gain(config.gain)?;
            dev.set_bandwidth(config.bandwidth)?;
        }

        let (tx, rx) = bounded::<StreamMessage>(config.num_buffers);
        self.sample_sender = Some(tx.clone());
        self.sample_receiver = Some(rx.clone());

        let device = self.device.clone();
        let streaming = self.streaming.clone();
        streaming.store(true, Ordering::SeqCst);

        let handle = thread::Builder::new()
            .name(format!("sdr-stream-{}", self.id))
            .spawn(move || {
                let mut buffer = vec![Complex32::new(0.0, 0.0); config.buffer_size];

                if tx.send(StreamMessage::Started).is_err() {
                    return;
                }

                while streaming.load(Ordering::SeqCst) {
                    let mut dev = device.lock();
                    match dev.read_samples(&mut buffer) {
                        Ok(_) => {
                            if tx.send(StreamMessage::Data(buffer.clone())).is_err() {
                                break;
                            }
                        }
                        Err(e) => {
                            let _ = tx.send(StreamMessage::Error(e));
                            break;
                        }
                    }
                }

                let _ = tx.send(StreamMessage::Stopped);
            })
            .map_err(|e| DeviceError::OpenFailed(format!("Failed to spawn stream thread: {}", e)))?;

        self.stream_thread = Some(handle);
        Ok(rx)
    }

    pub fn stop_stream(&mut self) {
        if self.streaming.load(Ordering::SeqCst) {
            self.streaming.store(false, Ordering::SeqCst);
            if let Some(handle) = self.stream_thread.take() {
                let _ = handle.join();
            }
            self.sample_sender = None;
            self.sample_receiver = None;
        }
    }

    pub fn is_streaming(&self) -> bool {
        self.streaming.load(Ordering::SeqCst)
    }

    pub fn receiver(&self) -> Option<&Receiver<StreamMessage>> {
        self.sample_receiver.as_ref()
    }
}

impl Drop for DeviceHandle {
    fn drop(&mut self) {
        self.stop_stream();
        let _ = self.close();
    }
}

pub struct DeviceManager {
    devices: RwLock<HashMap<String, DeviceHandle>>,
}

impl DeviceManager {
    pub fn new() -> Self {
        Self {
            devices: RwLock::new(HashMap::new()),
        }
    }

    pub fn enumerate_devices(&self) -> Vec<DeviceInfo> {
        let mut infos = Vec::new();

        infos.push(MockDevice::new().get_info());

        #[cfg(feature = "soapysdr")]
        {
            if let Ok(drivers) = soapysdr::enumerate(()) {
                for driver in drivers {
                    if let Ok(dev) = soapysdr::Device::new(driver.clone()) {
                        if let Ok(info) = device_info_from_soapysdr(&dev, &driver) {
                            infos.push(info);
                        }
                    }
                }
            }
        }

        infos
    }

    pub fn register_device(&self, id: String, device: Box<dyn SDRDevice>) -> Result<String> {
        let mut devices = self.devices.write();
        if devices.contains_key(&id) {
            return Err(DeviceError::OpenFailed(format!(
                "Device with id '{}' already exists",
                id
            )));
        }
        let _ = device.get_info();
        let handle = DeviceHandle::new(id.clone(), device);
        devices.insert(id.clone(), handle);
        Ok(id)
    }

    pub fn register_mock(&self) -> Result<String> {
        self.register_device("mock-001".to_string(), Box::new(MockDevice::new()))
    }

    pub fn open_device(&self, id: &str) -> Result<()> {
        let devices = self.devices.read();
        let handle = devices
            .get(id)
            .ok_or_else(|| DeviceError::OpenFailed(format!("Device '{}' not found", id)))?;
        handle.open()
    }

    pub fn close_device(&self, id: &str) -> Result<()> {
        let mut devices = self.devices.write();
        let handle = devices
            .get_mut(id)
            .ok_or_else(|| DeviceError::CloseFailed(format!("Device '{}' not found", id)))?;
        (*handle).close()
    }

    pub fn get_device(&self, id: &str) -> Option<parking_lot::MappedRwLockReadGuard<'_, DeviceHandle>> {
        let devices = self.devices.read();
        if devices.contains_key(id) {
            Some(parking_lot::RwLockReadGuard::map(devices, |d| d.get(id).unwrap()))
        } else {
            None
        }
    }

    pub fn get_device_mut(&self, id: &str) -> Option<parking_lot::MappedRwLockWriteGuard<'_, DeviceHandle>> {
        let devices = self.devices.write();
        if devices.contains_key(id) {
            Some(parking_lot::RwLockWriteGuard::map(devices, |d| d.get_mut(id).unwrap()))
        } else {
            None
        }
    }

    pub fn list_devices(&self) -> Vec<String> {
        self.devices.read().keys().cloned().collect()
    }

    pub fn remove_device(&self, id: &str) -> Option<DeviceHandle> {
        let mut devices = self.devices.write();
        devices.remove(id)
    }

    pub fn start_stream(&self, id: &str, config: StreamConfig) -> Result<Receiver<StreamMessage>> {
        let mut devices = self.devices.write();
        let handle = devices
            .get_mut(id)
            .ok_or_else(|| DeviceError::OpenFailed(format!("Device '{}' not found", id)))?;
        handle.start_stream(config)
    }

    pub fn stop_stream(&self, id: &str) -> Result<()> {
        let mut devices = self.devices.write();
        let handle = devices
            .get_mut(id)
            .ok_or_else(|| DeviceError::InvalidParameter(format!("Device '{}' not found", id)))?;
        handle.stop_stream();
        Ok(())
    }

    pub fn is_streaming(&self, id: &str) -> bool {
        self.devices
            .read()
            .get(id)
            .map(|h| h.is_streaming())
            .unwrap_or(false)
    }

    pub fn set_frequency(&self, id: &str, freq_hz: u64) -> Result<u64> {
        let devices = self.devices.read();
        let handle = devices
            .get(id)
            .ok_or_else(|| DeviceError::InvalidParameter(format!("Device '{}' not found", id)))?;
        handle.set_frequency(freq_hz)
    }

    pub fn set_sample_rate(&self, id: &str, rate_hz: u32) -> Result<u32> {
        let devices = self.devices.read();
        let handle = devices
            .get(id)
            .ok_or_else(|| DeviceError::InvalidParameter(format!("Device '{}' not found", id)))?;
        handle.set_sample_rate(rate_hz)
    }

    pub fn set_gain(&self, id: &str, gain_db: f32) -> Result<f32> {
        let devices = self.devices.read();
        let handle = devices
            .get(id)
            .ok_or_else(|| DeviceError::InvalidParameter(format!("Device '{}' not found", id)))?;
        handle.set_gain(gain_db)
    }
}

impl Default for DeviceManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "soapysdr")]
fn device_info_from_soapysdr(dev: &soapysdr::Device, driver: &str) -> Result<DeviceInfo> {
    use soapysdr::Direction::Rx;

    let id = dev
        .get_property("serial")
        .unwrap_or_else(|_| format!("soapysdr-{}", rand::random::<u64>()));

    let name = dev
        .get_property("label")
        .unwrap_or_else(|_| "SoapySDR Device".to_string());

    let hardware = dev
        .get_property("hardware")
        .unwrap_or_else(|_| "Unknown".to_string());

    let serial = dev.get_property("serial").ok();

    let channels = dev.num_channels(Rx).unwrap_or(1);
    let min_freq = dev
        .get_frequency_range(Rx, 0)
        .ok()
        .and_then(|r| r.first().map(|r| r.start as u64))
        .unwrap_or(1_000_000);

    let max_freq = dev
        .get_frequency_range(Rx, 0)
        .ok()
        .and_then(|r| r.first().map(|r| r.end as u64))
        .unwrap_or(6_000_000_000);

    let min_sample_rate = dev
        .get_sample_rate_range(Rx, 0)
        .ok()
        .and_then(|r| r.first().map(|r| r.start as u32))
        .unwrap_or(8_000);

    let max_sample_rate = dev
        .get_sample_rate_range(Rx, 0)
        .ok()
        .and_then(|r| r.first().map(|r| r.end as u32))
        .unwrap_or(50_000_000);

    let (min_gain, max_gain) = dev
        .list_gains(Rx, 0)
        .ok()
        .and_then(|gains| {
            gains.first().and_then(|gain| {
                dev.get_gain_range(Rx, 0, gain)
                    .ok()
                    .and_then(|r| r.first().map(|r| (r.start as f32, r.end as f32)))
            })
        })
        .unwrap_or((0.0, 73.0));

    Ok(DeviceInfo {
        id,
        name,
        driver: driver.to_string(),
        hardware,
        serial,
        min_freq,
        max_freq,
        min_sample_rate,
        max_sample_rate,
        min_gain,
        max_gain,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_manager_new() {
        let manager = DeviceManager::new();
        assert!(manager.list_devices().is_empty());
    }

    #[test]
    fn test_enumerate_devices() {
        let manager = DeviceManager::new();
        let devices = manager.enumerate_devices();
        assert!(!devices.is_empty());
        assert_eq!(devices[0].id, "mock-001");
    }

    #[test]
    fn test_register_mock() {
        let manager = DeviceManager::new();
        let id = manager.register_mock().unwrap();
        assert_eq!(id, "mock-001");
        assert_eq!(manager.list_devices().len(), 1);
    }

    #[test]
    fn test_open_close_device() {
        let manager = DeviceManager::new();
        manager.register_mock().unwrap();
        assert!(manager.open_device("mock-001").is_ok());
        assert!(manager.close_device("mock-001").is_ok());
    }

    #[test]
    fn test_set_frequency() {
        let manager = DeviceManager::new();
        manager.register_mock().unwrap();
        manager.open_device("mock-001").unwrap();
        assert_eq!(manager.set_frequency("mock-001", 100_000_000).unwrap(), 100_000_000);
    }

    #[test]
    fn test_set_sample_rate() {
        let manager = DeviceManager::new();
        manager.register_mock().unwrap();
        manager.open_device("mock-001").unwrap();
        assert_eq!(manager.set_sample_rate("mock-001", 2_400_000).unwrap(), 2_400_000);
    }

    #[test]
    fn test_set_gain() {
        let manager = DeviceManager::new();
        manager.register_mock().unwrap();
        manager.open_device("mock-001").unwrap();
        assert!((manager.set_gain("mock-001", 40.0).unwrap() - 40.0).abs() < 1e-6);
    }

    #[test]
    fn test_get_device() {
        let manager = DeviceManager::new();
        manager.register_mock().unwrap();
        assert!(manager.get_device("mock-001").is_some());
        assert!(manager.get_device("nonexistent").is_none());
    }

    #[test]
    fn test_remove_device() {
        let manager = DeviceManager::new();
        manager.register_mock().unwrap();
        assert!(manager.remove_device("mock-001").is_some());
        assert!(manager.remove_device("mock-001").is_none());
    }

    #[test]
    fn test_start_stop_stream() {
        let manager = DeviceManager::new();
        manager.register_mock().unwrap();

        let config = StreamConfig::default();
        let rx = manager.start_stream("mock-001", config).unwrap();
        assert!(manager.is_streaming("mock-001"));

        let msg = rx.recv().unwrap();
        match msg {
            StreamMessage::Started => {}
            _ => panic!("Expected Started message"),
        }

        let msg = rx.recv().unwrap();
        match msg {
            StreamMessage::Data(_) => {}
            _ => panic!("Expected Data message"),
        }

        manager.stop_stream("mock-001").unwrap();
        assert!(!manager.is_streaming("mock-001"));
    }

    #[test]
    fn test_stream_config_default() {
        let config = StreamConfig::default();
        assert_eq!(config.buffer_size, 1024 * 32);
        assert_eq!(config.num_buffers, 16);
    }

    #[test]
    fn test_nonexistent_device() {
        let manager = DeviceManager::new();
        assert!(manager.open_device("nonexistent").is_err());
        assert!(manager.set_frequency("nonexistent", 100_000_000).is_err());
    }
}
