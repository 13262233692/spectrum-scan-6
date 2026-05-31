use num_complex::Complex32;
use std::f32::consts::PI;

use super::filter::{DcBlocker, FirFilter, IirFilter};
use super::window::WindowType;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DemodulationMode {
    Am,
    Fm,
    Lsb,
    Usb,
    Cw,
}

pub enum EitherFilter {
    Fir(FirFilter),
    Iir(IirFilter),
}

impl EitherFilter {
    fn process(&mut self, input: f32) -> f32 {
        match self {
            EitherFilter::Fir(f) => f.process(input),
            EitherFilter::Iir(f) => f.process(input),
        }
    }

    fn reset(&mut self) {
        match self {
            EitherFilter::Fir(f) => f.reset(),
            EitherFilter::Iir(f) => f.reset(),
        }
    }
}

pub struct Agc {
    attack: f32,
    decay: f32,
    reference: f32,
    max_gain: f32,
    min_gain: f32,
    current_gain: f32,
}

impl Agc {
    pub fn new(attack: f32, decay: f32, reference: f32, max_gain: f32, min_gain: f32) -> Self {
        Self {
            attack,
            decay,
            reference,
            max_gain,
            min_gain,
            current_gain: 1.0,
        }
    }

    pub fn default() -> Self {
        Self {
            attack: 0.01,
            decay: 0.001,
            reference: 0.5,
            max_gain: 100.0,
            min_gain: 0.1,
            current_gain: 1.0,
        }
    }

    pub fn process(&mut self, input: f32) -> f32 {
        let magnitude = input.abs();
        let error = self.reference - magnitude * self.current_gain;

        let gain_change = if error > 0.0 {
            error * self.decay
        } else {
            error * self.attack
        };

        self.current_gain += gain_change;
        self.current_gain = self.current_gain.clamp(self.min_gain, self.max_gain);

        input * self.current_gain
    }

    pub fn process_slice(&mut self, input: &[f32], output: &mut [f32]) {
        assert_eq!(input.len(), output.len());
        for (i, &sample) in input.iter().enumerate() {
            output[i] = self.process(sample);
        }
    }

    pub fn reset(&mut self) {
        self.current_gain = 1.0;
    }

    pub fn current_gain(&self) -> f32 {
        self.current_gain
    }
}

pub struct Squelch {
    threshold: f32,
    enabled: bool,
    level: f32,
    alpha: f32,
}

impl Squelch {
    pub fn new(threshold_db: f32, sample_rate: f32) -> Self {
        Self {
            threshold: db_to_linear(threshold_db),
            enabled: true,
            level: 0.0,
            alpha: 1.0 - (-1.0 / (sample_rate * 0.01)).exp(),
        }
    }

    pub fn process(&mut self, input: f32) -> f32 {
        let magnitude = input.abs();
        self.level += self.alpha * (magnitude - self.level);

        if self.enabled && self.level < self.threshold {
            0.0
        } else {
            input
        }
    }

    pub fn process_slice(&mut self, input: &[f32], output: &mut [f32]) {
        assert_eq!(input.len(), output.len());
        for (i, &sample) in input.iter().enumerate() {
            output[i] = self.process(sample);
        }
    }

    pub fn set_threshold(&mut self, threshold_db: f32) {
        self.threshold = db_to_linear(threshold_db);
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn is_muted(&self) -> bool {
        self.enabled && self.level < self.threshold
    }

    pub fn current_level(&self) -> f32 {
        self.level
    }

    pub fn reset(&mut self) {
        self.level = 0.0;
    }
}

pub struct FmDeemphasis {
    sample_rate: f32,
    time_constant: f32,
    alpha: f32,
    prev_output: f32,
}

impl FmDeemphasis {
    pub fn new(sample_rate: f32, time_constant_us: f32) -> Self {
        let dt = 1.0 / sample_rate;
        let rc = time_constant_us * 1e-6;
        let alpha = dt / (rc + dt);
        Self {
            sample_rate,
            time_constant: time_constant_us,
            alpha,
            prev_output: 0.0,
        }
    }

    pub fn sample_rate(&self) -> f32 {
        self.sample_rate
    }

