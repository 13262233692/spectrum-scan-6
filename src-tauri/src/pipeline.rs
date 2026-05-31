use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Instant;

use crossbeam::channel::{bounded, Receiver, Sender};
use num_complex::Complex32;
use parking_lot::Mutex;
use rustfft::{num_traits::Zero, FftPlanner};
use tauri::Emitter;

use crate::audio::output::{AudioOutput, SAMPLE_RATE};
use crate::audio::resampler::Resampler;
use crate::recording::reader::RecordingReader;
use crate::recording::writer::RecordingWriter;

pub const DEFAULT_FFT_SIZE: usize = 2048;
const CHANNEL_CAPACITY: usize = 100;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PipelineConfig {
    pub center_freq: f64,
    pub sample_rate: u32,
    pub fft_size: usize,
    pub demod_freq: f64,
    pub demod_bandwidth: f64,
    pub demod_type: DemodType,
    pub audio_volume: f32,
}

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub enum DemodType {
    AM,
    FM,
}

#[derive(Debug, Clone)]
pub struct FftData {
    pub freq_bins: Vec<f32>,
    pub timestamp: u64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PipelineStats {
    pub samples_processed: u64,
    pub samples_dropped: u64,
    pub fft_frames: u64,
    pub processing_latency_ms: f64,
    pub fft_latency_ms: f64,
    pub demod_latency_ms: f64,
}

pub enum DataSource {
    Sdr,
    Playback(Arc<RecordingReader>),
}

pub struct SignalPipeline {
    config: Arc<Mutex<PipelineConfig>>,
    stats: Arc<Mutex<PipelineStats>>,
    running: Arc<AtomicBool>,
    audio_output: Arc<Mutex<Option<AudioOutput>>>,
    fft_sender: Sender<FftData>,
    fft_receiver: Receiver<FftData>,
    recording_writer: Arc<Mutex<Option<Arc<RecordingWriter>>>>,
    thread_handles: Mutex<Vec<JoinHandle<()>>>,
    event_sender: Option<tauri::AppHandle>,

    input_sender: Sender<Vec<Complex32>>,
    input_receiver: Receiver<Vec<Complex32>>,
}

unsafe impl Send for SignalPipeline {}
unsafe impl Sync for SignalPipeline {}

impl SignalPipeline {
    pub fn new(config: PipelineConfig, event_sender: Option<tauri::AppHandle>) -> Self {
        let (fft_sender, fft_receiver) = bounded::<FftData>(CHANNEL_CAPACITY);
        let (input_sender, input_receiver) = bounded::<Vec<Complex32>>(CHANNEL_CAPACITY);

        Self {
            config: Arc::new(Mutex::new(config)),
            stats: Arc::new(Mutex::new(PipelineStats::default())),
            running: Arc::new(AtomicBool::new(false)),
            audio_output: Arc::new(Mutex::new(None)),
            fft_sender,
            fft_receiver,
            recording_writer: Arc::new(Mutex::new(None)),
            thread_handles: Mutex::new(Vec::new()),
            event_sender,
            input_sender,
            input_receiver,
        }
    }

    pub fn start(&self, source: DataSource) -> Result<(), Box<dyn std::error::Error>> {
        self.running.store(true, Ordering::SeqCst);

        let audio_output = AudioOutput::new()?;
        *self.audio_output.lock() = Some(audio_output);
        self.audio_output
            .lock()
            .as_mut()
            .unwrap()
            .start()?;

        let config = self.config.clone();
        let stats = self.stats.clone();
        let running = self.running.clone();
        let audio_output = self.audio_output.clone();
        let fft_sender = self.fft_sender.clone();
        let input_receiver = self.input_receiver.clone();
        let recording_writer = self.recording_writer.clone();
        let event_sender = self.event_sender.clone();

        let handle = thread::spawn(move || {
            Self::processing_loop(
                config,
                stats,
                running,
                input_receiver,
                fft_sender,
                audio_output,
                recording_writer,
                event_sender,
            );
        });
        self.thread_handles.lock().push(handle);

        match source {
            DataSource::Sdr => {}
            DataSource::Playback(reader) => {
                let running = self.running.clone();
                let input_sender = self.input_sender.clone();
                let config = self.config.clone();

                let handle = thread::spawn(move || {
                    Self::playback_loop(running, input_sender, reader, config);
                });
                self.thread_handles.lock().push(handle);
            }
        }

        Ok(())
    }

    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);

        let mut handles = self.thread_handles.lock();
        for handle in handles.drain(..) {
            let _ = handle.join();
        }

