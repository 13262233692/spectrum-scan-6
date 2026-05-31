use crate::audio::output::SAMPLE_RATE;

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}

pub struct Resampler {
    input_rate: u32,
    output_rate: u32,
    ratio_num: u32,
    ratio_den: u32,
    last_sample: f32,
    position: u32,
}

impl Resampler {
    pub fn new(input_rate: u32) -> Self {
        let g = gcd(input_rate, SAMPLE_RATE);
        let ratio_num = SAMPLE_RATE / g;
        let ratio_den = input_rate / g;

        Self {
            input_rate,
            output_rate: SAMPLE_RATE,
            ratio_num,
            ratio_den,
            last_sample: 0.0,
            position: 0,
        }
    }

    pub fn process(&mut self, input: &[f32], output: &mut [f32]) -> usize {
        if self.input_rate == self.output_rate {
            let len = input.len().min(output.len());
            output[..len].copy_from_slice(&input[..len]);
            if !input.is_empty() {
                self.last_sample = input[input.len() - 1];
            }
            return len;
        }

        let mut out_idx = 0;
        let mut in_idx = 0;

        while in_idx < input.len() && out_idx < output.len() {
            let x0 = if in_idx > 0 {
                input[in_idx - 1]
            } else {
                self.last_sample
            };
            let x1 = input[in_idx];

            while self.position < self.ratio_num && out_idx < output.len() {
                let t = self.position as f32 / self.ratio_num as f32;
                output[out_idx] = x0 + t * (x1 - x0);
                out_idx += 1;
                self.position += self.ratio_den;
            }

            if self.position >= self.ratio_num {
                self.position -= self.ratio_num;
                in_idx += 1;
            }
        }

        if !input.is_empty() {
            self.last_sample = input[input.len() - 1];
        }

        out_idx
    }

    pub fn reset(&mut self) {
        self.last_sample = 0.0;
        self.position = 0;
    }

    pub fn input_rate(&self) -> u32 {
        self.input_rate
    }

    pub fn output_rate(&self) -> u32 {
        self.output_rate
    }

    pub fn output_len_for_input(&self, input_len: usize) -> usize {
        if self.input_rate == self.output_rate {
            return input_len;
        }
        (input_len as u64 * self.ratio_num as u64 / self.ratio_den as u64) as usize
    }

    pub fn input_len_for_output(&self, output_len: usize) -> usize {
        if self.input_rate == self.output_rate {
            return output_len;
        }
        (output_len as u64 * self.ratio_den as u64 / self.ratio_num as u64) as usize
    }
}
