use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use byteorder::{LittleEndian, WriteBytesExt};
use hound::{SampleFormat, WavSpec, WavWriter};
use num_complex::Complex32;
use parking_lot::Mutex;

pub const HEADER_MAGIC: [u8; 8] = *b"SDRIQv01";
const BUFFER_CAPACITY: usize = 1 << 20;

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub enum RecordingFormat {
    RawCf32,
    Wav,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RecordingMetadata {
    pub center_freq: f64,
    pub sample_rate: u32,
    pub format: RecordingFormat,
    pub start_time: u64,
}

pub struct RecordingWriter {
    path: PathBuf,
    metadata: RecordingMetadata,
    inner: Mutex<WriterInner>,
    bytes_written: std::sync::atomic::AtomicU64,
    samples_written: std::sync::atomic::AtomicU64,
}

enum WriterInner {
    Raw {
        file: BufWriter<File>,
    },
    Wav {
        writer: WavWriter<BufWriter<File>>,
    },
}

impl RecordingWriter {
    pub fn new(
        path: impl AsRef<Path>,
        format: RecordingFormat,
        center_freq: f64,
        sample_rate: u32,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let path = path.as_ref().to_path_buf();
        let metadata = RecordingMetadata {
            center_freq,
            sample_rate,
            format,
            start_time: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs(),
        };

        let file = File::create(&path)?;
        let buffered = BufWriter::with_capacity(BUFFER_CAPACITY, file);

        let inner = match format {
            RecordingFormat::RawCf32 => {
                let mut writer = buffered;
                writer.write_all(&HEADER_MAGIC)?;
                writer.write_f64::<LittleEndian>(center_freq)?;
                writer.write_u32::<LittleEndian>(sample_rate)?;
                writer.write_u64::<LittleEndian>(metadata.start_time)?;
                writer.flush()?;
                WriterInner::Raw { file: writer }
            }
            RecordingFormat::Wav => {
                let spec = WavSpec {
                    channels: 2,
                    sample_rate,
                    bits_per_sample: 32,
                    sample_format: SampleFormat::Float,
                };
                let writer = WavWriter::new(buffered, spec)?;
                WriterInner::Wav { writer }
            }
        };

        let header_size = match format {
            RecordingFormat::RawCf32 => (HEADER_MAGIC.len() + 8 + 4 + 8) as u64,
            RecordingFormat::Wav => 44,
        };

        Ok(Self {
            path,
            metadata,
            inner: Mutex::new(inner),
            bytes_written: std::sync::atomic::AtomicU64::new(header_size),
            samples_written: std::sync::atomic::AtomicU64::new(0),
        })
    }

    pub fn write(&self, samples: &[Complex32]) -> Result<(), Box<dyn std::error::Error>> {
        let mut inner = self.inner.lock();

        match &mut *inner {
            WriterInner::Raw { file } => {
                for sample in samples {
                    file.write_f32::<LittleEndian>(sample.re)?;
                    file.write_f32::<LittleEndian>(sample.im)?;
                }
            }
            WriterInner::Wav { writer } => {
                for sample in samples {
                    writer.write_sample(sample.re)?;
                    writer.write_sample(sample.im)?;
                }
            }
        }

        self.bytes_written
            .fetch_add(samples.len() as u64 * 8, std::sync::atomic::Ordering::SeqCst);
        self.samples_written
            .fetch_add(samples.len() as u64, std::sync::atomic::Ordering::SeqCst);

        Ok(())
    }

    pub fn flush(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut inner = self.inner.lock();
        match &mut *inner {
            WriterInner::Raw { file } => file.flush()?,
            WriterInner::Wav { writer } => writer.flush()?,
        }
        Ok(())
    }

    pub fn finish(self) -> Result<(), Box<dyn std::error::Error>> {
        let inner = self.inner.into_inner();
        match inner {
            WriterInner::Raw { mut file } => file.flush()?,
            WriterInner::Wav { writer } => writer.finalize()?,
        }
        Ok(())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn metadata(&self) -> &RecordingMetadata {
        &self.metadata
    }

    pub fn bytes_written(&self) -> u64 {
        self.bytes_written.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn samples_written(&self) -> u64 {
        self.samples_written.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn file_size(&self) -> u64 {
        self.bytes_written()
    }

    pub fn duration_seconds(&self) -> f64 {
        self.samples_written() as f64 / self.metadata.sample_rate as f64
    }
}