        if let Some(mut audio) = self.audio_output.lock().take() {
            audio.stop();
        }
    }

    pub fn push_samples(&self, samples: Vec<Complex32>) {
        let _ = self.input_sender.try_send(samples);
    }

    pub fn fft_receiver(&self) -> &Receiver<FftData> {
        &self.fft_receiver
    }

    pub fn set_config(&self, config: PipelineConfig) {
        *self.config.lock() = config;
    }

    pub fn config(&self) -> PipelineConfig {
        self.config.lock().clone()
    }

    pub fn stats(&self) -> PipelineStats {
        self.stats.lock().clone()
    }

    pub fn start_recording(
        &self,
        path: impl AsRef<std::path::Path>,
        format: crate::recording::writer::RecordingFormat,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let config = self.config.lock();
        let writer = RecordingWriter::new(
            path,
            format,
            config.center_freq,
            config.sample_rate,
        )?;
        *self.recording_writer.lock() = Some(Arc::new(writer));
        Ok(())
    }

    pub fn stop_recording(&self) {
        if let Some(writer) = self.recording_writer.lock().take() {
            let _ = Arc::try_unwrap(writer).map(|w| w.finish());
        }
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    fn processing_loop(
        config: Arc<Mutex<PipelineConfig>>,
        stats: Arc<Mutex<PipelineStats>>,
        running: Arc<AtomicBool>,
        input_receiver: Receiver<Vec<Complex32>>,
        fft_sender: Sender<FftData>,
        audio_output: Arc<Mutex<Option<AudioOutput>>>,
        recording_writer: Arc<Mutex<Option<Arc<RecordingWriter>>>>,
        event_sender: Option<tauri::AppHandle>,
    ) {
        let cfg = config.lock();
        let sample_rate = cfg.sample_rate;
        let fft_size = cfg.fft_size;
        drop(cfg);

        let mut dc_corrector = DcOffsetCorrector::new();
        let mut iq_corrector = IqCorrector::new();
        let mut fft_processor = FftProcessor::new(fft_size);
        let mut demodulator = Demodulator::new(sample_rate);
        let mut resampler = Resampler::new(sample_rate);
        let mut audio_buffer = vec![0.0f32; SAMPLE_RATE as usize / 10];

        let mut fft_accumulator = vec![0.0f32; fft_size];
        let mut peak_hold = vec![f32::NEG_INFINITY; fft_size];
        let mut fft_frame_count = 0usize;

        while running.load(Ordering::SeqCst) {
            let batch_start = Instant::now();

            let Ok(samples) = input_receiver.recv() else {
                break;
            };

            if samples.is_empty() {
                continue;
            }

            stats.lock().samples_processed += samples.len() as u64;

            let mut corrected = vec![Complex32::zero(); samples.len()];
            dc_corrector.process(&samples, &mut corrected);
            iq_corrector.process(&mut corrected);

            if let Some(writer) = recording_writer.lock().as_ref() {
                let _ = writer.write(&corrected);
            }

            let fft_start = Instant::now();
            if let Some(freq_bins) = fft_processor.process(&corrected) {
                for i in 0..fft_size {
                    fft_accumulator[i] += freq_bins[i];
                    peak_hold[i] = peak_hold[i].max(freq_bins[i]);
                }
                fft_frame_count += 1;

                if fft_frame_count >= 10 {
                    let averaged: Vec<f32> = fft_accumulator
                        .iter()
                        .map(|v| v / fft_frame_count as f32)
                        .collect();

                    let fft_data = FftData {
                        freq_bins: averaged,
                        timestamp: std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_millis() as u64,
                    };

                    if let Err(e) = fft_sender.try_send(fft_data) {
                        if !e.is_disconnected() {
                            stats.lock().samples_dropped += fft_size as u64;
                        }
                    }

                    if let Some(sender) = &event_sender {
                        let _ = sender.emit("fft_data", &peak_hold);
                    }

                    for v in &mut fft_accumulator {
                        *v = 0.0;
                    }
                    for v in &mut peak_hold {
                        *v = f32::NEG_INFINITY;
                    }
                    fft_frame_count = 0;
                }

                let fft_latency = fft_start.elapsed().as_secs_f64() * 1000.0;
                let mut s = stats.lock();
                s.fft_latency_ms = s.fft_latency_ms * 0.95 + fft_latency * 0.05;
                s.fft_frames += 1;
                drop(s);
            }

            let demod_start = Instant::now();
            let cfg = config.lock();
            demodulator.set_freq(cfg.demod_freq - cfg.center_freq);
            demodulator.set_bandwidth(cfg.demod_bandwidth);
            demodulator.set_type(cfg.demod_type);
            drop(cfg);

            let demod_audio = demodulator.process(&corrected);

            let resampled_len = resampler.output_len_for_input(demod_audio.len());
            if audio_buffer.len() < resampled_len {
                audio_buffer.resize(resampled_len, 0.0);
            }

            let out_len = resampler.process(&demod_audio, &mut audio_buffer);
            if out_len > 0 {
                if let Some(audio) = audio_output.lock().as_ref() {
                    let cfg = config.lock();
                    audio.set_volume(cfg.audio_volume);
                    let written = audio.write(&audio_buffer[..out_len]);
                    if written < out_len {
                        stats.lock().samples_dropped += (out_len - written) as u64;
                    }
                }
            }

            let demod_latency = demod_start.elapsed().as_secs_f64() * 1000.0;
            let mut s = stats.lock();
            s.demod_latency_ms = s.demod_latency_ms * 0.95 + demod_latency * 0.05;
            drop(s);

            let batch_latency = batch_start.elapsed().as_secs_f64() * 1000.0;
            let mut s = stats.lock();
            s.processing_latency_ms = s.processing_latency_ms * 0.95 + batch_latency * 0.05;
            drop(s);
        }
    }

    fn playback_loop(
        running: Arc<AtomicBool>,
        input_sender: Sender<Vec<Complex32>>,
        reader: Arc<RecordingReader>,
        config: Arc<Mutex<PipelineConfig>>,
    ) {
        let chunk_size = 4096;
        let mut buffer = vec![Complex32::zero(); chunk_size];

        while running.load(Ordering::SeqCst) {
            let reader_rate = reader.metadata().sample_rate;
            {
                let mut cfg = config.lock();
                cfg.sample_rate = reader_rate;
                cfg.center_freq = reader.metadata().center_freq;
            }

            let read = reader.read(&mut buffer).unwrap_or(0);
            if read == 0 {
                if !reader.is_looping() {
                    break;
                }
                continue;
            }

            let chunk = buffer[..read].to_vec();
            if input_sender.send(chunk).is_err() {
                break;
            }

            let sleep_time = std::time::Duration::from_micros(
                (read as u64 * 1_000_000) / reader_rate as u64,
            );
            thread::sleep(sleep_time);
        }
    }
}

