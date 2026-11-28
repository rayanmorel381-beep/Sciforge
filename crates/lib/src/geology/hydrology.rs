pub fn manning_velocity(n: f64, rh: f64, s: f64) -> f64 {
    (1.0 / n) * rh.powf(2.0 / 3.0) * s.sqrt()
}

pub fn chezy_velocity(c: f64, rh: f64, s: f64) -> f64 {
    c * (rh * s).sqrt()
}

pub fn froude_number(v: f64, g: f64, d: f64) -> f64 {
    v / (g * d).sqrt()
}

pub fn reynolds_number(v: f64, d: f64, nu: f64) -> f64 {
    v * d / nu
}

pub fn stream_power(rho: f64, g: f64, q: f64, s: f64) -> f64 {
    rho * g * q * s
}

pub fn hjulstrom_erosion_threshold(d_grain: f64) -> f64 {
    if d_grain < 1.0e-5 {
        return 2.0;
    }
    if d_grain < 5.0e-4 {
        return 0.2 * d_grain.powf(-0.6);
    }
    4.7 * d_grain.powf(0.5)
}

pub fn darcy_velocity(k: f64, dh_dl: f64) -> f64 {
    -k * dh_dl
}

pub fn transmissivity(k: f64, thickness: f64) -> f64 {
    k * thickness
}

pub fn storativity(specific_storage: f64, thickness: f64) -> f64 {
    specific_storage * thickness
}

pub fn theis_drawdown(q: f64, t: f64, well_function: f64) -> f64 {
    q / (4.0 * std::f64::consts::PI * t) * well_function
}

pub fn theis_well_function(u: f64) -> f64 {
    if u <= 0.0 {
        return f64::INFINITY;
    }
    let euler_mascheroni = 0.577_215_664_9;
    -euler_mascheroni - u.ln() + u - u.powi(2) / (2.0 * 2.0)
        + u.powi(3) / (3.0 * 6.0)
        - u.powi(4) / (4.0 * 24.0)
}

pub fn rational_method_runoff(c: f64, i: f64, area: f64) -> f64 {
    c * i * area / 360.0
}

pub fn curve_number_runoff(p: f64, cn: f64) -> f64 {
    let s = 25_400.0 / cn - 254.0;
    let ia = 0.2 * s;
    if p <= ia {
        return 0.0;
    }
    (p - ia).powi(2) / (p - ia + s)
}

pub fn penman_pet(
    rn: f64,
    g_soil: f64,
    t_c: f64,
    u2: f64,
    vpd: f64,
    delta: f64,
    gamma: f64,
) -> f64 {
    let numerator = 0.408 * delta * (rn - g_soil) + gamma * 900.0 / (t_c + 273.0) * u2 * vpd;
    let denominator = delta + gamma * (1.0 + 0.34 * u2);
    numerator / denominator
}

pub fn groundwater_flow_1d(k: f64, h1: f64, h2: f64, l: f64, width: f64, thickness: f64) -> f64 {
    k * (h1 - h2) / l * width * thickness
}

pub fn bankfull_discharge(a: f64, b: f64, drainage_area: f64) -> f64 {
    a * drainage_area.powf(b)
}

pub fn time_of_concentration_kirpich(l: f64, s: f64) -> f64 {
    0.0195 * l.powf(0.77) * s.powf(-0.385)
}


/// Uniform open-channel flow through a rectangular section, in m³/s.
pub fn rectangular_channel_discharge(width: f64, depth: f64, slope: f64, roughness: f64) -> f64 {
    let area = width * depth;
    area * manning_velocity(roughness, area / (width + 2. * depth), slope)
}
