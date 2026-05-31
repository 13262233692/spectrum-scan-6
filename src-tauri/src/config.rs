use crate::types::{DemodConfig, DeviceConfig, RecordConfig, SignalConfig, SpectrumResult};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub device: DeviceConfig,
    pub signal: SignalConfig,
    pub demod: DemodConfig,
    pub record: RecordConfig,
    pub recordings_dir: PathBuf,
    pub auto_connect: bool,
    pub log_level: String,
    pub ui_theme: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig {
            device: DeviceConfig::default(),
            signal: SignalConfig::default(),
            demod: DemodConfig::default(),
            record: RecordConfig::default(),
            recordings_dir: default_recordings_dir(),
            auto_connect: false,
            log_level: "info".to_string(),
            ui_theme: "dark".to_string(),
        }
    }
}

fn default_recordings_dir() -> PathBuf {
    if let Some(home) = dirs::home_dir() {
        home.join("SpectrumScan").join("Recordings")
    } else {
        PathBuf::from("./recordings")
    }
}

impl AppConfig {
    pub fn load() -> SpectrumResult<Self> {
        let config_path = Self::config_path()?;

        if !config_path.exists() {
            let default_config = Self::default();
            default_config.save()?;
            return Ok(default_config);
        }

        let content = std::fs::read_to_string(&config_path).map_err(|e| e.to_string())?;
        let config: AppConfig = serde_json::from_str(&content).map_err(|e| e.to_string())?;
        Ok(config)
    }

    pub fn save(&self) -> SpectrumResult<()> {
        let config_path = Self::config_path()?;

        if let Some(parent) = config_path.parent() {
            if !parent.exists() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
        }

        let content = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&config_path, content).map_err(|e| e.to_string())?;
        Ok(())
    }

    fn config_path() -> SpectrumResult<PathBuf> {
        if let Some(config_dir) = dirs::config_dir() {
            Ok(config_dir.join("SpectrumScan").join("config.json"))
        } else {
            Ok(PathBuf::from("./config.json"))
        }
    }

    pub fn ensure_recordings_dir(&self) -> SpectrumResult<()> {
        if !self.recordings_dir.exists() {
            std::fs::create_dir_all(&self.recordings_dir).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}