impl Default for PipelineStats {
    fn default() -> Self {
        Self {
            samples_processed: 0,
            samples_dropped: 0,
            fft_frames: 0,
            processing_latency_ms: 0.0,
            fft_latency_ms: 0.0,
            demod_latency_ms: 0.0,
        }
    }
}

struct DcOffsetCorrector {
    avg_i: f32,
    avg_q: f32,
    alpha: f32,
}

impl DcOffsetCorrector {
    fn new() -> Self {
        Self {
            avg_i: 0.0,
            avg_q: 0.0,
            alpha: 0.0001,
        }
    }

    fn process(&mut self, input: &[Complex32], output: &mut [Complex32]) {
        for (i, sample) in input.iter().enumerate() {
            self.avg_i = self.avg_i * (1.0 - self.alpha) + sample.re * self.alpha;
            self.avg_q = self.avg_q * (1.0 - self.alpha) + sample.im * self.alpha;
            output[i] = Complex32::new(sample.re - self.avg_i, sample.im - self.avg_q);
        }
    }
}

struct IqCorrector {
    gain: f32,
    phase: f32,
}

impl IqCorrector {
    fn new() -> Self {
        Self {
            gain: 1.0,
            phase: 0.0,
        }
    }

    fn process(&mut self, samples: &mut [Complex32]) {
        for s in samples.iter_mut() {
            let corrected_q = s.im + self.phase * s.re;
            s.im = corrected_q;
            s.re *= self.gain;
        }
    }
}

struct FftProcessor {
    fft_size: usize,
    window: Vec<f32>,
    buffer: Vec<Complex32>,
    scratch: Vec<Complex32>,
    fft: Arc<dyn rustfft::Fft<f32>>,
    sample_buffer: Vec<Complex32>,
}

impl FftProcessor {
    fn new(fft_size: usize) -> Self {
        let window: Vec<f32> = (0..fft_size)
            .map(|i| {
                let n = fft_size as f32;
                let x = i as f32 / n;
                0.5 - 0.5 * (2.0 * std::f32::consts::PI * x).cos()
            })
            .collect();

        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(fft_size);

        Self {
            fft_size,
            window,
            buffer: vec![Complex32::zero(); fft_size],
            scratch: vec![Complex32::zero(); fft_size],
            fft,
            sample_buffer: Vec::with_capacity(fft_size),
        }
    }

