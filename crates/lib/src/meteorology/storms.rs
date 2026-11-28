pub fn potential_intensity(ck: f64, cd: f64, eta: f64, delta_k: f64) -> f64 {
    (ck / cd * eta * delta_k).sqrt()
}

pub fn accumulated_cyclone_energy(v_kt_series: &[f64]) -> f64 {
    v_kt_series.iter().map(|v| v.powi(2)).sum::<f64>() / 1.0e4
}

pub fn cape(t_parcel: f64, t_env: f64, g: f64, dz: f64) -> f64 {
    g * (t_parcel - t_env) / t_env * dz
}

pub fn rossby_deformation_radius(n: f64, h: f64, f: f64) -> f64 {
    n * h / f
}

pub fn fujita_scale(v: f64) -> u8 {
    if v < 29.0 {
        return 0;
    }
    if v < 38.0 {
        return 0;
    }
    if v < 49.0 {
        return 1;
    }
    if v < 60.0 {
        return 2;
    }
    if v < 74.0 {
        return 3;
    }
    if v < 89.0 {
        return 4;
    }
    5
}

pub fn storm_surge_height(
    wind_speed: f64,
    fetch: f64,
    depth: f64,
) -> f64 {
    let rho_a = 1.225_f64;
    let rho_w = 1025.0_f64;
    let cd = 1.5e-3_f64;
    cd * rho_a * wind_speed.powi(2) * fetch / (rho_w * 9.806_65 * depth)
}

pub fn precipitable_water(specific_humidity: &[f64], dp_pa: &[f64]) -> f64 {
    let g = 9.806_65_f64;
    specific_humidity
        .iter()
        .zip(dp_pa.iter())
        .map(|(q, dp)| q * dp / g)
        .sum()
}

pub fn tropical_cyclone_radius(rmax: f64, v_max: f64, f: f64) -> f64 {
    let t = 1.0e-3_f64;
    rmax * (1.0 + t * v_max / (f * rmax)).min(5.0)
}

pub fn hail_size_energy(ke: f64) -> f64 {
    (ke / (std::f64::consts::PI / 6.0 * 900.0)).powf(1.0 / 3.0)
}

pub fn convective_triggering_temperature(lcl_t: f64, t_env_lcl: f64) -> f64 {
    t_env_lcl - lcl_t
}

pub fn tornado_vortex_tangential_velocity(
    circulation: f64,
    radius: f64,
    core_radius: f64,
) -> f64 {
    if radius <= core_radius {
        circulation * radius / (2.0 * std::f64::consts::PI * core_radius.powi(2))
    } else {
        circulation / (2.0 * std::f64::consts::PI * radius)
    }
}

pub fn lifted_index(t500: f64, t_parcel_500: f64) -> f64 {
    t500 - t_parcel_500
}

pub fn k_index(t850: f64, td850: f64, t500: f64, t700: f64, td700: f64) -> f64 {
    (t850 - t500) + td850 - (t700 - td700)
}

pub fn sweat_index(td850: f64, t850: f64, t500: f64, v850: f64, v500: f64, shear_angle_deg: f64) -> f64 {
    let term1 = 12.0 * td850;
    let term2 = 20.0 * (t850 - t500 - 49.0).max(0.0);
    let term3 = 2.0 * v850;
    let term4 = v500;
    let term5 = 125.0 * (shear_angle_deg.to_radians().sin() + 0.2);
    term1 + term2 + term3 + term4 + term5
}

