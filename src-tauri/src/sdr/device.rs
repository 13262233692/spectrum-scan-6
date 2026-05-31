use num_complex::Complex32;
use std::error::Error;
use std::fmt;
use std::f32::consts::PI;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use parking_lot::Mutex;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestSignalType {
    Tone,
    Fm,
    Am,
    Noise,
    Sweep,
}

#[derive(Debug, Clone)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub driver: String,
    pub hardware: String,
    pub serial: Option<String>,
    pub min_freq: u64,
    pub max_freq: u64,
    pub min_sample_rate: u32,
    pub max_sample_rate: u32,
    pub min_gain: f32,
    pub max_gain: f32,
}

#[derive(Debug)]
pub enum DeviceError {
    OpenFailed(String),
    CloseFailed(String),
    NotOpened,
    InvalidParameter(String),
    ReadError(String),
    WriteError(String),
    Unsupported(String),
}

impl fmt::Display for DeviceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeviceError::OpenFailed(msg) => write!(f, "Failed to open device: {}", msg),
            DeviceError::CloseFailed(msg) => write!(f, "Failed to close device: {}", msg),
            DeviceError::NotOpened => write!(f, "Device not opened"),
            DeviceError::InvalidParameter(msg) => write!(f, "Invalid parameter: {}", msg),
            DeviceError::ReadError(msg) => write!(f, "Read error: {}", msg),
            DeviceError::WriteError(msg) => write!(f, "Write error: {}", msg),
            DeviceError::Unsupported(msg) => write!(f, "Unsupported operation: {}", msg),
        }
    }
}

impl Error for DeviceError {}

pub type Result<T> = std::result::Result<T, DeviceError>;

pub trait SDRDevice: Send + Sync {
    fn open(&mut self) -> Result<()>;
    fn close(&mut self) -> Result<()>;
    fn is_open(&self) -> bool;

    fn set_frequency(&mut self, freq_hz: u64) -> Result<u64>;
    fn get_frequency(&self) -> Result<u64>;

    fn set_sample_rate(&mut self, rate_hz: u32) -> Result<u32>;
    fn get_sample_rate(&self) -> Result<u32>;

    fn set_gain(&mut self, gain_db: f32) -> Result<f32>;
    fn get_gain(&self) -> Result<f32>;

    fn set_bandwidth(&mut self, bandwidth_hz: u32) -> Result<u32>;
    fn get_bandwidth(&self) -> Result<u32>;

    fn read_samples(&mut self, buffer: &mut [Complex32]) -> Result<usize>;

    fn get_info(&self) -> DeviceInfo;
}

pub struct MockDevice {
    info: DeviceInfo,
    opened: bool,
    frequency: AtomicU64,
    sample_rate: AtomicU64,
    gain: Mutex<f32>,
    bandwidth: AtomicU64,
    signal_type: Mutex<TestSignalType>,
    phase: Mutex<f32>,
    sweep_phase: Mutex<f32>,
    noise_level: f32,
    amplitude: f32,
    tone_freq: f32,
}

impl MockDevice {
    pub fn new() -> Self {
        let info = DeviceInfo {
            id: "mock-001".to_string(),
            name: "Mock SDR Device".to_string(),
            driver: "mock".to_string(),
            hardware: "Virtual SDR v1.0".to_string(),
            serial: Some("MOCK-2026-0001".to_string()),
            min_freq: 1_000_000,
            max_freq: 6_000_000_000,
            min_sample_rate: 8_000,
            max_sample_rate: 50_000_000,
            min_gain: 0.0,
            max_gain: 73.0,
        };

        Self {
            info,
            opened: false,
            frequency: AtomicU64::new(100_000_000),
            sample_rate: AtomicU64::new(2_400_000),
            gain: Mutex::new(40.0),
            bandwidth: AtomicU64::new(2_000_000),
            signal_type: Mutex::new(TestSignalType::Tone),
            phase: Mutex::new(0.0),
            sweep_phase: Mutex::new(0.0),
            noise_level: 0.01,
            amplitude: 0.5,
            tone_freq: 10_000.0,
        }
    }

