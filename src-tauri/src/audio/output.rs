use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, StreamConfig};
use crossbeam::channel::{bounded, Receiver, Sender};
use parking_lot::Mutex;

pub const SAMPLE_RATE: u32 = 48000;
pub const CHANNELS: u16 = 1;
const BUFFER_SIZE: usize = SAMPLE_RATE as usize * 2;
const CHANNEL_CAPACITY: usize = SAMPLE_RATE as usize;

pub struct AudioOutput {
    inner: Arc<AudioOutputInner>,
    stream_thread: Mutex<Option<JoinHandle<()>>>,
    running: Arc<AtomicBool>,
}

struct AudioOutputInner {
    buffer: Mutex<RingBuffer>,
    volume: Mutex<f32>,
    paused: AtomicBool,
    sample_sender: Sender<Vec<f32>>,
    sample_receiver: Receiver<Vec<f32>>,
}

struct RingBuffer {
    data: Vec<f32>,
    read_pos: usize,
    write_pos: usize,
}

impl RingBuffer {
    fn new(size: usize) -> Self {
        Self {
            data: vec![0.0; size],
            read_pos: 0,
            write_pos: 0,
        }
    }

    fn len(&self) -> usize {
        if self.write_pos >= self.read_pos {
            self.write_pos - self.read_pos
        } else {
            self.data.len() - self.read_pos + self.write_pos
        }
    }

    fn write(&mut self, samples: &[f32]) -> usize {
        let available = self.data.len() - self.len();
        let to_write = samples.len().min(available);
        if to_write == 0 {
            return 0;
        }

        for i in 0..to_write {
            let idx = (self.write_pos + i) % self.data.len();
            self.data[idx] = samples[i];
        }
        self.write_pos = (self.write_pos + to_write) % self.data.len();
        to_write
    }

    fn read(&mut self, output: &mut [f32]) -> usize {
        let available = self.len();
        let to_read = output.len().min(available);
        if to_read == 0 {
            return 0;
        }

        for i in 0..to_read {
            let idx = (self.read_pos + i) % self.data.len();
            output[i] = self.data[idx];
        }
        self.read_pos = (self.read_pos + to_read) % self.data.len();
        to_read
    }

    fn clear(&mut self) {
        self.read_pos = 0;
        self.write_pos = 0;
        for s in &mut self.data {
            *s = 0.0;
        }
    }
}

impl AudioOutput {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (sample_sender, sample_receiver) = bounded::<Vec<f32>>(CHANNEL_CAPACITY);

        let inner = Arc::new(AudioOutputInner {
            buffer: Mutex::new(RingBuffer::new(BUFFER_SIZE)),
            volume: Mutex::new(0.5),
            paused: AtomicBool::new(false),
            sample_sender,
            sample_receiver,
        });

        Ok(Self {
            inner,
            stream_thread: Mutex::new(None),
            running: Arc::new(AtomicBool::new(false)),
        })
    }

    pub fn start(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.stop();

        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or("No default audio output device")?;

        let supported_configs = device.supported_output_configs()?;
        let config = supported_configs
            .filter(|c| c.channels() == CHANNELS && c.sample_format() == SampleFormat::F32)
            .max_by(|a, b| a.cmp_default_heuristics(b))
            .ok_or("No supported audio config")?
            .with_sample_rate(cpal::SampleRate(SAMPLE_RATE));

        let stream_config: StreamConfig = config.into();
        let inner = self.inner.clone();
        let running = self.running.clone();
        let running_cb = running.clone();
        let running_loop = running.clone();

        running.store(true, Ordering::SeqCst);

        let handle = thread::spawn(move || {
            let stream_result = device.build_output_stream(
                &stream_config,
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    if !running_cb.load(Ordering::SeqCst) {
                        for s in data.iter_mut() {
                            *s = 0.0;
                        }
                        return;
                    }

                    if inner.paused.load(Ordering::SeqCst) {
                        for s in data.iter_mut() {
                            *s = 0.0;
                        }
                        return;
                    }

                    while let Ok(samples) = inner.sample_receiver.try_recv() {
                        inner.buffer.lock().write(&samples);
                    }

                    let volume = *inner.volume.lock();
                    let mut buffer = inner.buffer.lock();
                    let read = buffer.read(data);
                    for s in data.iter_mut().take(read) {
                        *s *= volume;
                    }
                    for s in data.iter_mut().skip(read) {
                        *s = 0.0;
                    }
                },
                move |err| {
                    eprintln!("Audio stream error: {}", err);
                },
                None,
            );

            match stream_result {
                Ok(stream) => {
                    let _ = stream.play();
                    while running_loop.load(Ordering::SeqCst) {
                        thread::sleep(Duration::from_millis(100));
                    }
                    drop(stream);
                }
                Err(e) => {
                    eprintln!("Failed to build audio stream: {}", e);
                }
            }
        });

        *self.stream_thread.lock() = Some(handle);
        Ok(())
    }

    pub fn stop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        if let Some(handle) = self.stream_thread.lock().take() {
            let _ = handle.join();
        }
        self.inner.buffer.lock().clear();
        while self.inner.sample_receiver.try_recv().is_ok() {}
    }

    pub fn write(&self, samples: &[f32]) -> usize {
        let chunk_size = SAMPLE_RATE as usize / 10;
        let mut total_written = 0;

        for chunk in samples.chunks(chunk_size) {
            let chunk_vec = chunk.to_vec();
            match self.inner.sample_sender.try_send(chunk_vec) {
                Ok(_) => total_written += chunk.len(),
                Err(_) => break,
            }
        }

        total_written
    }

    pub fn set_volume(&self, volume: f32) {
        *self.inner.volume.lock() = volume.clamp(0.0, 1.0);
    }

    pub fn volume(&self) -> f32 {
        *self.inner.volume.lock()
    }

    pub fn pause(&self) {
        self.inner.paused.store(true, Ordering::SeqCst);
    }

    pub fn resume(&self) {
        self.inner.paused.store(false, Ordering::SeqCst);
    }

    pub fn is_paused(&self) -> bool {
        self.inner.paused.load(Ordering::SeqCst)
    }

    pub fn buffered_samples(&self) -> usize {
        self.inner.buffer.lock().len()
    }

    pub fn wait_for_underflow(&self) {
        while self.inner.buffer.lock().len() > 0 {
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

unsafe impl Send for AudioOutput {}
unsafe impl Sync for AudioOutput {}
