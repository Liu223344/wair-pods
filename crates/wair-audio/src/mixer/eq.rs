//! Three bands on the mixed stream, before the existing soft clipper.
//! RBJ low/high shelves and a broad mid peak. Interpolate normalized coefficients
//! over 20 ms, with independent input/output histories per channel.
type Coeff = [f64; 5];
const FLAT: Coeff = [1., 0., 0., 0., 0.];

fn band(rate: f64, i: usize, db: i32) -> Coeff {
    if db == 0 {
        return FLAT;
    }
    let hz = [220_f64, 1000., 4800.][i].min(rate * 0.40);
    let (s, c) = (std::f64::consts::TAU * hz / rate).sin_cos();
    let a = 10_f64.powf(db as f64 / 40.);
    let (sum, diff, k) = (a + 1., a - 1., (2. * a).sqrt() * s);
    let [b0, b1, b2, a0, a1, a2] = match i {
        0 => [
            a * (sum - diff * c + k),
            2. * a * (diff - sum * c),
            a * (sum - diff * c - k),
            sum + diff * c + k,
            -2. * (diff + sum * c),
            sum + diff * c - k,
        ],
        1 => {
            let alpha = s / (2. * 0.75);
            [1. + alpha * a, -2. * c, 1. - alpha * a, 1. + alpha / a, -2. * c, 1. - alpha / a]
        }
        _ => [
            a * (sum + diff * c + k),
            -2. * a * (diff + sum * c),
            a * (sum + diff * c - k),
            sum - diff * c + k,
            2. * (diff - sum * c),
            sum - diff * c - k,
        ],
    };
    [b0 / a0, b1 / a0, b2 / a0, -a1 / a0, -a2 / a0]
}

pub(super) struct Eq {
    rate: f64,
    history: Vec<[[f64; 4]; 3]>,
    gains: [i32; 3],
    coeff: [Coeff; 3],
    target: [Coeff; 3],
    left: usize,
}

impl Eq {
    pub fn new(rate: u32, channels: u32) -> Self {
        Self {
            rate: rate as f64,
            history: vec![[[0.; 4]; 3]; channels as usize],
            gains: [0; 3],
            coeff: [FLAT; 3],
            target: [FLAT; 3],
            left: 0,
        }
    }

    pub fn process(&mut self, samples: &mut [f32], gains: [i32; 3]) {
        if gains != self.gains {
            self.gains = gains;
            self.target = std::array::from_fn(|i| band(self.rate, i, gains[i]));
            self.left = (self.rate / 50.).max(1.) as usize;
        }
        if self.left == 0 && gains == [0; 3] {
            return;
        }
        for frame in samples.chunks_exact_mut(self.history.len()) {
            if self.left > 0 {
                let step = 1. / self.left as f64;
                for (v, t) in self.coeff.iter_mut().flatten().zip(self.target.iter().flatten()) {
                    *v += (*t - *v) * step;
                }
                self.left -= 1;
                if self.left == 0 {
                    self.coeff = self.target;
                    if gains == [0; 3] {
                        self.history.fill([[0.; 4]; 3]);
                        return;
                    }
                }
            }
            for (value, channel) in frame.iter_mut().zip(&mut self.history) {
                if !value.is_finite() {
                    *value = 0.;
                }
                let mut x = f64::from(*value);
                for (h, c) in channel.iter_mut().zip(&self.coeff) {
                    let y = c[0] * x + c[1] * h[0] + c[2] * h[1] + c[3] * h[2] + c[4] * h[3];
                    *h = [x, h[0], y, h[2]];
                    x = y;
                }
                *value = x as f32;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gains_follow_each_band_without_channel_bleed() {
        for rate in [16000, 44100, 48000, 96000] {
            for (i, hz) in [50., 1000., (rate as f32 * 0.47).min(14000.)].into_iter().enumerate() {
                for gain in [-9, 9] {
                    let mut gains = [0; 3];
                    gains[i] = gain;
                    let mut eq = Eq::new(rate, 2);
                    let mut data = vec![0.; rate as usize];
                    for (j, pair) in data.chunks_exact_mut(2).enumerate() {
                        pair[0] = (std::f32::consts::TAU * hz * j as f32 / rate as f32).sin() * 0.1;
                    }
                    let start = data.len() / 2;
                    let power = |x: &[f32]| x[start..].iter().map(|v| v * v).sum::<f32>();
                    let base = power(&data);
                    eq.process(&mut data, gains);
                    let measured = 10. * (power(&data) / base).log10();
                    assert!((measured - gain as f32).abs() < 0.8, "rate={rate}, band={i}, measured={measured}");
                    assert!(data.iter().skip(1).step_by(2).all(|x| *x == 0.));
                }
            }
        }
    }

    #[test]
    fn flat_is_exact_and_rapid_changes_stay_finite() {
        let mut eq = Eq::new(48000, 1);
        let mut samples = [0.125; 128];
        eq.process(&mut samples, [0; 3]);
        assert_eq!(samples, [0.125; 128]);
        for n in 0..200 {
            samples.fill(0.125);
            let g = if n % 2 == 0 { 12 } else { -12 };
            eq.process(&mut samples, [g, -g, g]);
            assert!(samples.iter().all(|x| x.is_finite() && x.abs() < 1.));
        }
        eq.process(&mut [0.; 1024], [0; 3]);
        samples.fill(-0.3);
        eq.process(&mut samples, [0; 3]);
        assert_eq!(samples, [-0.3; 128]);
    }
}