    pub fn set_signal_type(&self, signal_type: TestSignalType) {
        *self.signal_type.lock() = signal_type;
    }

    pub fn set_noise_level(&mut self, level: f32) {
        self.noise_level = level;
    }

    pub fn set_amplitude(&mut self, amplitude: f32) {
        self.amplitude = amplitude;
    }

    pub fn set_tone_frequency(&mut self, freq: f32) {
        self.tone_freq = freq;
    }

    fn generate_tone(&self, buffer: &mut [Complex32], sample_rate: f32) {
        let mut phase = self.phase.lock();
        let phase_step = 2.0 * PI * self.tone_freq / sample_rate;

        for sample in buffer.iter_mut() {
            let noise = (rand_01() * 2.0 - 1.0) * self.noise_level;
            *sample = Complex32::new(
                self.amplitude * phase.cos() + noise,
                self.amplitude * phase.sin() + noise,
            );
            *phase += phase_step;
            if *phase > 2.0 * PI {
                *phase -= 2.0 * PI;
            }
        }
    }

    fn generate_fm(&self, buffer: &mut [Complex32], sample_rate: f32) {
        let mut phase = self.phase.lock();
        let mut sweep = self.sweep_phase.lock();
        let mod_freq = 1000.0;
        let deviation = 100_000.0;

        for sample in buffer.iter_mut() {
            let mod_signal = (2.0 * PI * mod_freq * *sweep).sin();
            let inst_freq = 2.0 * PI * (self.tone_freq + deviation * mod_signal) / sample_rate;

            let noise = (rand_01() * 2.0 - 1.0) * self.noise_level;
            *sample = Complex32::new(
                self.amplitude * phase.cos() + noise,
                self.amplitude * phase.sin() + noise,
            );

            *phase += inst_freq;
            if *phase > 2.0 * PI {
                *phase -= 2.0 * PI;
            }

            *sweep += 1.0 / sample_rate;
            if *sweep > 1.0 {
                *sweep -= 1.0;
            }
        }
    }

    fn generate_am(&self, buffer: &mut [Complex32], sample_rate: f32) {
        let mut phase = self.phase.lock();
        let mut sweep = self.sweep_phase.lock();
        let mod_freq = 1000.0;

        for sample in buffer.iter_mut() {
            let mod_signal = 0.5 * (2.0 * PI * mod_freq * *sweep).sin() + 0.5;
            let envelope = 1.0 - self.amplitude + self.amplitude * mod_signal;
            let phase_step = 2.0 * PI * self.tone_freq / sample_rate;

            let noise = (rand_01() * 2.0 - 1.0) * self.noise_level;
            *sample = Complex32::new(
                envelope * phase.cos() + noise,
                envelope * phase.sin() + noise,
            );

            *phase += phase_step;
            if *phase > 2.0 * PI {
                *phase -= 2.0 * PI;
            }

            *sweep += 1.0 / sample_rate;
            if *sweep > 1.0 {
                *sweep -= 1.0;
            }
        }
    }

    fn generate_noise(&self, buffer: &mut [Complex32], _sample_rate: f32) {
        for sample in buffer.iter_mut() {
            *sample = Complex32::new(
                (rand_01() * 2.0 - 1.0) * self.amplitude,
                (rand_01() * 2.0 - 1.0) * self.amplitude,
            );
        }
    }

    fn generate_sweep(&self, buffer: &mut [Complex32], sample_rate: f32) {
        let mut phase = self.phase.lock();
        let mut sweep = self.sweep_phase.lock();
        let sweep_range = 200_000.0;
        let sweep_rate = 10.0;

        for sample in buffer.iter_mut() {
            let sweep_pos = (*sweep * sweep_rate).fract();
            let inst_freq = self.tone_freq - sweep_range / 2.0 + sweep_pos * sweep_range;
            let phase_step = 2.0 * PI * inst_freq / sample_rate;

            let noise = (rand_01() * 2.0 - 1.0) * self.noise_level;
            *sample = Complex32::new(
                self.amplitude * phase.cos() + noise,
                self.amplitude * phase.sin() + noise,
            );

            *phase += phase_step;
            if *phase > 2.0 * PI {
                *phase -= 2.0 * PI;
            }

            *sweep += 1.0 / sample_rate;
            if *sweep > 1.0 {
                *sweep -= 1.0;
            }
        }
    }
}

