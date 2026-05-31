use std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowType {
    Hann,
    Hamming,
    Blackman,
    Flattop,
    Rectangular,
}

pub struct WindowFunction {
    window_type: WindowType,
    size: usize,
    coefficients: Vec<f32>,
    correction_factor: f32,
}

impl WindowFunction {
    pub fn new(window_type: WindowType, size: usize) -> Self {
        let coefficients = generate_window(window_type, size);
        let correction_factor = calculate_correction_factor(&coefficients);
        Self {
            window_type,
            size,
            coefficients,
            correction_factor,
        }
    }

    pub fn coefficients(&self) -> &[f32] {
        &self.coefficients
    }

    pub fn apply(&self, samples: &mut [f32]) {
        for (s, &w) in samples.iter_mut().zip(self.coefficients.iter()) {
            *s *= w;
        }
    }

    pub fn apply_complex(&self, samples: &mut [num_complex::Complex32]) {
        for (s, &w) in samples.iter_mut().zip(self.coefficients.iter()) {
            *s *= w;
        }
    }

    pub fn correction_factor(&self) -> f32 {
        self.correction_factor
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn window_type(&self) -> WindowType {
        self.window_type
    }
}

fn generate_window(window_type: WindowType, size: usize) -> Vec<f32> {
    match window_type {
        WindowType::Rectangular => generate_rectangular(size),
        WindowType::Hann => generate_hann(size),
        WindowType::Hamming => generate_hamming(size),
        WindowType::Blackman => generate_blackman(size),
        WindowType::Flattop => generate_flattop(size),
    }
}

fn generate_rectangular(size: usize) -> Vec<f32> {
    vec![1.0; size]
}

fn generate_hann(size: usize) -> Vec<f32> {
    let n = size as f32;
    (0..size)
        .map(|i| {
            let t = i as f32 / (n - 1.0);
            0.5 * (1.0 - (2.0 * PI * t).cos())
        })
        .collect()
}

fn generate_hamming(size: usize) -> Vec<f32> {
    let n = size as f32;
    (0..size)
        .map(|i| {
            let t = i as f32 / (n - 1.0);
            0.54 - 0.46 * (2.0 * PI * t).cos()
        })
        .collect()
}

fn generate_blackman(size: usize) -> Vec<f32> {
    let n = size as f32;
    (0..size)
        .map(|i| {
            let t = i as f32 / (n - 1.0);
            0.42 - 0.5 * (2.0 * PI * t).cos() + 0.08 * (4.0 * PI * t).cos()
        })
        .collect()
}

fn generate_flattop(size: usize) -> Vec<f32> {
    let n = size as f32;
    let a0 = 0.21557895;
    let a1 = 0.41663158;
    let a2 = 0.27726316;
    let a3 = 0.08357895;
    let a4 = 0.00694737;

    (0..size)
        .map(|i| {
            let t = 2.0 * PI * i as f32 / (n - 1.0);
            a0 - a1 * t.cos() + a2 * (2.0 * t).cos() - a3 * (3.0 * t).cos() + a4 * (4.0 * t).cos()
        })
        .collect()
}

fn calculate_correction_factor(coefficients: &[f32]) -> f32 {
    let sum: f32 = coefficients.iter().sum();
    1.0 / (sum / coefficients.len() as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hann_window() {
        let w = WindowFunction::new(WindowType::Hann, 5);
        let coef = w.coefficients();
        assert_eq!(coef.len(), 5);
        assert!((coef[0] - 0.0).abs() < 1e-6);
        assert!((coef[4] - 0.0).abs() < 1e-6);
        assert!(coef[2] > 0.99);
    }

    #[test]
    fn test_hamming_window() {
        let w = WindowFunction::new(WindowType::Hamming, 5);
        let coef = w.coefficients();
        assert_eq!(coef.len(), 5);
        assert!(coef[0] > 0.08);
        assert!(coef[2] > 0.99);
    }

    #[test]
    fn test_blackman_window() {
        let w = WindowFunction::new(WindowType::Blackman, 5);
        let coef = w.coefficients();
        assert_eq!(coef.len(), 5);
        assert!(coef[2] > 0.99);
    }

    #[test]
    fn test_flattop_window() {
        let w = WindowFunction::new(WindowType::Flattop, 5);
        let coef = w.coefficients();
        assert_eq!(coef.len(), 5);
    }

    #[test]
    fn test_apply_window() {
        let w = WindowFunction::new(WindowType::Hann, 3);
        let mut samples = vec![1.0, 1.0, 1.0];
        w.apply(&mut samples);
        assert_eq!(samples.len(), 3);
        assert!(samples[1] > samples[0]);
    }
}
