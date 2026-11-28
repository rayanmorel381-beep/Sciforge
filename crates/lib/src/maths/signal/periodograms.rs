//! Frequency estimators. Frequencies are cycles per unit of time (Hz for seconds).
use crate::maths::{complex::Complex, fft::fft_arbitrary};

/// Floating-mean, weighted Lomb–Scargle power: fraction of weighted variance
/// explained by a sinusoid plus intercept. Constant data have zero power.
/// Rank-deficient frequencies return NaN. Standard deviations must be positive.
pub fn lomb_scargle(
    times: &[f64],
    values: &[f64],
    sigma: Option<&[f64]>,
    frequencies: &[f64],
) -> Result<Vec<f64>, &'static str> {
    let n = times.len();
    if n < 3
        || values.len() != n
        || times.iter().chain(values).any(|x| !x.is_finite())
        || frequencies.iter().any(|f| !f.is_finite() || *f <= 0.)
    {
        return Err("invalid observations or frequencies");
    }
    let mut weights = vec![1.; n];
    if let Some(s) = sigma {
        if s.len() != n || s.iter().any(|v| !v.is_finite() || *v <= 0.) {
            return Err("invalid uncertainties");
        }
        let smallest = s.iter().copied().fold(f64::INFINITY, f64::min);
        for (w, v) in weights.iter_mut().zip(s) {
            *w = (smallest / v).powi(2);
        }
    }
    let total: f64 = weights.iter().sum();
    let mean = |v: &[f64]| {
        v.iter()
            .zip(&weights)
            .map(|(x, w)| x * (w / total))
            .sum::<f64>()
    };
    let scale = values
        .iter()
        .map(|x| x.abs())
        .fold(0., f64::max)
        .max(f64::MIN_POSITIVE);
    let mut y: Vec<_> = values.iter().map(|v| v / scale).collect();
    let avg = mean(&y);
    for v in &mut y {
        *v -= avg;
    }
    let variance: f64 = y.iter().zip(&weights).map(|(v, w)| w * v * v).sum();
    let mut powers = Vec::with_capacity(frequencies.len());
    for &frequency in frequencies {
        let mut sine = Vec::with_capacity(n);
        let mut cosine = Vec::with_capacity(n);
        for &t in times {
            let phase = ((t - times[0]) * frequency).fract() * std::f64::consts::TAU;
            if !phase.is_finite() {
                return Err("phase overflow");
            }
            let (s, c) = phase.sin_cos();
            sine.push(s);
            cosine.push(c);
        }
        let (ms, mc) = (mean(&sine), mean(&cosine));
        let (mut ss, mut cc, mut sc, mut sy, mut cy) = (0., 0., 0., 0., 0.);
        for i in 0..n {
            let (s, c, w) = (sine[i] - ms, cosine[i] - mc, weights[i]);
            ss += w * s * s;
            cc += w * c * c;
            sc += w * s * c;
            sy += w * s * y[i];
            cy += w * c * y[i];
        }
        let det = ss * cc - sc * sc;
        powers.push(
            if values.iter().all(|v| *v == values[0]) || variance == 0. {
                0.
            } else if det <= 32. * f64::EPSILON * ss * cc {
                f64::NAN
            } else {
                ((cc * sy * sy + ss * cy * cy - 2. * sc * sy * cy) / (det * variance)).clamp(0., 1.)
            },
        );
    }
    Ok(powers)
}

pub struct PowerDensity {
    pub frequency_hz: Vec<f64>,
    pub power_per_hz: Vec<f64>,
    pub segments: usize,
}
/// Mean one-sided Welch PSD, periodic Hann window, per-segment mean removed.
/// Only complete segments contribute; overlap is measured in samples.
pub fn welch_psd(
    samples: &[f64],
    sample_rate_hz: f64,
    length: usize,
    overlap: usize,
) -> Result<PowerDensity, &'static str> {
    if length < 2
        || length > samples.len()
        || overlap >= length
        || !sample_rate_hz.is_finite()
        || sample_rate_hz <= 0.
        || samples.iter().any(|x| !x.is_finite())
    {
        return Err("invalid Welch input");
    }
    let window: Vec<_> = (0..length)
        .map(|i| 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / length as f64).cos())
        .collect();
    let energy = window.iter().map(|v| v * v).sum::<f64>();
    let mut power = vec![0.; length / 2 + 1];
    let mut segments = 0;
    for chunk in samples.windows(length).step_by(length - overlap) {
        let mean = chunk.iter().map(|v| v / length as f64).sum::<f64>();
        let input: Vec<_> = chunk
            .iter()
            .zip(&window)
            .map(|(v, w)| Complex::new((v - mean) * w, 0.))
            .collect();
        let bins = fft_arbitrary(&input);
        segments += 1;
        for (k, p) in power.iter_mut().enumerate() {
            let z = bins[k];
            let factor = if k == 0 || 2 * k == length { 1. } else { 2. };
            let estimate = factor * (z.re * z.re + z.im * z.im) / energy / sample_rate_hz;
            *p += (estimate - *p) / segments as f64;
        }
    }
    Ok(PowerDensity {
        frequency_hz: (0..power.len())
            .map(|i| i as f64 / length as f64 * sample_rate_hz)
            .collect(),
        power_per_hz: power,
        segments,
    })
}