impl Default for MockDevice {
    fn default() -> Self {
        Self::new()
    }
}

impl SDRDevice for MockDevice {
    fn open(&mut self) -> Result<()> {
        if self.opened {
            return Err(DeviceError::OpenFailed("Device already opened".to_string()));
        }
        self.opened = true;
        Ok(())
    }

    fn close(&mut self) -> Result<()> {
        if !self.opened {
            return Err(DeviceError::CloseFailed("Device not opened".to_string()));
        }
        self.opened = false;
        Ok(())
    }

    fn is_open(&self) -> bool {
        self.opened
    }

    fn set_frequency(&mut self, freq_hz: u64) -> Result<u64> {
        if !self.opened {
            return Err(DeviceError::NotOpened);
        }
        if freq_hz < self.info.min_freq || freq_hz > self.info.max_freq {
            return Err(DeviceError::InvalidParameter(format!(
                "Frequency {} out of range [{}, {}]",
                freq_hz, self.info.min_freq, self.info.max_freq
            )));
        }
        self.frequency.store(freq_hz, Ordering::SeqCst);
        Ok(freq_hz)
    }

    fn get_frequency(&self) -> Result<u64> {
        if !self.opened {
            return Err(DeviceError::NotOpened);
        }
        Ok(self.frequency.load(Ordering::SeqCst))
    }

    fn set_sample_rate(&mut self, rate_hz: u32) -> Result<u32> {
        if !self.opened {
            return Err(DeviceError::NotOpened);
        }
        if rate_hz < self.info.min_sample_rate || rate_hz > self.info.max_sample_rate {
            return Err(DeviceError::InvalidParameter(format!(
                "Sample rate {} out of range [{}, {}]",
                rate_hz, self.info.min_sample_rate, self.info.max_sample_rate
            )));
        }
        self.sample_rate.store(rate_hz as u64, Ordering::SeqCst);
        Ok(rate_hz)
    }

    fn get_sample_rate(&self) -> Result<u32> {
        if !self.opened {
            return Err(DeviceError::NotOpened);
        }
        Ok(self.sample_rate.load(Ordering::SeqCst) as u32)
    }

    fn set_gain(&mut self, gain_db: f32) -> Result<f32> {
        if !self.opened {
            return Err(DeviceError::NotOpened);
        }
        if gain_db < self.info.min_gain || gain_db > self.info.max_gain {
            return Err(DeviceError::InvalidParameter(format!(
                "Gain {} out of range [{}, {}]",
                gain_db, self.info.min_gain, self.info.max_gain
            )));
        }
        *self.gain.lock() = gain_db;
        self.amplitude = 10.0_f32.powf(gain_db / 40.0) * 0.1;
        Ok(gain_db)
    }

    fn get_gain(&self) -> Result<f32> {
        if !self.opened {
            return Err(DeviceError::NotOpened);
        }
        Ok(*self.gain.lock())
    }

    fn set_bandwidth(&mut self, bandwidth_hz: u32) -> Result<u32> {
        if !self.opened {
            return Err(DeviceError::NotOpened);
        }
        self.bandwidth.store(bandwidth_hz as u64, Ordering::SeqCst);
        Ok(bandwidth_hz)
    }

    fn get_bandwidth(&self) -> Result<u32> {
        if !self.opened {
            return Err(DeviceError::NotOpened);
        }
        Ok(self.bandwidth.load(Ordering::SeqCst) as u32)
    }

