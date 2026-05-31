use crate::types::{SignalConfig, SpectrumResult};
use parking_lot::Mutex;
use std::sync::Arc;

pub struct SignalState {
    pub config: Mutex<SignalConfig>,
}

impl Default for SignalState {
    fn default() -> Self {
        SignalState {
            config: Mutex::new(SignalConfig::default()),
        }
    }
}

#[tauri::command]
pub fn configure_signal(
    config: SignalConfig,
    state: tauri::State<'_, Arc<SignalState>>,
) -> SpectrumResult<bool> {
    log::info!(
        "Configuring signal: center_freq={}, fft_size={}, window={:?}",
        config.center_freq,
        config.fft_size,
        config.window_function
    );

    if config.fft_size == 0 {
        return Err("FFT size must be greater than 0".to_string());
    }

    if config.overlap < 0.0 || config.overlap >= 1.0 {
        return Err("Overlap must be between 0.0 and 1.0".to_string());
    }

    if config.average_count == 0 {
        return Err("Average count must be greater than 0".to_string());
    }

    let mut state_config = state.config.lock();
    *state_config = config.clone();

    log::info!("Signal configuration applied successfully");
    Ok(true)
}
