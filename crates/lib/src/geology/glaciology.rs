pub fn glen_strain_rate(a: f64, tau: f64, n: f64) -> f64 {
    a * tau.powf(n)
}

pub fn shallow_ice_velocity(a: f64, n: f64, rho: f64, g: f64, alpha: f64, h: f64) -> f64 {
    (2.0 * a / (n + 1.0)) * (rho * g * alpha.sin()).powf(n) * h.powf(n + 1.0)
}

pub fn ice_viscosity(a: f64, tau: f64, n: f64) -> f64 {
    1.0 / (2.0 * a * tau.powf(n - 1.0))
}

pub fn glacial_bed_erosion(kg: f64, vb: f64, l: f64) -> f64 {
    kg * vb.powf(l)
}

pub fn surface_mass_balance(accumulation: f64, ablation: f64) -> f64 {
    accumulation - ablation
}

pub fn equilibrium_line_altitude(t_lapse: f64, precip: f64, t_ref: f64) -> f64 {
    (t_ref - precip / t_lapse).max(0.0)
}

pub fn ice_thickness_steady_state(
    accumulation_rate: f64,
    a_flow: f64,
    n: f64,
    rho: f64,
    g: f64,
    slope: f64,
) -> f64 {
    let exponent = 1.0 / (n + 2.0);
    ((accumulation_rate * (n + 2.0))
        / (2.0 * a_flow * (rho * g * slope).powf(n)))
        .powf(exponent)
}

pub fn basal_melting_rate(
    geothermal_flux: f64,
    frictional_heat: f64,
    conductive_flux: f64,
    rho_ice: f64,
    latent_heat: f64,
) -> f64 {
    (geothermal_flux + frictional_heat - conductive_flux) / (rho_ice * latent_heat)
}

pub fn englacial_temperature(
    t_surface: f64,
    geothermal_gradient: f64,
    depth: f64,
) -> f64 {
    t_surface + geothermal_gradient * depth
}

pub fn isostatic_rebound_rate(
    ice_mass_change: f64,
    mantle_viscosity: f64,
    relaxation_time: f64,
) -> f64 {
    ice_mass_change / (mantle_viscosity * relaxation_time)
}

pub fn calving_rate(water_depth: f64, k_calv: f64) -> f64 {
    k_calv * water_depth
}

pub fn glacier_length_response_time(
    h_terminus: f64,
    b_gradient: f64,
) -> f64 {
    h_terminus / b_gradient.abs()
}

pub fn ice_discharge(width: f64, h: f64, v: f64) -> f64 {
    width * h * v
}

pub fn volumetric_strain_rate(
    eps_xx: f64,
    eps_yy: f64,
    eps_zz: f64,
) -> f64 {
    eps_xx + eps_yy + eps_zz
}

pub fn creep_closure_rate(
    a: f64,
    n: f64,
    delta_p: f64,
    tunnel_radius: f64,
) -> f64 {
    2.0 * a * (delta_p / (3.0_f64.sqrt())).powf(n) / (n * tunnel_radius)
}