    fn process(&mut self, samples: &[Complex32]) -> Option<Vec<f32>> {
        self.sample_buffer.extend_from_slice(samples);

        if self.sample_buffer.len() < self.fft_size {
            return None;
        }

        for i in 0..self.fft_size {
            self.buffer[i] = self.sample_buffer[i] * self.window[i];
        }

        self.sample_buffer.drain(0..self.fft_size / 2);

        self.fft
            .process_with_scratch(&mut self.buffer, &mut self.scratch);

        let mut result = vec![0.0f32; self.fft_size];
        for (i, val) in self.buffer.iter().enumerate() {
            let mag_sq = val.norm_sqr();
            let db = 10.0 * (mag_sq + 1e-10).log10();
            let idx = (i + self.fft_size / 2) % self.fft_size;
            result[idx] = db;
        }

        Some(result)
    }
}

struct Demodulator {
    sample_rate: u32,
    demod_type: DemodType,
    freq_offset: f64,
    bandwidth: f64,
    filter_i: BiquadFilter,
    filter_q: BiquadFilter,
    audio_filter: BiquadFilter,
    nco_phase: f64,
    last_phase: f64,
    fm_deviation: f64,
}

impl Demodulator {
    fn new(sample_rate: u32) -> Self {
        Self {
            sample_rate,
            demod_type: DemodType::FM,
            freq_offset: 0.0,
            bandwidth: 12500.0,
            filter_i: BiquadFilter::low_pass(sample_rate as f64, 12500.0),
            filter_q: BiquadFilter::low_pass(sample_rate as f64, 12500.0),
            audio_filter: BiquadFilter::low_pass(sample_rate as f64, 3000.0),
            nco_phase: 0.0,
            last_phase: 0.0,
            fm_deviation: 5000.0,
        }
    }

    fn set_freq(&mut self, freq: f64) {
        self.freq_offset = freq;
    }

    fn set_bandwidth(&mut self, bw: f64) {
        self.bandwidth = bw;
        self.filter_i = BiquadFilter::low_pass(self.sample_rate as f64, bw);
        self.filter_q = BiquadFilter::low_pass(self.sample_rate as f64, bw);
    }

    fn set_type(&mut self, typ: DemodType) {
        self.demod_type = typ;
    }

    fn process(&mut self, samples: &[Complex32]) -> Vec<f32> {
        let nco_step = 2.0 * std::f64::consts::PI * self.freq_offset / self.sample_rate as f64;
        let mut output = Vec::with_capacity(samples.len());

        for s in samples {
            let nco = Complex32::new(
                self.nco_phase.cos() as f32,
                (-self.nco_phase).sin() as f32,
            );
            let shifted = s * nco;
            self.nco_phase += nco_step;
            if self.nco_phase > 2.0 * std::f64::consts::PI {
                self.nco_phase -= 2.0 * std::f64::consts::PI;
            }

            let filtered_i = self.filter_i.process(shifted.re);
            let filtered_q = self.filter_q.process(shifted.im);
            let filtered = Complex32::new(filtered_i, filtered_q);

            match self.demod_type {
                DemodType::AM => {
                    let mag = filtered.norm();
                    let audio = self.audio_filter.process(mag);
                    output.push(audio);
                }
                DemodType::FM => {
                    let phase = filtered.arg() as f64;
                    let mut phase_diff = phase - self.last_phase;
                    while phase_diff > std::f64::consts::PI {
                        phase_diff -= 2.0 * std::f64::consts::PI;
                    }
                    while phase_diff < -std::f64::consts::PI {
                        phase_diff += 2.0 * std::f64::consts::PI;
                    }
                    self.last_phase = phase;

                    let demodulated =
                        (phase_diff * self.sample_rate as f64
                            / (2.0 * std::f64::consts::PI * self.fm_deviation))
                            as f32;
                    let audio = self.audio_filter.process(demodulated);
                    output.push(audio);
                }
            }
        }

        output
    }
}

struct BiquadFilter {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl BiquadFilter {
    fn low_pass(sample_rate: f64, cutoff: f64) -> Self {
        let w0 = 2.0 * std::f64::consts::PI * cutoff / sample_rate;
        let alpha = w0.sin() / (2.0 * 0.7071);
        let cos_w0 = w0.cos();

        let b0 = (1.0 - cos_w0) / 2.0;
        let b1 = 1.0 - cos_w0;
        let b2 = (1.0 - cos_w0) / 2.0;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha;

        Self {
            b0: (b0 / a0) as f32,
            b1: (b1 / a0) as f32,
            b2: (b2 / a0) as f32,
            a1: (a1 / a0) as f32,
            a2: (a2 / a0) as f32,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        }
    }

    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;

        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;

        y
    }
}
