pub fn fourier_law_heat_flux(
    thermal_conductivity_w_per_m_k: f64,
    temperature_gradient_k_per_m: f64,
) -> f64 {
    -thermal_conductivity_w_per_m_k * temperature_gradient_k_per_m
}

pub fn one_d_steady_conduction(
    thermal_conductivity_w_per_m_k: f64,
    area_m2: f64,
    delta_t_k: f64,
    thickness_m: f64,
) -> f64 {
    thermal_conductivity_w_per_m_k * area_m2 * delta_t_k / thickness_m
}

pub fn thermal_diffusivity(
    thermal_conductivity_w_per_m_k: f64,
    density_kg_per_m3: f64,
    specific_heat_j_per_kg_k: f64,
) -> f64 {
    thermal_conductivity_w_per_m_k / (density_kg_per_m3 * specific_heat_j_per_kg_k)
}

pub fn biot_number(
    convective_coefficient_w_per_m2_k: f64,
    characteristic_length_m: f64,
    thermal_conductivity_w_per_m_k: f64,
) -> f64 {
    convective_coefficient_w_per_m2_k * characteristic_length_m / thermal_conductivity_w_per_m_k
}

pub fn fourier_number(
    thermal_diffusivity_m2_per_s: f64,
    time_s: f64,
    characteristic_length_m: f64,
) -> f64 {
    thermal_diffusivity_m2_per_s * time_s / (characteristic_length_m * characteristic_length_m)
}

pub fn series_thermal_resistance(thicknesses_m: &[f64], conductivities_w_per_m_k: &[f64]) -> f64 {
    thicknesses_m
        .iter()
        .zip(conductivities_w_per_m_k.iter())
        .map(|(l, k)| l / k)
        .sum()
}

pub fn newton_cooling(h: f64, area: f64, t_surface: f64, t_fluid: f64) -> f64 {
    h * area * (t_surface - t_fluid)
}

pub fn radiation_heat_transfer(
    emissivity: f64,
    area: f64,
    t_hot: f64,
    t_cold: f64,
) -> f64 {
    const SIGMA: f64 = 5.670_374_419e-8;
    emissivity * SIGMA * area * (t_hot.powi(4) - t_cold.powi(4))
}

pub fn fin_efficiency_rectangular(m: f64, length: f64) -> f64 {
    (m * length).tanh() / (m * length)
}

pub fn fin_parameter_m(h: f64, perimeter: f64, k: f64, area_cross: f64) -> f64 {
    (h * perimeter / (k * area_cross)).sqrt()
}

pub fn nusselt_forced_cylinder(reynolds: f64, prandtl: f64) -> f64 {
    0.3 + (0.62 * reynolds.powf(0.5) * prandtl.powf(1.0 / 3.0))
        / (1.0 + (0.4 / prandtl).powf(2.0 / 3.0)).powf(0.25)
        * (1.0 + (reynolds / 282_000.0).powf(5.0 / 8.0)).powf(4.0 / 5.0)
}

pub fn nusselt_natural_vertical_plate(rayleigh: f64) -> f64 {
    if rayleigh < 1.0e9 {
        0.68 + 0.670 * rayleigh.powf(0.25) / (1.0 + (0.492 / 0.71_f64).powf(9.0 / 16.0)).powf(4.0 / 9.0)
    } else {
        (0.825 + 0.387 * rayleigh.powf(1.0 / 6.0) / (1.0 + (0.492 / 0.71_f64).powf(9.0 / 16.0)).powf(8.0 / 27.0)).powi(2)
    }
}

pub fn rayleigh_number(
    g: f64,
    beta: f64,
    delta_t: f64,
    length: f64,
    nu: f64,
    alpha: f64,
) -> f64 {
    g * beta * delta_t * length.powi(3) / (nu * alpha)
}

pub fn thermal_contact_resistance(r_contact: f64, area: f64) -> f64 {
    r_contact / area
}

pub fn lumped_capacitance_temperature(
    t_initial: f64,
    t_ambient: f64,
    time: f64,
    h: f64,
    area: f64,
    volume: f64,
    density: f64,
    specific_heat: f64,
) -> f64 {
    let tau = density * volume * specific_heat / (h * area);
    t_ambient + (t_initial - t_ambient) * (-time / tau).exp()
}

pub fn parallel_thermal_resistance(conductances: &[f64]) -> f64 {
    let total_conductance: f64 = conductances.iter().sum();
    if total_conductance == 0.0 {
        return f64::INFINITY;
    }
    1.0 / total_conductance
}

