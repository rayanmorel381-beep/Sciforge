//! Ideal dry air below the Bolton LCL and liquid-water pseudoadiabatic ascent above it.
//! Initial temperature and dew point in K; pressures in Pa, strictly decreasing.
pub fn parcel_profile(pressure: &[f64], temperature: f64, dewpoint: f64) -> Option<Vec<f64>> {
    const RD: f64 = 287.05;
    const CP: f64 = 1004.;
    const LV: f64 = 2.5e6;
    const EPS: f64 = 0.622;
    let &p0 = pressure.first()?;
    if pressure.iter().any(|p| !p.is_finite() || *p <= 0.)
        || pressure.windows(2).any(|p| p[1] >= p[0])
        || !(180.0..=340.).contains(&temperature)
        || !(150.0..=temperature).contains(&dewpoint)
    {
        return None;
    }
    let tl = 1. / (1. / (dewpoint - 56.) + (temperature / dewpoint).ln() / 800.) + 56.;
    let pl = p0 * (tl / temperature).powf(CP / RD);
    let slope = |log_p: f64, t: f64| {
        let es = 611.2 * (17.67 * (t - 273.15) / (t - 29.65)).exp();
        let p = log_p.exp();
        if !(es < p && t > 100.) {
            return None;
        }
        let r = EPS * es / (p - es);
        Some((RD * t + LV * r) / (CP + LV * LV * r * EPS / (RD * t * t)))
    };
    let mut out = Vec::with_capacity(pressure.len());
    let mut t = tl;
    let mut x = pl.ln();
    for &p in pressure {
        if p >= pl {
            out.push(temperature * (p / p0).powf(RD / CP));
            continue;
        }
        let end = p.ln();
        let steps = ((x - end) / 0.01).ceil().max(1.) as usize;
        let h = (end - x) / steps as f64;
        for _ in 0..steps {
            let k1 = slope(x, t)?;
            let k2 = slope(x + h / 2., t + h * k1 / 2.)?;
            let k3 = slope(x + h / 2., t + h * k2 / 2.)?;
            let k4 = slope(x + h, t + h * k3)?;
            t += h * (k1 + 2. * k2 + 2. * k3 + k4) / 6.;
            x += h;
        }
        x = end;
        out.push(t);
    }
    Some(out)
}
/// Integrates signed parcel buoyancy over observed heights (m), with linear
/// interpolation at zero crossings. Returns positive CAPE and negative CIN (J/kg)
/// across the supplied column; omits virtual-temperature corrections.
pub fn sounding_energy(
    p: &[f64],
    z: &[f64],
    environment_k: &[f64],
    dewpoint_k: f64,
) -> Option<(f64, f64)> {
    if p.len() < 2
        || z.len() != p.len()
        || environment_k.len() != p.len()
        || z.iter().any(|x| !x.is_finite())
        || z.windows(2).any(|w| w[0] >= w[1])
        || environment_k.iter().any(|t| !t.is_finite() || *t <= 0.)
    {
        return None;
    }
    let parcel = parcel_profile(p, environment_k[0], dewpoint_k)?;
    let b: Vec<_> = parcel
        .iter()
        .zip(environment_k)
        .map(|(t, e)| 9.80665 * (t - e) / e)
        .collect();
    let (mut cape, mut cin) = (0., 0.);
    for (w, h) in b.windows(2).zip(z.windows(2)) {
        let dz = h[1] - h[0];
        let (a, b) = (w[0], w[1]);
        let parts = if a * b < 0. {
            let f = a / (a - b);
            [a * f * dz / 2., b * (1. - f) * dz / 2.]
        } else {
            [(a + b) * dz / 2., 0.]
        };
        for e in parts {
            cape += e.max(0.);
            cin += e.min(0.);
        }
    }
    Some((cape, cin))
}
