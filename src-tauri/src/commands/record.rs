use crate::types::{RecordConfig, RecordStatus, SpectrumResult};
use parking_lot::Mutex;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

pub struct RecordState {
    pub status: Mutex<RecordStatus>,
    pub is_playing: Mutex<bool>,
    pub start_time: Mutex<Option<Instant>>,
}

impl Default for RecordState {
    fn default() -> Self {
        RecordState {
            status: Mutex::new(RecordStatus::default()),
            is_playing: Mutex::new(false),
            start_time: Mutex::new(None),
        }
    }
}

#[tauri::command]
pub fn start_recording(
    config: RecordConfig,
    state: tauri::State<'_, Arc<RecordState>>,
) -> SpectrumResult<bool> {
    log::info!("Starting recording to: {}", config.file_path);

    let mut status = state.status.lock();

    if status.is_recording {
        return Err("Recording is already in progress".to_string());
    }

    if config.file_path.is_empty() {
        return Err("File path cannot be empty".to_string());
    }

    if config.sample_rate == 0 {
        return Err("Sample rate must be greater than 0".to_string());
    }

    if config.bits_per_sample == 0 {
        return Err("Bits per sample must be greater than 0".to_string());
    }

    let path = PathBuf::from(&config.file_path);
    if let Some(parent) = path.parent() {
        if !parent.exists() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }

    status.is_recording = true;
    status.file_path = config.file_path.clone();
    status.duration = 0.0;
    status.file_size = 0;
    status.samples_recorded = 0;

    let mut start_time = state.start_time.lock();
    *start_time = Some(Instant::now());

    log::info!(
        "Recording started: format={}, sample_rate={}",
        config.format,
        config.sample_rate
    );
    Ok(true)
}

#[tauri::command]
pub fn stop_recording(
    state: tauri::State<'_, Arc<RecordState>>,
) -> SpectrumResult<RecordStatus> {
    log::info!("Stopping recording");

    let mut status = state.status.lock();
    let mut start_time = state.start_time.lock();

    if let Some(start) = *start_time {
        status.duration = start.elapsed().as_secs_f64();
    }

    status.is_recording = false;
    *start_time = None;

    let result = status.clone();

    log::info!(
        "Recording stopped: duration={:.2}s, samples={}",
        result.duration,
        result.samples_recorded
    );

    Ok(result)
}

#[tauri::command]
pub fn start_playback(
    file_path: String,
    state: tauri::State<'_, Arc<RecordState>>,
) -> SpectrumResult<bool> {
    log::info!("Starting playback from: {}", file_path);

    let path = PathBuf::from(&file_path);
    if !path.exists() {
        return Err(format!("File not found: {}", file_path));
    }

    let mut is_playing = state.is_playing.lock();
    *is_playing = true;

    log::info!("Playback started");
    Ok(true)
}

#[tauri::command]
pub fn stop_playback(state: tauri::State<'_, Arc<RecordState>>) -> SpectrumResult<bool> {
    log::info!("Stopping playback");

    let mut is_playing = state.is_playing.lock();
    *is_playing = false;

    log::info!("Playback stopped");
    Ok(true)
}

#[tauri::command]
pub fn list_recordings() -> SpectrumResult<Vec<String>> {
    log::debug!("Listing recordings");

    let recordings_dir = if let Some(home) = dirs::home_dir() {
        home.join("SpectrumScan").join("Recordings")
    } else {
        PathBuf::from("./recordings")
    };

    if !recordings_dir.exists() {
        return Ok(Vec::new());
    }

    let mut files = Vec::new();

    let entries = std::fs::read_dir(&recordings_dir).map_err(|e| e.to_string())?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();

        if path.is_file() {
            if let Some(ext) = path.extension() {
                if ext == "wav" || ext == "iq" || ext == "bin" {
                    if let Some(path_str) = path.to_str() {
                        files.push(path_str.to_string());
                    }
                }
            }
        }
    }

    files.sort();
    log::debug!("Found {} recording files", files.len());

    Ok(files)
}
