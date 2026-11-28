//! Dispatch handler for storm dynamics functions.

use crate::engine::experience::experiment::ParameterValue;
use super::super::params::*;
use crate::domain::common::errors::HubError;
use crate::engine::experience::runner::RunOutput;

pub(super) fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<Option<RunOutput>, HubError> {
    match func {
        "potential_intensity" => Ok(RunOutput::Scalar(crate::domain::meteorology::storms::potential_intensity(
            get_f(p, "ck")?,
            get_f(p, "cd")?,
            get_f(p, "eta")?,
            get_f(p, "delta_k")?,
        ))),
        "cape" => Ok(RunOutput::Scalar(crate::domain::meteorology::storms::cape(
            get_f(p, "t_parcel")?,
            get_f(p, "t_env")?,
            get_f(p, "g")?,
            get_f(p, "dz")?,
        ))),
        "fujita_scale" => Ok(RunOutput::Scalar(
            crate::domain::meteorology::storms::fujita_scale(get_f(p, "v")?) as f64,
        )),
        _ => return Ok(None),
    }
    .map(Some)
}
