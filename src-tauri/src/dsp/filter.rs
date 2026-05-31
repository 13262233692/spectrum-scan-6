use super::window::{WindowFunction, WindowType};
use std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterType {
    LowPass,
    HighPass,
    BandPass,
    BandStop,
}

pub struct FirFilter {
    taps: Vec<f32>,
    delay: Vec<f32>,
    position: usize,
}

impl FirFilter {
    pub fn new(taps: Vec<f32>) -> Self {
        let order = taps.len();
        Self {
            taps,
            delay: vec![0.0; order],
            position: 0,
        }
    }

    pub fn lowpass(cutoff: f32, sample_rate: f32, order: usize, window: WindowType) -> Self {
        let taps = design_fir_lowpass(cutoff, sample_rate, order, window);
        Self::new(taps)
    }

    pub fn highpass(cutoff: f32, sample_rate: f32, order: usize, window: WindowType) -> Self {
        let taps = design_fir_highpass(cutoff, sample_rate, order, window);
        Self::new(taps)
    }

    pub fn bandpass(
        low_cutoff: f32,
        high_cutoff: f32,
        sample_rate: f32,
        order: usize,
        window: WindowType,
    ) -> Self {
        let taps = design_fir_bandpass(low_cutoff, high_cutoff, sample_rate, order, window);
        Self::new(taps)
    }

    pub fn process(&mut self, input: f32) -> f32 {
        self.delay[self.position] = input;

        let mut output = 0.0;
        let mut idx = self.position;
        for &tap in &self.taps {
            output += tap * self.delay[idx];
            idx = if idx == 0 { self.delay.len() - 1 } else { idx - 1 };
        }

        self.position = (self.position + 1) % self.delay.len();
        output
    }

    pub fn process_slice(&mut self, input: &[f32], output: &mut [f32]) {
        assert_eq!(input.len(), output.len());
        for (i, &sample) in input.iter().enumerate() {
            output[i] = self.process(sample);
        }
    }

    pub fn reset(&mut self) {
        self.delay.fill(0.0);
        self.position = 0;
    }

    pub fn taps(&self) -> &[f32] {
        &self.taps
    }

    pub fn order(&self) -> usize {
        self.taps.len() - 1
    }
}

pub struct IirFilter {
    b: Vec<f32>,
    a: Vec<f32>,
    x_delay: Vec<f32>,
    y_delay: Vec<f32>,
    position: usize,
}

impl IirFilter {
    pub fn new(b: Vec<f32>, a: Vec<f32>) -> Self {
        let order = a.len();
        Self {
            b,
            a,
            x_delay: vec![0.0; order],
            y_delay: vec![0.0; order],
            position: 0,
        }
    }

    pub fn lowpass(cutoff: f32, sample_rate: f32) -> Self {
        let wc = 2.0 * PI * cutoff / sample_rate;
        let alpha = wc.sin();
        let cos_wc = wc.cos();

        let b0 = (1.0 - cos_wc) / 2.0;
        let b1 = 1.0 - cos_wc;
        let b2 = b0;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_wc;
        let a2 = 1.0 - alpha;

        Self::new(
            vec![b0 / a0, b1 / a0, b2 / a0],
            vec![1.0, a1 / a0, a2 / a0],
        )
    }

    pub fn highpass(cutoff: f32, sample_rate: f32) -> Self {
        let wc = 2.0 * PI * cutoff / sample_rate;
        let alpha = wc.sin();
        let cos_wc = wc.cos();

        let b0 = (1.0 + cos_wc) / 2.0;
        let b1 = -(1.0 + cos_wc);
        let b2 = b0;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_wc;
        let a2 = 1.0 - alpha;

        Self::new(
            vec![b0 / a0, b1 / a0, b2 / a0],
            vec![1.0, a1 / a0, a2 / a0],
        )
    }

    pub fn process(&mut self, input: f32) -> f32 {
        let order = self.a.len();

        self.x_delay[self.position] = input;

        let mut output = 0.0;
        let mut x_idx = self.position;
        for &b_coef in &self.b {
            output += b_coef * self.x_delay[x_idx];
            x_idx = if x_idx == 0 { order - 1 } else { x_idx - 1 };
        }

        let mut y_idx = self.position;
        for &a_coef in self.a.iter().skip(1) {
            let prev_y = if y_idx == 0 { order - 1 } else { y_idx - 1 };
            output -= a_coef * self.y_delay[prev_y];
            y_idx = prev_y;
        }

        self.y_delay[self.position] = output;
        self.position = (self.position + 1) % order;

        output
    }

    pub fn process_slice(&mut self, input: &[f32], output: &mut [f32]) {
        assert_eq!(input.len(), output.len());
        for (i, &sample) in input.iter().enumerate() {
            output[i] = self.process(sample);
        }
    }

    pub fn reset(&mut self) {
        self.x_delay.fill(0.0);
        self.y_delay.fill(0.0);
        self.position = 0;
    }
}

pub struct DcBlocker {
    x_prev: f32,
    y_prev: f32,
    alpha: f32,
}

