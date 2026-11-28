//! Dispatch handler for ocean coupling functions.

use crate::engine::experience::experiment::ParameterValue;
use super::super::params::*;
use crate::domain::common::errors::HubError;
use crate::engine::experience::runner::RunOutput;

pub(super) fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<Option<RunOutput>, HubError> {
    match func {
        "thermocline_temperature" => Ok(RunOutput::Scalar(crate::domain::meteorology::ocean::thermocline_temperature(
            get_f(p,"depth")?,get_f(p,"scale_depth")?,get_f(p,"deep")?,get_f(p,"surface_excess")?,
        ))),
        "seawater_density" => Ok(RunOutput::Scalar(crate::domain::meteorology::ocean::seawater_density(
            get_f(p, "t")?,
            get_f(p, "s")?,
        ))),
        "sound_speed" => Ok(RunOutput::Scalar(crate::domain::meteorology::ocean::sound_speed(
            get_f(p, "t")?,
            get_f(p, "s")?,
            get_f(p, "d")?,
        ))),
        "sea_level_rise_thermal" => Ok(RunOutput::Scalar(crate::domain::meteorology::ocean::sea_level_rise_thermal(
            get_f(p, "alpha")?,
            get_f(p, "delta_t")?,
            get_f(p, "d")?,
        ))),
        "henry_solubility" => Ok(RunOutput::Scalar(crate::domain::meteorology::ocean::henry_solubility(
            get_f(p, "kh")?,
            get_f(p, "t")?,
            get_f(p, "delta_h")?,
        ))),
        _ => return Ok(None),
    }
    .map(Some)
}
