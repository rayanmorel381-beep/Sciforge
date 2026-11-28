//! Dispatch handler for glaciology functions.

use crate::engine::experience::experiment::ParameterValue;
use super::super::params::*;
use crate::domain::common::errors::HubError;
use crate::engine::experience::runner::RunOutput;

pub(super) fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<Option<RunOutput>, HubError> {
    match func {
        "surface_mass_balance" => Ok(RunOutput::Scalar(crate::domain::geology::glaciology::surface_mass_balance(get_f(p,"accumulation")?,get_f(p,"ablation")?))),
        "glen_strain_rate" => Ok(RunOutput::Scalar(crate::domain::geology::glaciology::glen_strain_rate(
            get_f(p, "a")?,
            get_f(p, "tau")?,
            get_f(p, "n")?,
        ))),
        "shallow_ice_velocity" => Ok(RunOutput::Scalar(crate::domain::geology::glaciology::shallow_ice_velocity(
            get_f(p, "a")?,
            get_f(p, "n")?,
            get_f(p, "rho")?,
            get_f(p, "g")?,
            get_f(p, "alpha")?,
            get_f(p, "h")?,
        ))),
        "ice_viscosity" => Ok(RunOutput::Scalar(crate::domain::geology::glaciology::ice_viscosity(
            get_f(p, "a")?,
            get_f(p, "tau")?,
            get_f(p, "n")?,
        ))),
        "glacial_bed_erosion" => Ok(RunOutput::Scalar(crate::domain::geology::glaciology::glacial_bed_erosion(
            get_f(p, "kg")?,
            get_f(p, "vb")?,
            get_f(p, "l")?,
        ))),
        _ => return Ok(None),
    }.map(Some)
}
