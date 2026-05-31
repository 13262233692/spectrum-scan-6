use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WindowFunction {
    Rectangular,
    Hann,
    Hamming,
    Blackman,
    BlackmanHarris,
    Kaiser,
    Gaussian,
}

impl Default for WindowFunction {
    fn default() -> Self {
        WindowFunction::Hann
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemodMode {
    AM,
    FM,
    WFM,
    LSB,
    USB,
    CW,
    NFM,
}

impl Default for DemodMode {
    fn default() -> Self {
        DemodMode::FM
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SDRDevice {
    pub id: String,
    pub name: String,
    pub driver: String,
    pub min_freq: f64,
    pub max_freq: f64,
    pub min_sample_rate: f64,
    pub max_sample_rate: f64,
    pub gain_min: f64,
    pub gain_max: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceConfig {
    pub device_id: String,
    pub frequency: f64,
    pub sample_rate: f64,
    pub gain: f64,
    pub bandwidth: Option<f64>,
}

impl Default for DeviceConfig {
    fn default() -> Self {
        DeviceConfig {
            device_id: String::new(),
            frequency: 100_000_000.0,
            sample_rate: 2_400_000.0,
            gain: 20.0,
            bandwidth: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalConfig {
    pub center_freq: f64,
    pub fft_size: usize,
    pub window_function: WindowFunction,
    pub overlap: f32,
    pub average_count: usize,
}

impl Default for SignalConfig {
    fn default() -> Self {
        SignalConfig {
            center_freq: 0.0,
            fft_size: 2048,
            window_function: WindowFunction::default(),
            overlap: 0.5,
            average_count: 1,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DemodConfig {
    pub mode: DemodMode,
    pub center_freq: f64,
    pub bandwidth: f64,
    pub squelch: f32,
    pub audio_rate: u32,
}

impl Default for DemodConfig {
    fn default() -> Self {
        DemodConfig {
            mode: DemodMode::default(),
            center_freq: 0.0,
            bandwidth: 12_500.0,
            squelch: -60.0,
            audio_rate: 48000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordConfig {
    pub file_path: String,
    pub format: String,
    pub sample_rate: u32,
    pub bits_per_sample: u16,
    pub include_iq: bool,
    pub include_audio: bool,
}

impl Default for RecordConfig {
    fn default() -> Self {
        RecordConfig {
            file_path: String::new(),
            format: "wav".to_string(),
            sample_rate: 48000,
            bits_per_sample: 16,
            include_iq: true,
            include_audio: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpectrumFrame {
    pub timestamp: u64,
    pub center_freq: f64,
    pub sample_rate: f64,
    pub fft_size: usize,
    pub data: Vec<f32>,
    pub min_db: f32,
    pub max_db: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceStatus {
    pub is_open: bool,
    pub is_streaming: bool,
    pub frequency: f64,
    pub sample_rate: f64,
    pub gain: f64,
    pub dropped_samples: u64,
    pub signal_strength: f32,
}

impl Default for DeviceStatus {
    fn default() -> Self {
        DeviceStatus {
            is_open: false,
            is_streaming: false,
            frequency: 0.0,
            sample_rate: 0.0,
            gain: 0.0,
            dropped_samples: 0,
            signal_strength: -100.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordStatus {
    pub is_recording: bool,
    pub file_path: String,
    pub duration: f64,
    pub file_size: u64,
    pub samples_recorded: u64,
}

impl Default for RecordStatus {
    fn default() -> Self {
        RecordStatus {
            is_recording: false,
            file_path: String::new(),
            duration: 0.0,
            file_size: 0,
            samples_recorded: 0,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SpectrumError {
    #[error("Device error: {0}")]
    DeviceError(String),
    #[error("Configuration error: {0}")]
    ConfigError(String),
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
}

pub type SpectrumResult<T> = Result<T, String>;
