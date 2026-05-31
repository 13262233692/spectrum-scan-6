use num_complex::Complex32;
use rustfft::{Fft, FftPlanner};
use std::f32::consts::LN_10;
use std::sync::Arc;

pub struct FftResult {
    pub magnitudes: Vec<f32>,
    pub frequencies: Vec<f32>,
    pub sample_rate: f32,
    pub size: usize,
}

pub struct FftProcessor {
    size: usize,
    fft: Arc<dyn Fft<f32>>,
    scratch: Vec<Complex32>,
    window: Option<Vec<f32>>,
    window_correction: f32,
}

impl FftProcessor {
    pub fn new(size: usize) -> Self {
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(size);
        let scratch = vec![Complex32::new(0.0, 0.0); fft.get_inplace_scratch_len()];

        Self {
            size,
            fft,
            scratch,
            window: None,
            window_correction: 1.0,
        }
    }

    pub fn with_window(size: usize, window: &[f32]) -> Self {
        let mut processor = Self::new(size);
        processor.set_window(window);
        processor
    }

    pub fn set_window(&mut self, window: &[f32]) {
        assert_eq!(window.len(), self.size, "Window size must match FFT size");
        let correction = calculate_window_correction(window);
        self.window = Some(window.to_vec());
        self.window_correction = correction;
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn process(&mut self, samples: &[Complex32], sample_rate: f32) -> FftResult {
        assert_eq!(samples.len(), self.size, "Input size must match FFT size");

        let mut buffer = vec![Complex32::new(0.0, 0.0); self.size];
        buffer.copy_from_slice(samples);

        if let Some(window) = &self.window {
            for (b, &w) in buffer.iter_mut().zip(window.iter()) {
                *b *= w;
            }
        }

        self.fft.process_with_scratch(&mut buffer, &mut self.scratch);

        fft_shift(&mut buffer);

        let magnitudes = complex_to_db(&buffer, self.window_correction);
        let frequencies = generate_frequency_axis(self.size, sample_rate);

        FftResult {
            magnitudes,
            frequencies,
            sample_rate,
            size: self.size,
        }
    }

    pub fn process_inplace(&mut self, buffer: &mut [Complex32]) {
        assert_eq!(buffer.len(), self.size, "Buffer size must match FFT size");

        if let Some(window) = &self.window {
            for (b, &w) in buffer.iter_mut().zip(window.iter()) {
                *b *= w;
            }
        }

        self.fft.process_with_scratch(buffer, &mut self.scratch);
        fft_shift(buffer);
    }
}

pub fn fft_shift(buffer: &mut [Complex32]) {
    let n = buffer.len();
    let half = n / 2;
    if n % 2 == 0 {
        for i in 0..half {
            buffer.swap(i, i + half);
        }
    } else {
        let mid = half;
        let tmp = buffer[mid];
        for i in 0..mid {
            buffer.swap(i, i + mid + 1);
        }
        buffer[n - 1] = tmp;
    }
}

pub fn complex_to_db(spectrum: &[Complex32], window_correction: f32) -> Vec<f32> {
    let n = spectrum.len() as f32;
    let norm_factor = 2.0 / n * window_correction;

    spectrum
        .iter()
        .map(|c| {
            let mag = (c.re * c.re + c.im * c.im).sqrt() * norm_factor;
            if mag > 1e-12 {
                10.0 * (mag * mag).log10()
            } else {
                -120.0
            }
        })
        .collect()
}

pub fn complex_to_magnitude(spectrum: &[Complex32], window_correction: f32) -> Vec<f32> {
    let n = spectrum.len() as f32;
    let norm_factor = 2.0 / n * window_correction;

    spectrum
        .iter()
        .map(|c| c.norm() * norm_factor)
        .collect()
}

pub fn generate_frequency_axis(fft_size: usize, sample_rate: f32) -> Vec<f32> {
    let nyquist = sample_rate / 2.0;
    let step = sample_rate / fft_size as f32;

    (0..fft_size)
        .map(|i| {
            let idx = i as f32;
            if idx < fft_size as f32 / 2.0 {
                idx * step - nyquist
            } else {
                (idx - fft_size as f32) * step + nyquist
            }
        })
        .collect()
}

fn calculate_window_correction(window: &[f32]) -> f32 {
    let sum: f32 = window.iter().sum();
    1.0 / (sum / window.len() as f32)
}

#[inline]
pub fn linear_to_db(linear: f32) -> f32 {
    if linear <= 0.0 {
        -120.0
    } else {
        20.0 * linear.log10()
    }
}

#[inline]
pub fn db_to_linear(db: f32) -> f32 {
    (db / 20.0) * LN_10 / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fft_processor_creation() {
        let processor = FftProcessor::new(1024);
        assert_eq!(processor.size(), 1024);
    }

    #[test]
    fn test_fft_shift_even() {
        let mut buf = vec![
            Complex32::new(0.0, 0.0),
            Complex32::new(1.0, 0.0),
            Complex32::new(2.0, 0.0),
            Complex32::new(3.0, 0.0),
        ];
        fft_shift(&mut buf);
        assert_eq!(buf[0].re, 2.0);
        assert_eq!(buf[1].re, 3.0);
        assert_eq!(buf[2].re, 0.0);
        assert_eq!(buf[3].re, 1.0);
    }

    #[test]
    fn test_generate_frequency_axis() {
        let freqs = generate_frequency_axis(4, 1000.0);
        assert_eq!(freqs.len(), 4);
        assert!((freqs[0] + 500.0).abs() < 1e-6);
        assert!((freqs[1] + 250.0).abs() < 1e-6);
        assert!((freqs[2] - 0.0).abs() < 1e-6);
        assert!((freqs[3] - 250.0).abs() < 1e-6);
    }

    #[test]
    fn test_fft_process() {
        let mut processor = FftProcessor::new(1024);
        let samples: Vec<Complex32> = (0..1024)
            .map(|i| Complex32::new((i as f32 * 0.01).cos(), 0.0))
            .collect();

        let result = processor.process(&samples, 10000.0);
        assert_eq!(result.magnitudes.len(), 1024);
        assert_eq!(result.frequencies.len(), 1024);
        assert_eq!(result.sample_rate, 10000.0);
    }
}
