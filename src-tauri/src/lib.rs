mod types;
mod config;
mod commands;
pub mod audio;
pub mod pipeline;
pub mod recording;
pub mod dsp;
pub mod sdr;

use commands::audio::AudioState;
use commands::device::DeviceState;
use commands::record::RecordState;
use commands::signal::SignalState;
use num_complex::Complex32;
use parking_lot::Mutex;
use serde::Serialize;
use std::sync::Arc;
use tauri::State;

pub use types::*;
pub use config::*;
pub use pipeline::{
    DataSource, DemodType, PipelineConfig, PipelineStats, SignalPipeline, DEFAULT_FFT_SIZE};
pub use recording::reader::RecordingReader;
pub use recording::writer::{RecordingFormat, RecordingWriter};

pub struct PipelineState {
    pub pipeline: Mutex<Option<Arc<SignalPipeline>>>,
    pub runtime: tokio::runtime::Runtime,
}

impl Default for PipelineState {
    fn default() -> Self {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .enable_all()
            .build()
            .expect("Failed to create Tokio runtime");

        Self {
            pipeline: Mutex::new(None),
            runtime,
        }
    }
}

#[derive(Serialize, Clone)]
pub struct StatusResponse {
    success: bool,
    message: String,
}

#[derive(Serialize, Clone)]
pub struct StatsResponse {
    success: bool,
    stats: Option<PipelineStats>,
}

