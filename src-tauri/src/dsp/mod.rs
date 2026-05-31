pub mod window;
pub mod fft;
pub mod filter;
pub mod demodulator;

pub use window::{WindowFunction, WindowType};
pub use fft::{FftProcessor, FftResult};
pub use filter::{FirFilter, IirFilter, DcBlocker, FilterType};
pub use demodulator::{Demodulator, DemodulationMode, Agc, Squelch};

use num_complex::Complex32;

pub fn apply_window(samples: &mut [Complex32], window: &[f32]) {
    for (s, &w) in samples.iter_mut().zip(window.iter()) {
        *s *= w;
    }
}

pub fn complex_to_magnitude(samples: &[Complex32]) -> Vec<f32> {
    samples.iter().map(|c| c.norm()).collect()
}

pub fn magnitude_to_db(magnitude: f32) -> f32 {
    20.0 * magnitude.log10()
}

pub fn magnitudes_to_db(magnitudes: &[f32]) -> Vec<f32> {
    magnitudes.iter().map(|&m| magnitude_to_db(m)).collect()
}
