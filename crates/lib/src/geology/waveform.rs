//! Frequency-domain instrument correction for real traces, using a direct DFT.
//! Suitable for short windows. The caller supplies the calibrated response for
//! the desired physical unit (counts per unit) at each frequency in Hz.
pub fn remove_response(
    samples: &[f64],
    sample_rate_hz: f64,
    water_level_fraction: f64,
    response: impl Fn(f64) -> (f64, f64),
) -> Option<Vec<f64>> {
    let n = samples.len();
    if n == 0
        || samples.iter().any(|x| !x.is_finite())
        || !(sample_rate_hz.is_finite() && sample_rate_hz > 0.)
        || !(0.0..=1.).contains(&water_level_fraction)
    {
        return None;
    }
    let h: Vec<_> = (0..=n / 2)
        .map(|k| response(k as f64 * sample_rate_hz / n as f64))
        .collect();
    if h.iter().any(|(a, b)| !a.is_finite() || !b.is_finite()) {
        return None;
    }
    let peak = h.iter().map(|(a, b)| a.hypot(*b)).fold(0., f64::max);
    if peak == 0. {
        return None;
    }
    let omega = std::f64::consts::TAU / n as f64;
    let mut out = vec![0.; n];
    for (k, (a, b)) in h.into_iter().enumerate() {
        let amp = a.hypot(b);
        if amp == 0. {
            continue;
        }
        let (mut re, mut im) = (0., 0.);
        for (i, v) in samples.iter().enumerate() {
            let (s, c) = (omega * k as f64 * i as f64).sin_cos();
            re += v * c;
            im -= v * s;
        }
        let gain = 1. / amp.max(peak * water_level_fraction);
        let (r, j) = (
            (re * (a / amp) + im * (b / amp)) * gain,
            (im * (a / amp) - re * (b / amp)) * gain,
        );
        let weight = if k == 0 || n.is_multiple_of(2) && k == n / 2 {
            1.
        } else {
            2.
        };
        for (i, v) in out.iter_mut().enumerate() {
            let (s, c) = (omega * k as f64 * i as f64).sin_cos();
            *v += weight * (r * c - j * s) / n as f64;
        }
    }
    Some(out)
}

/// Physical unit used when calibrating a station's transfer function.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum GroundMotionUnit {
    Metres,
    MetresPerSecond,
    MetresPerSecondSquared,
}

/// Analog transfer function H(s) = gain * product(s-zero) / product(s-pole).
/// Roots are (real, imaginary) in radians/second. The gain includes sensitivity
/// and normalization, so H maps the indicated ground-motion unit to counts.
pub struct StationResponse {
    pub channel: String,
    pub unit: GroundMotionUnit,
    pub gain: f64,
    pub zeros: Vec<(f64, f64)>,
    pub poles: Vec<(f64, f64)>,
}
pub struct GroundMotion {
    pub channel: String,
    pub unit: GroundMotionUnit,
    pub sample_rate_hz: f64,
    pub samples: Vec<f64>,
}
impl StationResponse {
    pub fn correct(
        &self,
        channel: &str,
        counts: &[f64],
        sample_rate_hz: f64,
        water_level_fraction: f64,
    ) -> Option<GroundMotion> {
        if channel != self.channel
            || channel.is_empty()
            || !self.gain.is_finite()
            || self.gain == 0.
        {
            return None;
        }
        let samples = remove_response(counts, sample_rate_hz, water_level_fraction, |hz| {
            let omega = std::f64::consts::TAU * hz;
            let (mut a, mut b) = (self.gain, 0.);
            for &(re, im) in &self.zeros {
                let (c, d) = (-re, omega - im);
                (a, b) = (a * c - b * d, a * d + b * c);
            }
            for &(re, im) in &self.poles {
                let (c, d) = (-re, omega - im);
                let mag = c.hypot(d);
                (a, b) = (
                    (a * (c / mag) + b * (d / mag)) / mag,
                    (b * (c / mag) - a * (d / mag)) / mag,
                );
            }
            (a, b)
        })?;
        Some(GroundMotion {
            channel: channel.into(),
            unit: self.unit,
            sample_rate_hz,
            samples,
        })
    }
}
