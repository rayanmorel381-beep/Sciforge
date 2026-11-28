//! Primary transit of a dark spherical planet across a spherical star.
use std::f64::consts::{PI, TAU};
#[derive(Debug, Clone, Copy)]
pub struct Orbit {
    /// Times and period must use the same unit. Epoch is periastron passage.
    pub periastron_epoch: f64,
    pub period: f64,
    /// Semi-major axis in stellar radii.
    pub semi_major_axis: f64,
    pub eccentricity: f64,
    pub inclination_rad: f64,
    pub argument_periastron_rad: f64,
}
#[derive(Debug, Clone, Copy)]
pub struct Transit {
    /// Planet radius divided by stellar radius.
    pub radius_ratio: f64,
    /// Quadratic law I(mu)=1-u1(1-mu)-u2(1-mu)^2; u2=0 selects linear darkening.
    pub u1: f64,
    pub u2: f64,
}
impl Transit {
    fn validate(&self) -> Result<(), &'static str> {
        if ![self.radius_ratio, self.u1, self.u2]
            .iter()
            .all(|v| v.is_finite())
            || self.radius_ratio < 0.
            || self.u1 < 0.
            || self.u1 + self.u2 > 1.
            || self.u1 + 2. * self.u2 < 0.
        {
            return Err("invalid radius or limb darkening");
        }
        Ok(())
    }
    /// Normalized flux for a planet in front at projected separation z in stellar radii.
    pub fn flux_at_separation(&self, z: f64) -> Result<f64, &'static str> {
        self.validate()?;
        if !(z >= 0. && z.is_finite()) {
            return Err("invalid projected separation");
        }
        let k = self.radius_ratio;
        if k == 0. || z >= 1. + k {
            return Ok(1.);
        }
        if k >= 1. + z {
            return Ok(0.);
        }
        let total = 1. - self.u1 / 3. - self.u2 / 6.;
        let r = (k - z).clamp(0., 1.);
        let q = r * r;
        // Integral over the completely covered inner disk, divided by pi.
        let a = 1. - self.u1 - self.u2;
        let b = self.u1 + 2. * self.u2;
        let mut blocked =
            a * q + (2. / 3.) * b * (-(1.5 * (-q).ln_1p()).exp_m1()) - self.u2 * q * (1. - q / 2.);
        let lo = (z - k).abs();
        let hi = (z + k).min(1.);
        if z > 0. && hi > lo {
            // Cosine substitution regularizes both contact endpoints.
            let n = 128;
            let step = PI / n as f64;
            let mut sum = 0.;
            for i in 1..n {
                let angle = i as f64 * step;
                let r = lo + (hi - lo) * (1. - angle.cos()) / 2.;
                let mu = (1. - r * r).max(0.).sqrt();
                let covered = ((r * r + (z - k) * (z + k)) / (2. * r * z))
                    .clamp(-1., 1.)
                    .acos()
                    / PI;
                let intensity = 1. - self.u1 * (1. - mu) - self.u2 * (1. - mu).powi(2);
                let weight = if i % 2 == 0 { 2. } else { 4. };
                sum += weight * r * intensity * covered * (hi - lo) * angle.sin();
            }
            blocked += step * sum / 3.;
        }
        Ok((1. - blocked / total).clamp(0., 1.))
    }
    pub fn light_curve(&self, orbit: Orbit, times: &[f64]) -> Result<Vec<f64>, &'static str> {
        self.validate()?;
        if ![
            orbit.period,
            orbit.periastron_epoch,
            orbit.semi_major_axis,
            orbit.eccentricity,
            orbit.inclination_rad,
            orbit.argument_periastron_rad,
        ]
        .iter()
        .all(|v| v.is_finite())
            || orbit.period <= 0.
            || orbit.semi_major_axis <= 0.
            || !(0. ..1.).contains(&orbit.eccentricity)
        {
            return Err("invalid elliptic orbit");
        }
        let e = orbit.eccentricity;
        let (sw, cw) = orbit.argument_periastron_rad.sin_cos();
        let (si, ci) = orbit.inclination_rad.sin_cos();
        times
            .iter()
            .map(|t| {
                let phase =
                    (t - orbit.periastron_epoch).rem_euclid(orbit.period) / orbit.period * TAU;
                if !phase.is_finite() {
                    return Err("invalid observation time");
                }
                let (mut lo, mut hi) = (0., TAU);
                for _ in 0..56 {
                    let m = (lo + hi) / 2.;
                    if m - e * m.sin() < phase {
                        lo = m;
                    } else {
                        hi = m;
                    }
                }
                let (s, c) = ((lo + hi) / 2.).sin_cos();
                let x = orbit.semi_major_axis * (c - e);
                let y = orbit.semi_major_axis * (1. - e * e).sqrt() * s;
                let along = x * sw + y * cw;
                if along * si <= 0. {
                    Ok(1.)
                } else {
                    self.flux_at_separation((x * cw - y * sw).hypot(along * ci))
                }
            })
            .collect()
    }
}