#[derive(Serialize, Clone)]
pub struct ConfigResponse {
    success: bool,
    config: Option<PipelineConfig>,
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn start_pipeline(
    state: State<'_, Arc<PipelineState>>,
    config: PipelineConfig,
    playback_path: Option<String>,
    app_handle: tauri::AppHandle,
) -> Result<StatusResponse, String> {
    stop_pipeline_inner(&state);

    let pipeline = SignalPipeline::new(config.clone(), Some(app_handle));
    let pipeline = Arc::new(pipeline);

    let source = if let Some(path) = playback_path {
        let reader = RecordingReader::new(&path)
            .map_err(|e| format!("Failed to open file: {}", e))?;
        reader.set_loop(true);
        DataSource::Playback(Arc::new(reader))
    } else {
        DataSource::Sdr
    };

    pipeline
        .start(source)
        .map_err(|e| format!("Failed to start pipeline: {}", e))?;

    *state.pipeline.lock() = Some(pipeline);

    Ok(StatusResponse {
        success: true,
        message: "Pipeline started".to_string(),
    })
}

#[tauri::command]
fn stop_pipeline(state: State<'_, Arc<PipelineState>>) -> StatusResponse {
    stop_pipeline_inner(&state);
    StatusResponse {
        success: true,
        message: "Pipeline stopped".to_string(),
    }
}

fn stop_pipeline_inner(state: &PipelineState) {
    if let Some(pipeline) = state.pipeline.lock().take() {
        pipeline.stop();
    }
}

#[tauri::command]
fn get_pipeline_stats(state: State<'_, Arc<PipelineState>>) -> StatsResponse {
    let stats = state.pipeline.lock().as_ref().map(|p| p.stats());

    StatsResponse {
        success: stats.is_some(),
        stats,
    }
}

#[tauri::command]
fn get_pipeline_config(state: State<'_, Arc<PipelineState>>) -> ConfigResponse {
    let config = state.pipeline.lock().as_ref().map(|p| p.config());

    ConfigResponse {
        success: config.is_some(),
        config,
    }
}

#[tauri::command]
fn update_pipeline_config(
    state: State<'_, Arc<PipelineState>>,
    config: PipelineConfig,
) -> StatusResponse {
    if let Some(pipeline) = state.pipeline.lock().as_ref() {
        pipeline.set_config(config);
        StatusResponse {
            success: true,
            message: "Config updated".to_string(),
        }
    } else {
        StatusResponse {
            success: false,
            message: "Pipeline not running".to_string(),
        }
    }
}

#[tauri::command]
fn start_pipeline_recording(
    state: State<'_, Arc<PipelineState>>,
    path: String,
    format: RecordingFormat,
) -> StatusResponse {
    if let Some(pipeline) = state.pipeline.lock().as_ref() {
        match pipeline.start_recording(&path, format) {
            Ok(_) => StatusResponse {
                success: true,
                message: format!("Recording started to {}", path),
            },
            Err(e) => StatusResponse {
                success: false,
                message: format!("Failed to start recording: {}", e),
            },
        }
    } else {
        StatusResponse {
            success: false,
            message: "Pipeline not running".to_string(),
        }
    }
}

#[tauri::command]
fn stop_pipeline_recording(state: State<'_, Arc<PipelineState>>) -> StatusResponse {
    if let Some(pipeline) = state.pipeline.lock().as_ref() {
        pipeline.stop_recording();
        StatusResponse {
            success: true,
            message: "Recording stopped".to_string(),
        }
    } else {
        StatusResponse {
            success: false,
            message: "Pipeline not running".to_string(),
        }
    }
}

#[tauri::command]
fn is_pipeline_running(state: State<'_, Arc<PipelineState>>) -> bool {
    state
        .pipeline
        .lock()
        .as_ref()
        .map(|p| p.is_running())
        .unwrap_or(false)
}

#[tauri::command]
fn push_samples(
    state: State<'_, Arc<PipelineState>>,
    samples: Vec<f32>,
) -> StatusResponse {
    if samples.len() % 2 != 0 {
        return StatusResponse {
            success: false,
            message: "Samples must be I/Q pairs (even length)".to_string(),
        };
    }

    if let Some(pipeline) = state.pipeline.lock().as_ref() {
        let complex_samples: Vec<Complex32> = samples
            .chunks(2)
            .map(|c| Complex32::new(c[0], c[1]))
            .collect();
        pipeline.push_samples(complex_samples);
        StatusResponse {
            success: true,
            message: "Samples pushed".to_string(),
        }
    } else {
        StatusResponse {
            success: false,
            message: "Pipeline not running".to_string(),
        }
    }
}

pub fn init_logger() {
    use chrono::Local;
    use env_logger::{Builder, Env};
    use std::io::Write;

    let env = Env::default()
        .filter_or("SPECTRUM_SCAN_LOG", "info")
        .write_style_or("SPECTRUM_SCAN_LOG_STYLE", "auto");

    Builder::from_env(env)
        .format(|buf, record| {
            let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
            writeln!(
                buf,
                "[{}] [{}] [{}:{}] {}",
                timestamp,
                record.level(),
                record.module_path().unwrap_or("<unknown>"),
                record.line().unwrap_or(0),
                record.args()
            )
        })
        .init();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {

    let device_state = Arc::new(DeviceState::default());
    let signal_state = Arc::new(SignalState::default());
    let audio_state = Arc::new(AudioState::default());
    let record_state = Arc::new(RecordState::default());
    let pipeline_state = Arc::new(PipelineState::default());

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(device_state)
        .manage(signal_state)
        .manage(audio_state)
        .manage(record_state)
        .manage(pipeline_state)
        .invoke_handler(tauri::generate_handler![
            greet,
            start_pipeline,
            stop_pipeline,
            get_pipeline_stats,
            get_pipeline_config,
            update_pipeline_config,
            start_pipeline_recording,
            stop_pipeline_recording,
            is_pipeline_running,
            push_samples,
            commands::device::list_devices,
            commands::device::open_device,
            commands::device::close_device,
            commands::device::get_device_status,
            commands::device::set_frequency,
            commands::device::set_sample_rate,
            commands::device::set_gain,
            commands::device::start_stream,
            commands::device::stop_stream,
            commands::signal::configure_signal,
            commands::audio::configure_demod,
            commands::audio::set_volume,
            commands::record::start_recording,
            commands::record::stop_recording,
            commands::record::start_playback,
            commands::record::stop_playback,
            commands::record::list_recordings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
