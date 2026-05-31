use crate::types::{DemodConfig, SpectrumResult};
use parking_lot::Mutex;
use std::sync::Arc;

pub struct AudioState {
    pub config: Mutex<DemodConfig>,
    pub volume: Mutex<f32>,
    pub is_muted: Mutex<bool>,
}

impl Default for AudioState {
    fn default() -> Self {
        AudioState {
            config: Mutex::new(DemodConfig::default()),
            volume: Mutex::new(0.75),
            is_muted: Mutex::new(false),
        }
    }
}

#[tauri::command]
pub fn configure_demod(
    config: DemodConfig,
    state: tauri::State<'_, Arc<AudioState>>,
) -> SpectrumResult<bool> {
    log::info!(
        "Configuring demod: mode={:?}, center_freq={}, bandwidth={}",
        config.mode,
        config.center_freq,
        config.bandwidth
    );

    if config.bandwidth <= 0.0 {
        return Err("Bandwidth must be greater than 0".to_string());
    }

    if config.audio_rate == 0 {
        return Err("Audio rate must be greater than 0".to_string());
    }

    let mut state_config = state.config.lock();
    *state_config = config.clone();

    log::info!("Demod configuration applied successfully");
    Ok(true)
}

#[tauri::command]
pub fn set_volume(
    volume: f32,
    state: tauri::State<'_, Arc<AudioState>>,
) -> SpectrumResult<bool> {
    log::debug!("Setting volume to: {}", volume);

    let clamped_volume = volume.clamp(0.0, 1.0);
    let mut state_volume = state.volume.lock();
    *state_volume = clamped_volume;

    if clamped_volume > 0.0 {
        let mut is_muted = state.is_muted.lock();
        *is_muted = false;
    }

    log::debug!("Volume set to: {}", clamped_volume);
    Ok(true)
}
