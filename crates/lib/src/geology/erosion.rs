use crate::constants::R_GAS;

pub fn fluvial_erosion_rate(k: f64, p: f64, alpha: f64, vc: f64) -> f64 {
    k * p.powf(1.5) * alpha.tan() * (1.0 - vc)
}

pub fn chemical_weathering_rate(a: f64, ea: f64, t: f64, p: f64) -> f64 {
    a * (-ea / (R_GAS * t)).exp() * p.powf(0.65)
}

pub fn frost_weathering_rate(n_ft: f64, phi: f64) -> f64 {
    0.001 * n_ft * phi
}

pub fn wind_erosion_threshold(rho_p: f64, rho_a: f64, g: f64, d: f64) -> f64 {
    0.1 * ((rho_p - rho_a) * g * d / rho_a).sqrt()
}

pub fn volcanic_explosivity_index(volume_km3: f64) -> u8 {
    if volume_km3 < 1.0e-5 {
        return 0;
    }
    if volume_km3 < 1.0e-4 {
        return 1;
    }
    if volume_km3 < 1.0e-3 {
        return 2;
    }
    if volume_km3 < 1.0e-2 {
        return 3;
    }
    if volume_km3 < 1.0e-1 {
        return 4;
    }
    if volume_km3 < 1.0 {
        return 5;
    }
    if volume_km3 < 10.0 {
        return 6;
    }
    if volume_km3 < 100.0 {
        return 7;
    }
    8
}

pub fn usle_soil_loss(r: f64, k: f64, ls: f64, c: f64, p: f64) -> f64 {
    r * k * ls * c * p
}

pub fn stream_incision_rate(k_e: f64, a: f64, m: f64, s: f64, n: f64) -> f64 {
    k_e * a.powf(m) * s.powf(n)
}

pub fn bagnold_sand_transport(rho_a: f64, d: f64, d_ref: f64, u_star: f64, u_threshold: f64) -> f64 {
    if u_star <= u_threshold {
        return 0.0;
    }
    let c_b = 1.5;
    c_b * (rho_a / 9.81_f64.sqrt()) * (d / d_ref).sqrt() * (u_star - u_threshold) * u_star.powi(2)
}

pub fn regolith_production_rate(p0: f64, k_r: f64, h: f64) -> f64 {
    p0 * (-k_r * h).exp()
}

pub fn hillslope_diffusion(d_s: f64, curvature: f64) -> f64 {
    d_s * curvature
}

pub fn debris_flow_runout(volume: f64, slope_deg: f64) -> f64 {
    20.0 * volume.powf(0.3) * slope_deg.to_radians().tan().powf(-0.5)
}

pub fn mass_wasting_factor(cohesion: f64, rho: f64, g: f64, depth: f64, phi: f64, slope: f64) -> f64 {
    (cohesion + rho * g * depth * phi.tan()) / (rho * g * depth * slope.sin())
}

pub fn rill_erosion_rate(k_r: f64, tau: f64, tau_c: f64) -> f64 {
    if tau <= tau_c {
        return 0.0;
    }
    k_r * (tau - tau_c)
}

