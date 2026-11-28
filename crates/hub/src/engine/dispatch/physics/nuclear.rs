//! Dispatch handler for nuclear functions.

use crate::engine::experience::experiment::ParameterValue;
use super::super::params::*;
use crate::domain::common::errors::HubError;
use crate::engine::experience::runner::RunOutput;

fn make_process(p: &[(String, ParameterValue)]) -> Result<crate::domain::physics::nuclear::ProcessType, HubError> {
    let name = get_str(p, "process")?;
    match name {
        "pp_chain" => Ok(crate::domain::physics::nuclear::ProcessType::PPChain),
        "cno_cycle" => Ok(crate::domain::physics::nuclear::ProcessType::CNOCycle),
        "triple_alpha" => Ok(crate::domain::physics::nuclear::ProcessType::TripleAlpha),
        "carbon_burning" => Ok(crate::domain::physics::nuclear::ProcessType::CarbonBurning),
        "neon_burning" => Ok(crate::domain::physics::nuclear::ProcessType::NeonBurning),
        "oxygen_burning" => Ok(crate::domain::physics::nuclear::ProcessType::OxygenBurning),
        "silicon_burning" => Ok(crate::domain::physics::nuclear::ProcessType::SiliconBurning),
        "s_process" => Ok(crate::domain::physics::nuclear::ProcessType::SProcess),
        "r_process" => Ok(crate::domain::physics::nuclear::ProcessType::RProcess),
        "rp_process" => Ok(crate::domain::physics::nuclear::ProcessType::RPProcess),
        _ => Err(HubError::InvalidInput(format!(
            "unknown process type: {name}"
        ))),
    }
}

