use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use byteorder::{LittleEndian, ReadBytesExt};
use hound::{SampleFormat, WavReader};
use num_complex::Complex32;
use parking_lot::Mutex;

use super::writer::{HEADER_MAGIC, RecordingMetadata};

pub struct RecordingReader {
    path: PathBuf,
    metadata: RecordingMetadata,
    total_samples: u64,
    inner: Mutex<ReaderInner>,
    loop_playback: std::sync::atomic::AtomicBool,
    current_sample: std::sync::atomic::AtomicU64,
}

enum ReaderInner {
    Raw {
        reader: BufReader<File>,
        data_start: u64,
    },
    Wav {
        reader: WavReader<BufReader<File>>,
    },
}

impl RecordingReader {
    pub fn new(path: impl AsRef<Path>) -> Result<Self, Box<dyn std::error::Error>> {
        let path = path.as_ref().to_path_buf();
        let file = File::open(&path)?;
        let file_size = file.metadata()?.len();

        let mut magic = [0u8; 8];
        let mut reader = BufReader::new(file);
        reader.read_exact(&mut magic)?;

        if magic == HEADER_MAGIC {
            let center_freq = reader.read_f64::<LittleEndian>()?;
            let sample_rate = reader.read_u32::<LittleEndian>()?;
            let start_time = reader.read_u64::<LittleEndian>()?;

            let data_start = (HEADER_MAGIC.len() + 8 + 4 + 8) as u64;
            let data_size = file_size - data_start;
            let total_samples = data_size / 8;

            let metadata = RecordingMetadata {
                center_freq,
                sample_rate,
                format: super::writer::RecordingFormat::RawCf32,
                start_time,
            };

            Ok(Self {
                path,
                metadata,
                total_samples,
                inner: Mutex::new(ReaderInner::Raw {
                    reader,
                    data_start,
                }),
                loop_playback: std::sync::atomic::AtomicBool::new(false),
                current_sample: std::sync::atomic::AtomicU64::new(0),
            })
        } else {
            reader.seek(SeekFrom::Start(0))?;
            let wav_reader = WavReader::new(reader)?;
            let spec = wav_reader.spec();
            let total_samples = (wav_reader.duration() / spec.channels as u32) as u64;

            if spec.channels != 2 {
                return Err("WAV file must have 2 channels for IQ data".into());
            }
            if spec.sample_format != SampleFormat::Float || spec.bits_per_sample != 32 {
                return Err("WAV file must be 32-bit float format".into());
            }

            let metadata = RecordingMetadata {
                center_freq: 0.0,
                sample_rate: spec.sample_rate,
                format: super::writer::RecordingFormat::Wav,
                start_time: 0,
            };

            let inner = ReaderInner::Wav {
                reader: wav_reader,
            };

            Ok(Self {
                path,
                metadata,
                total_samples,
                inner: Mutex::new(inner),
                loop_playback: std::sync::atomic::AtomicBool::new(false),
                current_sample: std::sync::atomic::AtomicU64::new(0),
            })
        }
    }

    pub fn read(&self, output: &mut [Complex32]) -> Result<usize, Box<dyn std::error::Error>> {
        let mut inner = self.inner.lock();
        let mut samples_read = 0;

        while samples_read < output.len() {
            let result = match &mut *inner {
                ReaderInner::Raw { reader, data_start } => {
                    let remaining = output.len() - samples_read;
                    let mut local_buf = vec![0f32; remaining * 2];

                    match reader.read_f32_into::<LittleEndian>(&mut local_buf) {
                        Ok(()) => {
                            for i in 0..remaining {
                                output[samples_read + i] =
                                    Complex32::new(local_buf[i * 2], local_buf[i * 2 + 1]);
                            }
                            Ok::<usize, Box<dyn std::error::Error>>(remaining)
                        }
                        Err(ref e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                            if self.loop_playback.load(std::sync::atomic::Ordering::SeqCst) {
                                reader.seek(SeekFrom::Start(*data_start))?;
                                self.current_sample.store(0, std::sync::atomic::Ordering::SeqCst);
                                continue;
                            }
                            Ok(0)
                        }
                        Err(e) => Err(e.into()),
                    }
                }
                ReaderInner::Wav { reader } => {
                    let remaining = output.len() - samples_read;
                    let mut samples_iter = reader.samples::<f32>();
                    let mut count = 0;

                    for i in 0..remaining {
                        match (samples_iter.next(), samples_iter.next()) {
                            (Some(Ok(re)), Some(Ok(im))) => {
                                output[samples_read + i] = Complex32::new(re, im);
                                count += 1;
                            }
                            (None, _) | (_, None) => {
                                if self.loop_playback.load(std::sync::atomic::Ordering::SeqCst) {
                                    reader.seek(0)?;
                                    self.current_sample.store(0, std::sync::atomic::Ordering::SeqCst);
                                    samples_iter = reader.samples::<f32>();
                                    continue;
                                }
                                break;
                            }
                            (Some(Err(e)), _) | (_, Some(Err(e))) => {
                                return Err(e.into());
                            }
                        }
                    }
                    Ok(count)
                }
            }?;

            if result == 0 {
                break;
            }

            samples_read += result;
            self.current_sample
                .fetch_add(result as u64, std::sync::atomic::Ordering::SeqCst);
        }

        Ok(samples_read)
    }

    pub fn seek(&self, sample_index: u64) -> Result<(), Box<dyn std::error::Error>> {
        let sample_index = sample_index.min(self.total_samples);
        let mut inner = self.inner.lock();

        match &mut *inner {
            ReaderInner::Raw { reader, data_start } => {
                reader.seek(SeekFrom::Start(*data_start + sample_index * 8))?;
            }
            ReaderInner::Wav { reader } => {
                reader.seek((sample_index * 2).try_into().unwrap())?;
            }
        }

        self.current_sample
            .store(sample_index, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }

    pub fn set_loop(&self, enable: bool) {
        self.loop_playback
            .store(enable, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn is_looping(&self) -> bool {
        self.loop_playback.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn current_sample(&self) -> u64 {
        self.current_sample.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn total_samples(&self) -> u64 {
        self.total_samples
    }

    pub fn progress(&self) -> f32 {
        if self.total_samples == 0 {
            0.0
        } else {
            self.current_sample() as f32 / self.total_samples as f32
        }
    }

    pub fn duration_seconds(&self) -> f64 {
        self.total_samples as f64 / self.metadata.sample_rate as f64
    }

    pub fn current_time_seconds(&self) -> f64 {
        self.current_sample() as f64 / self.metadata.sample_rate as f64
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn metadata(&self) -> &RecordingMetadata {
        &self.metadata
    }

    pub fn is_eof(&self) -> bool {
        self.current_sample() >= self.total_samples
    }
}
