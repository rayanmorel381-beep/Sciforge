//! Single-pass objective analysis of irregular observations on a planar grid.
use crate::maths::interpolation::spatial::{Grid, Sample};
#[derive(Debug, Clone, Copy)]
pub enum Weight {
    Cressman,
    Barnes {
        /// Gaussian e-folding distance, in the coordinate units.
        length: f64,
    },
}
pub fn interpolate(
    stations: &[Sample],
    grid: Grid,
    method: Weight,
    radius: f64,
    min_neighbors: usize,
) -> Result<Vec<Option<f64>>, &'static str> {
    if !(radius > 0. && radius.is_finite())
        || min_neighbors == 0
        || stations.iter().any(|s| !s.valid())
        || matches!(method,Weight::Barnes{length} if !(length>0.&&length.is_finite()))
    {
        return Err("invalid observations or interpolation settings");
    }
    grid.evaluate(|x, y| {
        let mut sum = 0.;
        let mut weight = 0.;
        let mut count = 0;
        for (s, d) in crate::maths::interpolation::spatial::neighbors(stations, x, y, radius) {
            let w = match method {
                Weight::Barnes { length } => (-(d / length).powi(2)).exp(),
                Weight::Cressman => {
                    let r = (d / radius).powi(2);
                    (1. - r) / (1. + r)
                }
            };
            if w > 0. {
                weight += w;
                sum += s.value * w;
                count += 1;
            }
        }
        Ok((count >= min_neighbors).then(|| sum / weight))
    })
}

/// Continuous ranked probability scores for equally weighted ensemble members.
/// Returns the empirical-CDF score and the finite-ensemble ("fair") estimate.
pub fn ensemble_crps(members: &[f64], observation: f64) -> Result<(f64, f64), &'static str> {
    if members.len() < 2 || !observation.is_finite() || members.iter().any(|x| !x.is_finite()) {
        return Err("two or more finite members and a finite observation are required");
    }
    let mut ordered = members.to_vec();
    ordered.sort_by(f64::total_cmp);
    let n = ordered.len() as f64;
    let absolute_error: f64 = ordered.iter().map(|x| (x - observation).abs() / n).sum();
    // Each adjacent gap occurs in i*(n-i) unordered pairwise distances.
    let dispersion: f64 = ordered.windows(2).enumerate().map(|(index, pair)| {
        let fraction = (index + 1) as f64 / n;
        (pair[1] - pair[0]) * fraction * (1. - fraction)
    }).sum();
    let scores = (absolute_error - dispersion, absolute_error - dispersion * (n / (n - 1.)));
    if scores.0.is_finite() && scores.1.is_finite() { Ok(scores) } else { Err("ensemble score exceeds floating-point range") }
}