    fn read_samples(&mut self, buffer: &mut [Complex32]) -> Result<usize> {
        if !self.opened {
            return Err(DeviceError::NotOpened);
        }

        let sample_rate = self.sample_rate.load(Ordering::SeqCst) as f32;
        let signal_type = *self.signal_type.lock();

        match signal_type {
            TestSignalType::Tone => self.generate_tone(buffer, sample_rate),
            TestSignalType::Fm => self.generate_fm(buffer, sample_rate),
            TestSignalType::Am => self.generate_am(buffer, sample_rate),
            TestSignalType::Noise => self.generate_noise(buffer, sample_rate),
            TestSignalType::Sweep => self.generate_sweep(buffer, sample_rate),
        }

        Ok(buffer.len())
    }

    fn get_info(&self) -> DeviceInfo {
        self.info.clone()
    }
}

fn rand_01() -> f32 {
    use std::time::{SystemTime, UNIX_EPOCH};
    static mut SEED: u64 = 0;
    static INIT: AtomicBool = AtomicBool::new(false);

    unsafe {
        if !INIT.load(Ordering::SeqCst) {
            SEED = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64;
            INIT.store(true, Ordering::SeqCst);
        }
        SEED = SEED.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (SEED as f32) / (u64::MAX as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_device_info() {
        let device = MockDevice::new();
        let info = device.get_info();
        assert_eq!(info.id, "mock-001");
        assert_eq!(info.name, "Mock SDR Device");
    }

    #[test]
    fn test_mock_device_open_close() {
        let mut device = MockDevice::new();
        assert!(!device.is_open());
        assert!(device.open().is_ok());
        assert!(device.is_open());
        assert!(device.close().is_ok());
        assert!(!device.is_open());
    }

    #[test]
    fn test_mock_device_set_frequency() {
        let mut device = MockDevice::new();
        device.open().unwrap();
        assert_eq!(device.set_frequency(100_000_000).unwrap(), 100_000_000);
        assert_eq!(device.get_frequency().unwrap(), 100_000_000);
    }

    #[test]
    fn test_mock_device_set_sample_rate() {
        let mut device = MockDevice::new();
        device.open().unwrap();
        assert_eq!(device.set_sample_rate(2_400_000).unwrap(), 2_400_000);
        assert_eq!(device.get_sample_rate().unwrap(), 2_400_000);
    }

    #[test]
    fn test_mock_device_set_gain() {
        let mut device = MockDevice::new();
        device.open().unwrap();
        assert!((device.set_gain(40.0).unwrap() - 40.0).abs() < 1e-6);
        assert!((device.get_gain().unwrap() - 40.0).abs() < 1e-6);
    }

    #[test]
    fn test_mock_device_read_samples() {
        let mut device = MockDevice::new();
        device.open().unwrap();
        let mut buffer = vec![Complex32::new(0.0, 0.0); 1024];
        let count = device.read_samples(&mut buffer).unwrap();
        assert_eq!(count, 1024);
        for sample in buffer.iter() {
            assert!(sample.norm() > 0.0);
        }
    }

    #[test]
    fn test_mock_device_not_opened() {
        let mut device = MockDevice::new();
        let mut buffer = vec![Complex32::new(0.0, 0.0); 10];
        assert!(device.read_samples(&mut buffer).is_err());
        assert!(device.set_frequency(100_000_000).is_err());
    }

    #[test]
    fn test_mock_device_signal_types() {
        let mut device = MockDevice::new();
        device.set_signal_type(TestSignalType::Noise);
        device.open().unwrap();

        let mut buffer = vec![Complex32::new(0.0, 0.0); 100];
        for signal_type in [TestSignalType::Tone, TestSignalType::Fm, TestSignalType::Am, TestSignalType::Noise, TestSignalType::Sweep].iter() {
            device.set_signal_type(*signal_type);
            let count = device.read_samples(&mut buffer).unwrap();
            assert_eq!(count, 100);
        }
    }

    #[test]
    fn test_device_error_display() {
        let err = DeviceError::NotOpened;
        assert!(format!("{}", err).contains("not opened"));

        let err = DeviceError::OpenFailed("test".to_string());
        assert!(format!("{}", err).contains("test"));
    }
}
