//! Dispatch handler for hydrology functions.

use crate::engine::experience::experiment::ParameterValue;
use super::super::params::*;
use crate::domain::common::errors::HubError;
use crate::engine::experience::runner::RunOutput;

pub(super) fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<Option<RunOutput>, HubError> {
    match func {
        "rectangular_channel_discharge" => Ok(RunOutput::Scalar(crate::domain::geology::hydrology::rectangular_channel_discharge(
            get_f(p,"width")?,get_f(p,"depth")?,get_f(p,"slope")?,get_f(p,"roughness")?,
        ))),
        "manning_velocity" => Ok(RunOutput::Scalar(crate::domain::geology::hydrology::manning_velocity(
            get_f(p, "n")?,
            get_f(p, "rh")?,
            get_f(p, "s")?,
        ))),
        "chezy_velocity" => Ok(RunOutput::Scalar(crate::domain::geology::hydrology::chezy_velocity(
            get_f(p, "c")?,
            get_f(p, "rh")?,
            get_f(p, "s")?,
        ))),
        "froude_number" => Ok(RunOutput::Scalar(crate::domain::geology::hydrology::froude_number(
            get_f(p, "v")?,
            get_f(p, "g")?,
            get_f(p, "d")?,
        ))),
        "reynolds_number" => Ok(RunOutput::Scalar(crate::domain::geology::hydrology::reynolds_number(
            get_f(p, "v")?,
            get_f(p, "d")?,
            get_f(p, "nu")?,
        ))),
        "stream_power" => Ok(RunOutput::Scalar(crate::domain::geology::hydrology::stream_power(
            get_f(p, "rho")?,
            get_f(p, "g")?,
            get_f(p, "q")?,
            get_f(p, "s")?,
        ))),
        "hjulstrom_erosion_threshold" => Ok(RunOutput::Scalar(
            crate::domain::geology::hydrology::hjulstrom_erosion_threshold(get_f(p, "d_grain")?),
        )),
        _ => return Ok(None),
    }.map(Some)
}