    pub fn time_constant(&self) -> f32 {
        self.time_constant
    }

    pub fn process(&mut self, input: f32) -> f32 {
        self.prev_output = self.prev_output + self.alpha * (input - self.prev_output);
        self.prev_output
    }

    pub fn process_slice(&mut self, input: &[f32], output: &mut [f32]) {
        assert_eq!(input.len(), output.len());
        for (i, &sample) in input.iter().enumerate() {
            output[i] = self.process(sample);
        }
    }

    pub fn reset(&mut self) {
        self.prev_output = 0.0;
    }
}

pub struct Demodulator {
    mode: DemodulationMode,
    agc: Agc,
    squelch: Squelch,
    dc_blocker: DcBlocker,
    fm_deemphasis: Option<FmDeemphasis>,
    audio_filter: Option<EitherFilter>,
    prev_sample: Complex32,
    sample_rate: f32,
}

impl Demodulator {
    pub fn new(mode: DemodulationMode, sample_rate: f32, audio_rate: f32) -> Self {
        let agc = Agc::default();
        let squelch = Squelch::new(-60.0, audio_rate);
        let dc_blocker = DcBlocker::with_cutoff(10.0, audio_rate);

        let fm_deemphasis = match mode {
            DemodulationMode::Fm => Some(FmDeemphasis::new(audio_rate, 75.0)),
            _ => None,
        };

        let audio_filter: Option<EitherFilter> = match mode {
            DemodulationMode::Am => Some(EitherFilter::Iir(IirFilter::lowpass(5000.0, audio_rate))),
            DemodulationMode::Fm => Some(EitherFilter::Iir(IirFilter::lowpass(15000.0, audio_rate))),
            DemodulationMode::Lsb | DemodulationMode::Usb => Some(EitherFilter::Iir(IirFilter::lowpass(3000.0, audio_rate))),
            DemodulationMode::Cw => Some(EitherFilter::Fir(FirFilter::bandpass(700.0, 900.0, audio_rate, 31, WindowType::Hann))),
        };

        Self {
            mode,
            agc,
            squelch,
            dc_blocker,
            fm_deemphasis,
            audio_filter,
            prev_sample: Complex32::new(0.0, 0.0),
            sample_rate,
        }
    }

    pub fn demodulate(&mut self, samples: &[Complex32], audio: &mut [f32]) {
        assert_eq!(samples.len(), audio.len());

        for (i, &sample) in samples.iter().enumerate() {
            let demodulated = match self.mode {
                DemodulationMode::Am => self.demodulate_am(sample),
                DemodulationMode::Fm => self.demodulate_fm(sample),
                DemodulationMode::Lsb => self.demodulate_lsb(sample),
                DemodulationMode::Usb => self.demodulate_usb(sample),
                DemodulationMode::Cw => self.demodulate_cw(sample),
            };

            let mut output = demodulated;
            output = self.dc_blocker.process(output);

            if let Some(filter) = &mut self.audio_filter {
                output = filter.process(output);
            }

            if let Some(deemph) = &mut self.fm_deemphasis {
                output = deemph.process(output);
            }

            output = self.agc.process(output);
            output = self.squelch.process(output);

            audio[i] = output;
            self.prev_sample = sample;
        }
    }

    fn demodulate_am(&mut self, sample: Complex32) -> f32 {
        sample.norm()
    }

    fn demodulate_fm(&mut self, sample: Complex32) -> f32 {
        let conj = self.prev_sample.conj();
        let phase_diff = (sample * conj).arg();
        phase_diff * self.sample_rate / (2.0 * PI)
    }

    fn demodulate_lsb(&mut self, sample: Complex32) -> f32 {
        sample.re - sample.im
    }

    fn demodulate_usb(&mut self, sample: Complex32) -> f32 {
        sample.re + sample.im
    }

    fn demodulate_cw(&mut self, sample: Complex32) -> f32 {
        let tone = Complex32::new(0.0, -2.0 * PI * 800.0 / self.sample_rate).exp();
        let mixed = sample * tone;
        mixed.re
    }

    pub fn set_mode(&mut self, mode: DemodulationMode) {
        self.mode = mode;
        self.reset();
    }