impl DcBlocker {
    pub fn new(alpha: f32) -> Self {
        Self {
            x_prev: 0.0,
            y_prev: 0.0,
            alpha,
        }
    }

    pub fn with_cutoff(cutoff: f32, sample_rate: f32) -> Self {
        let alpha = 1.0 - (2.0 * PI * cutoff / sample_rate).exp();
        Self::new(alpha)
    }

    pub fn process(&mut self, input: f32) -> f32 {
        let output = input - self.x_prev + self.alpha * self.y_prev;
        self.x_prev = input;
        self.y_prev = output;
        output
    }

    pub fn process_slice(&mut self, input: &[f32], output: &mut [f32]) {
        assert_eq!(input.len(), output.len());
        for (i, &sample) in input.iter().enumerate() {
            output[i] = self.process(sample);
        }
    }

    pub fn reset(&mut self) {
        self.x_prev = 0.0;
        self.y_prev = 0.0;
    }
}

fn design_fir_lowpass(
    cutoff: f32,
    sample_rate: f32,
    order: usize,
    window: WindowType,
) -> Vec<f32> {
    let num_taps = order + 1;
    let fc = cutoff / sample_rate;
    let half = (num_taps - 1) as f32 / 2.0;

    let window_func = WindowFunction::new(window, num_taps);
    let win = window_func.coefficients();

    let mut taps: Vec<f32> = (0..num_taps)
        .map(|n| {
            let t = n as f32 - half;
            if t.abs() < 1e-9 {
                2.0 * fc
            } else {
                (2.0 * PI * fc * t).sin() / (PI * t)
            }
        })
        .collect();

    for i in 0..num_taps {
        taps[i] *= win[i];
    }

    taps
}

fn design_fir_highpass(
    cutoff: f32,
    sample_rate: f32,
    order: usize,
    window: WindowType,
) -> Vec<f32> {
    let num_taps = order + 1;
    let fc = cutoff / sample_rate;
    let half = (num_taps - 1) as f32 / 2.0;

    let window_func = WindowFunction::new(window, num_taps);
    let win = window_func.coefficients();

    let mut taps: Vec<f32> = (0..num_taps)
        .map(|n| {
            let t = n as f32 - half;
            if t.abs() < 1e-9 {
                1.0 - 2.0 * fc
            } else {
                -((2.0 * PI * fc * t).sin() / (PI * t))
            }
        })
        .collect();

    for i in 0..num_taps {
        taps[i] *= win[i];
    }

    taps
}

fn design_fir_bandpass(
    low_cutoff: f32,
    high_cutoff: f32,
    sample_rate: f32,
    order: usize,
    window: WindowType,
) -> Vec<f32> {
    let num_taps = order + 1;
    let fl = low_cutoff / sample_rate;
    let fh = high_cutoff / sample_rate;
    let half = (num_taps - 1) as f32 / 2.0;

    let window_func = WindowFunction::new(window, num_taps);
    let win = window_func.coefficients();

    let mut taps: Vec<f32> = (0..num_taps)
        .map(|n| {
            let t = n as f32 - half;
            if t.abs() < 1e-9 {
                2.0 * (fh - fl)
            } else {
                2.0 * fh * (2.0 * PI * fh * t).sin() / (2.0 * PI * fh * t)
                    - 2.0 * fl * (2.0 * PI * fl * t).sin() / (2.0 * PI * fl * t)
            }
        })
        .collect();

    for i in 0..num_taps {
        taps[i] *= win[i];
    }

    taps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fir_lowpass_creation() {
        let filter = FirFilter::lowpass(1000.0, 44100.0, 31, WindowType::Hann);
        assert_eq!(filter.order(), 31);
        assert_eq!(filter.taps().len(), 32);
    }

    #[test]
    fn test_fir_process() {
        let taps = vec![0.5, 0.5];
        let mut filter = FirFilter::new(taps);
        let output = filter.process(1.0);
        assert!((output - 0.5).abs() < 1e-6);
        let output = filter.process(1.0);
        assert!((output - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_iir_lowpass() {
        let mut filter = IirFilter::lowpass(1000.0, 44100.0);
        let output = filter.process(1.0);
        assert!(output > 0.0);
    }

    #[test]
    fn test_iir_highpass() {
        let mut filter = IirFilter::highpass(1000.0, 44100.0);
        let output = filter.process(1.0);
        assert!(output > 0.0);
    }

    #[test]
    fn test_dc_blocker() {
        let mut blocker = DcBlocker::new(0.1);
        for _ in 0..100 {
            blocker.process(1.0);
        }
        let output = blocker.process(1.0);
        assert!(output.abs() < 0.1);
    }

    #[test]
    fn test_dc_blocker_with_cutoff() {
        let mut blocker = DcBlocker::with_cutoff(10.0, 44100.0);
        let output = blocker.process(1.0);
        assert!(output > 0.0);
    }

    #[test]
    fn test_fir_process_slice() {
        let taps = vec![0.5, 0.5];
        let mut filter = FirFilter::new(taps);
        let input = vec![1.0, 1.0, 1.0];
        let mut output = vec![0.0; 3];
        filter.process_slice(&input, &mut output);
        assert_eq!(output.len(), 3);
    }
}
