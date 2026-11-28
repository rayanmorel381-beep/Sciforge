//! Dispatch handler for atmospheric dynamics functions.

use crate::engine::experience::experiment::ParameterValue;
use super::super::params::*;
use crate::domain::common::errors::HubError;
use crate::engine::experience::runner::RunOutput;

pub(super) fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<Option<RunOutput>, HubError> {
    match func {
        "coriolis_parameter" => Ok(RunOutput::Scalar(crate::domain::meteorology::dynamics::coriolis_parameter(
            get_f(p, "latitude")?,
            get_f(p, "omega")?,
        ))),
        "geostrophic_wind" => {
            let r = crate::domain::meteorology::dynamics::geostrophic_wind(
                get_f(p, "dp_dx")?,
                get_f(p, "dp_dy")?,
                get_f(p, "rho")?,
                get_f(p, "f")?,
            );
            Ok(RunOutput::Pair(r.0, r.1))
        }
        "rossby_number" => Ok(RunOutput::Scalar(crate::domain::meteorology::dynamics::rossby_number(
            get_f(p, "u")?,
            get_f(p, "l")?,
            get_f(p, "f")?,
        ))),
        "rossby_wave_speed" => Ok(RunOutput::Scalar(crate::domain::meteorology::dynamics::rossby_wave_speed(
            get_f(p, "beta")?,
            get_f(p, "k")?,
        ))),
        "thermal_wind" => Ok(RunOutput::Scalar(crate::domain::meteorology::dynamics::thermal_wind(
            get_f(p, "f")?,
            get_f(p, "delta_t")?,
            get_f(p, "delta_x")?,
            get_f(p, "t_mean")?,
        ))),
        "potential_vorticity" => Ok(RunOutput::Scalar(crate::domain::meteorology::dynamics::potential_vorticity(
            get_f(p, "f")?,
            get_f(p, "dtheta_dp")?,
        ))),
        "ekman_depth" => Ok(RunOutput::Scalar(crate::domain::meteorology::dynamics::ekman_depth(
            get_f(p, "nu")?,
            get_f(p, "f")?,
        ))),
        "richardson_number" => Ok(RunOutput::Scalar(crate::domain::meteorology::dynamics::richardson_number(
            get_f(p, "n2")?,
            get_f(p, "du_dz")?,
        ))),
        "rossby_deformation_radius" => Ok(RunOutput::Scalar(
            crate::domain::meteorology::dynamics::rossby_deformation_radius(
                get_f(p, "n")?,
                get_f(p, "h")?,
                get_f(p, "f")?,
            ),
        )),
        "cyclone_gradient_wind" => Ok(RunOutput::Scalar(crate::domain::meteorology::dynamics::cyclone_gradient_wind(
            get_f(p, "r")?,
            get_f(p, "f")?,
            get_f(p, "dp_dr")?,
            get_f(p, "rho")?,
        ))),
        _ => return Ok(None),
    }
    .map(Some)
}