    pub fn mode(&self) -> DemodulationMode {
        self.mode
    }

    pub fn set_squelch_threshold(&mut self, threshold_db: f32) {
        self.squelch.set_threshold(threshold_db);
    }

    pub fn set_squelch_enabled(&mut self, enabled: bool) {
        self.squelch.set_enabled(enabled);
    }

    pub fn is_squelch_muted(&self) -> bool {
        self.squelch.is_muted()
    }

    pub fn current_agc_gain(&self) -> f32 {
        self.agc.current_gain()
    }

    pub fn current_squelch_level(&self) -> f32 {
        self.squelch.current_level()
    }

    pub fn reset(&mut self) {
        self.agc.reset();
        self.squelch.reset();
        self.dc_blocker.reset();
        if let Some(deemph) = &mut self.fm_deemphasis {
            deemph.reset();
        }
        if let Some(filter) = &mut self.audio_filter {
            filter.reset();
        }
        self.prev_sample = Complex32::new(0.0, 0.0);
    }
}

#[inline]
fn db_to_linear(db: f32) -> f32 {
    10.0_f32.powf(db / 20.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_agc_process() {
        let mut agc = Agc::default();
        let output = agc.process(0.1);
        assert!(output > 0.1);
    }

    #[test]
    fn test_agc_gain_range() {
        let mut agc = Agc::new(0.1, 0.01, 0.5, 10.0, 0.5);
        for _ in 0..1000 {
            agc.process(0.01);
        }
        assert!(agc.current_gain() <= 10.0);
        assert!(agc.current_gain() >= 0.5);
    }

    #[test]
    fn test_squelch_mute() {
        let mut squelch = Squelch::new(-20.0, 44100.0);
        squelch.set_enabled(true);
        let output = squelch.process(0.0001);
        assert_eq!(output, 0.0);
    }

    #[test]
    fn test_squelch_pass() {
        let mut squelch = Squelch::new(-100.0, 44100.0);
        let output = squelch.process(1.0);
        assert!(output > 0.0);
    }

    #[test]
    fn test_fm_deemphasis() {
        let mut deemph = FmDeemphasis::new(44100.0, 75.0);
        let output = deemph.process(1.0);
        assert!(output > 0.0);
        assert!(output < 1.0);
    }

    #[test]
    fn test_demodulator_am() {
        let mut demod = Demodulator::new(DemodulationMode::Am, 48000.0, 48000.0);
        let samples: Vec<Complex32> = (0..100)
            .map(|i| {
                let t = i as f32 / 48000.0;
                let carrier = (2.0 * PI * 1000.0 * t).cos();
                let audio = 0.5 * (2.0 * PI * 100.0 * t).sin() + 1.0;
                Complex32::new(carrier * audio, 0.0)
            })
            .collect();
        let mut audio = vec![0.0; 100];
        demod.demodulate(&samples, &mut audio);
        assert_eq!(audio.len(), 100);
    }

    #[test]
    fn test_demodulator_fm() {
        let mut demod = Demodulator::new(DemodulationMode::Fm, 48000.0, 48000.0);
        let mut phase = 0.0;
        let samples: Vec<Complex32> = (0..100)
            .map(|i| {
                let t = i as f32 / 48000.0;
                let deviation = 5000.0 * (2.0 * PI * 100.0 * t).sin();
                phase += 2.0 * PI * deviation / 48000.0;
                Complex32::new(phase.cos(), phase.sin())
            })
            .collect();
        let mut audio = vec![0.0; 100];
        demod.demodulate(&samples, &mut audio);
        assert_eq!(audio.len(), 100);
    }

    #[test]
    fn test_demodulator_reset() {
        let mut demod = Demodulator::new(DemodulationMode::Am, 48000.0, 48000.0);
        demod.reset();
    }

    #[test]
    fn test_demodulator_set_mode() {
        let mut demod = Demodulator::new(DemodulationMode::Am, 48000.0, 48000.0);
        demod.set_mode(DemodulationMode::Fm);
        assert_eq!(demod.mode(), DemodulationMode::Fm);
    }
}