pub(super) fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<Option<RunOutput>, HubError> {
    match func {
        "activity_becquerel" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::activity_becquerel(get_f(p, "n_atoms")?, get_f(p, "half_life")?),
        )),
        "activity_curie" => Ok(RunOutput::Scalar(crate::domain::physics::nuclear::activity_curie(
            get_f(p, "n_atoms")?,
            get_f(p, "half_life")?,
        ))),
        "alpha_decay_q" => Ok(RunOutput::Scalar(crate::domain::physics::nuclear::alpha_decay_q(
            get_f(p, "parent_mass_mev")?,
            get_f(p, "daughter_mass_mev")?,
            get_f(p, "alpha_mass_mev")?,
        ))),
        "astrophysical_s_factor" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::astrophysical_s_factor(
                get_f(p, "cross_section_barn")?,
                get_f(p, "energy_kev")?,
                get_i(p, "z1")? as u32,
                get_i(p, "z2")? as u32,
                get_f(p, "mu_amu")?,
            ),
        )),
        "bateman_chain" => Ok(RunOutput::Vector(crate::domain::physics::nuclear::bateman_chain(
            get_f(p, "n0")?,
            get_v(p, "lambdas")?,
            get_f(p, "time")?,
        ))),
        "beta_minus_q" => Ok(RunOutput::Scalar(crate::domain::physics::nuclear::beta_minus_q(
            get_f(p, "parent_mass_amu")?,
            get_f(p, "daughter_mass_amu")?,
        ))),
        "beta_plus_q" => Ok(RunOutput::Scalar(crate::domain::physics::nuclear::beta_plus_q(
            get_f(p, "parent_mass_amu")?,
            get_f(p, "daughter_mass_amu")?,
        ))),
        "binding_energy_per_nucleon_semf" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::binding_energy_per_nucleon_semf(
                get_i(p, "z")? as u32,
                get_i(p, "a")? as u32,
            ),
        )),
        "branching_ratio_effective" => Ok(RunOutput::Vector(
            crate::domain::physics::nuclear::branching_ratio_effective(get_v(p, "partial_constants")?),
        )),
        "c12_alpha_rate_estimate" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::c12_alpha_rate_estimate(get_f(p, "temperature_k")?),
        )),
        "cno_cycle_is_dominant" => Ok(RunOutput::Boolean(
            crate::domain::physics::nuclear::cno_cycle_is_dominant(
                get_f(p, "temperature_k")?,
                get_f(p, "metallicity")?,
            ),
        )),
        "core_collapse_min_mass_solar" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::core_collapse_min_mass_solar(),
        )),
        "coulomb_barrier" => Ok(RunOutput::Scalar(crate::domain::physics::nuclear::coulomb_barrier(
            get_i(p, "z1")? as u32,
            get_i(p, "z2")? as u32,
            get_i(p, "a1")? as u32,
            get_i(p, "a2")? as u32,
        ))),
        "decay_chain_equilibrium_time" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::decay_chain_equilibrium_time(
                get_f(p, "lambda_parent")?,
                get_f(p, "lambda_daughter")?,
            ),
        )),
        "decay_constant_from_half_life" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::decay_constant_from_half_life(get_f(p, "half_life")?),
        )),
        "decay_remaining" => Ok(RunOutput::Scalar(crate::domain::physics::nuclear::decay_remaining(
            get_f(p, "n0")?,
            get_f(p, "half_life")?,
            get_f(p, "time")?,
        ))),
        "dose_rate_point_source" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::dose_rate_point_source(
                get_f(p, "activity_bq")?,
                get_f(p, "gamma_constant")?,
                get_f(p, "distance_m")?,
            ),
        )),
        "eddington_luminosity_solar" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::eddington_luminosity_solar(get_f(p, "mass_solar")?),
        )),
        "electron_degeneracy_pressure" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::electron_degeneracy_pressure(get_f(p, "density_kg_m3")?),
        )),
        "fission_barrier_estimate_mev" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::fission_barrier_estimate_mev(
                get_i(p, "z")? as u32,
                get_i(p, "a")? as u32,
            ),
        )),
        "gamow_peak" => Ok(RunOutput::Scalar(crate::domain::physics::nuclear::gamow_peak(
            get_i(p, "z1")? as u32,
            get_i(p, "z2")? as u32,
            get_f(p, "reduced_mass_amu")?,
            get_f(p, "temperature_k")?,
        ))),
        "gamow_window_width" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::gamow_window_width(
                get_i(p, "z1")? as u32,
                get_i(p, "z2")? as u32,
                get_f(p, "reduced_mass_amu")?,
                get_f(p, "temperature_k")?,
            ),
        )),
        "geiger_nuttall" => Ok(RunOutput::Scalar(crate::domain::physics::nuclear::geiger_nuttall(
            get_i(p, "z")? as u32,
            get_f(p, "energy_mev")?,
        ))),
        "half_life_from_constant" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::half_life_from_constant(get_f(p, "decay_constant")?),
        )),
        "iron_peak_binding_energy" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::iron_peak_binding_energy(),
        )),
        "is_doubly_magic" => Ok(RunOutput::Boolean(crate::domain::physics::nuclear::is_doubly_magic(
            get_i(p, "z")? as u32,
            get_i(p, "n")? as u32,
        ))),
        "isospin_z" => Ok(RunOutput::Scalar(crate::domain::physics::nuclear::isospin_z(
            get_i(p, "z")? as u32,
            get_i(p, "a")? as u32,
        ))),
        "jeans_mass_solar" => Ok(RunOutput::Scalar(crate::domain::physics::nuclear::jeans_mass_solar(
            get_f(p, "temperature_k")?,
            get_f(p, "density_kg_m3")?,
        ))),
        "kelvin_helmholtz_timescale_years" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::kelvin_helmholtz_timescale_years(
                get_f(p, "mass_solar")?,
                get_f(p, "radius_solar")?,
                get_f(p, "luminosity_solar")?,
            ),
        )),
        "liquid_drop_fission_parameter" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::liquid_drop_fission_parameter(
                get_i(p, "z")? as u32,
                get_i(p, "a")? as u32,
            ),
        )),
        "luminosity_radius_temperature" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::luminosity_radius_temperature(
                get_f(p, "radius_solar")?,
                get_f(p, "temperature_k")?,
            ),
        )),
        "magic_number_nearest" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::magic_number_nearest(get_i(p, "n")? as u32) as f64,
        )),
        "maxwell_averaged_velocity" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::maxwell_averaged_velocity(
                get_f(p, "temperature_k")?,
                get_f(p, "mu_amu")?,
            ),
        )),
        "mean_lifetime" => Ok(RunOutput::Scalar(crate::domain::physics::nuclear::mean_lifetime(
            get_f(p, "half_life")?,
        ))),
        "neutron_capture_rate_estimate" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::neutron_capture_rate_estimate(
                get_f(p, "neutron_density_per_cm3")?,
                get_f(p, "cross_section_barn")?,
                get_f(p, "velocity_cm_s")?,
            ),
        )),
        "neutron_drip_density" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::neutron_drip_density(),
        )),
        "neutron_drip_line_a" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::neutron_drip_line_a(get_i(p, "z")? as u32) as f64,
        )),
        "neutron_excess" => Ok(RunOutput::Scalar(crate::domain::physics::nuclear::neutron_excess(
            get_i(p, "z")? as u32,
            get_i(p, "a")? as u32,
        ) as f64)),
        "neutron_star_radius_km" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::neutron_star_radius_km(get_f(p, "mass_solar")?),
        )),
        "nuclear_density_kg_m3" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::nuclear_density_kg_m3(),
        )),
        "nuclear_radius_fm" => Ok(RunOutput::Scalar(crate::domain::physics::nuclear::nuclear_radius_fm(
            get_i(p, "a")? as u32,
        ))),
        "nuclear_reaction_lifetime" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::nuclear_reaction_lifetime(
                get_f(p, "cross_section_barn")?,
                get_f(p, "number_density_per_cm3")?,
                get_f(p, "velocity_cm_s")?,
            ),
        )),
        "nuclear_skin_thickness_fm" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::nuclear_skin_thickness_fm(
                get_i(p, "z")? as u32,
                get_i(p, "a")? as u32,
            ),
        )),
        "nuclear_statistical_equilibrium_temp" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::nuclear_statistical_equilibrium_temp(),
        )),
        "nuclear_timescale_years" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::nuclear_timescale_years(
                get_f(p, "mass_solar")?,
                get_f(p, "luminosity_solar")?,
                get_f(p, "efficiency")?,
            ),
        )),
        "penetration_factor" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::penetration_factor(
                get_i(p, "z1")? as u32,
                get_i(p, "z2")? as u32,
                get_f(p, "energy_kev")?,
                get_f(p, "mu_amu")?,
            ),
        )),
        "pp_chain_branches" => {
            let r = crate::domain::physics::nuclear::pp_chain_branches(get_f(p, "temperature_k")?);
            Ok(RunOutput::Triple(r.0, r.1, r.2))
        }
        "pp_rate_estimate" => Ok(RunOutput::Scalar(crate::domain::physics::nuclear::pp_rate_estimate(
            get_f(p, "temperature_k")?,
            get_f(p, "density_g_cm3")?,
            get_f(p, "x_h")?,
        ))),
        "proton_drip_line_a" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::proton_drip_line_a(get_i(p, "z")? as u32) as f64,
        )),
        "r_process_waiting_point_z" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::r_process_waiting_point_z(
                get_f(p, "neutron_separation_energy_mev")?,
                get_f(p, "temperature_gk")?,
            ),
        )),
        "radioactive_dating_age" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::radioactive_dating_age(
                get_f(p, "ratio_daughter_parent")?,
                get_f(p, "half_life")?,
            ),
        )),
        "reaction_mean_free_path" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::reaction_mean_free_path(
                get_f(p, "cross_section_barn")?,
                get_f(p, "number_density_per_cm3")?,
            ),
        )),
        "reduced_mass_amu" => Ok(RunOutput::Scalar(crate::domain::physics::nuclear::reduced_mass_amu(
            get_f(p, "m1")?,
            get_f(p, "m2")?,
        ))),
        "s_process_neutron_exposure" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::s_process_neutron_exposure(
                get_f(p, "tau")?,
                get_f(p, "sigma_times_flux")?,
            ),
        )),
        "schwarzschild_radius_km" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::schwarzschild_radius_km(get_f(p, "mass_solar")?),
        )),
        "secular_equilibrium_activity" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::secular_equilibrium_activity(get_f(p, "parent_activity")?),
        )),
        "semi_empirical_mass" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::semi_empirical_mass(
                get_i(p, "z")? as u32,
                get_i(p, "a")? as u32,
            ),
        )),
        "separation_energy_alpha" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::separation_energy_alpha(
                get_i(p, "z")? as u32,
                get_i(p, "a")? as u32,
            ),
        )),
        "separation_energy_neutron" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::separation_energy_neutron(
                get_i(p, "z")? as u32,
                get_i(p, "a")? as u32,
            ),
        )),
        "separation_energy_proton" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::separation_energy_proton(
                get_i(p, "z")? as u32,
                get_i(p, "a")? as u32,
            ),
        )),
        "sommerfeld_parameter" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::sommerfeld_parameter(
                get_i(p, "z1")? as u32,
                get_i(p, "z2")? as u32,
                get_f(p, "energy_kev")?,
                get_f(p, "mu_amu")?,
            ),
        )),
        "specific_activity" => Ok(RunOutput::Scalar(crate::domain::physics::nuclear::specific_activity(
            get_f(p, "decay_constant")?,
            get_f(p, "molar_mass")?,
        ))),
        "stellar_wind_mass_loss" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::stellar_wind_mass_loss(
                get_f(p, "luminosity_solar")?,
                get_f(p, "escape_velocity_km_s")?,
            ),
        )),
        "thermonuclear_rate" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::thermonuclear_rate(
                get_f(p, "s_factor_kev_barn")?,
                get_i(p, "z1")? as u32,
                get_i(p, "z2")? as u32,
                get_f(p, "mu_amu")?,
                get_f(p, "temperature_k")?,
            ),
        )),
        "tolman_oppenheimer_volkoff_limit" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::tolman_oppenheimer_volkoff_limit(),
        )),
        "transient_equilibrium_ratio" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::transient_equilibrium_ratio(
                get_f(p, "lambda_parent")?,
                get_f(p, "lambda_daughter")?,
            ),
        )),
        "triple_alpha_rate_estimate" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::triple_alpha_rate_estimate(
                get_f(p, "temperature_k")?,
                get_f(p, "density_g_cm3")?,
                get_f(p, "y_he")?,
            ),
        )),
        "valley_of_stability_z" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::valley_of_stability_z(get_i(p, "a")? as u32),
        )),
        "weizsacker_mass_excess_mev" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::weizsacker_mass_excess_mev(
                get_i(p, "z")? as u32,
                get_i(p, "a")? as u32,
            ),
        )),
        "white_dwarf_radius_km" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::white_dwarf_radius_km(get_f(p, "mass_solar")?),
        )),
        "active_processes" => {
            let r = crate::domain::physics::nuclear::active_processes(get_f(p, "temperature_k")?);
            Ok(RunOutput::Text(
                r.iter()
                    .map(|pt: &crate::domain::physics::nuclear::ProcessType| pt.to_string())
                    .collect::<Vec<_>>()
                    .join(", "),
            ))
        }
        "chandrasekhar_limit" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::chandrasekhar_limit(),
        )),
        "dominant_process_at" => {
            let r = crate::domain::physics::nuclear::dominant_process_at(get_f(p, "temperature_k")?);
            Ok(RunOutput::Text(
                r.map_or_else(|| "none".to_string(), |pt: crate::domain::physics::nuclear::ProcessType| pt.to_string()),
            ))
        }
        "process_fuel" => {
            let pt = make_process(p)?;
            Ok(RunOutput::Text(
                crate::domain::physics::nuclear::process_fuel(&pt).to_string(),
            ))
        }
        "process_product" => {
            let pt = make_process(p)?;
            Ok(RunOutput::Text(
                crate::domain::physics::nuclear::process_product(&pt).to_string(),
            ))
        }
        "process_timescale_years" => {
            let pt = make_process(p)?;
            Ok(RunOutput::Scalar(
                crate::domain::physics::nuclear::process_timescale_years(&pt, get_f(p, "mass_solar")?),
            ))
        }
        "cross_section_barn_to_si" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::cross_section_barn_to_si(get_f(p, "sigma_barn")?),
        )),
        "nuclear_radius_fermi" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::nuclear_radius_fermi(get_i(p, "a")? as u32),
        )),
        "nuclear_volume" => Ok(RunOutput::Scalar(crate::domain::physics::nuclear::nuclear_volume(
            get_i(p, "a")? as u32,
        ))),
        "q_value_to_joules" => Ok(RunOutput::Scalar(crate::domain::physics::nuclear::q_value_to_joules(
            get_f(p, "q_mev")?,
        ))),
        "geometric_cross_section" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::geometric_cross_section(
                get_i(p, "a1")? as u32,
                get_i(p, "a2")? as u32,
            ),
        )),
        "geometric_cross_section_barn" => Ok(RunOutput::Scalar(
            crate::domain::physics::nuclear::geometric_cross_section_barn(
                get_i(p, "a1")? as u32,
                get_i(p, "a2")? as u32,
            ),
        )),
        _ => return Ok(None),
    }
    .map(Some)
}
