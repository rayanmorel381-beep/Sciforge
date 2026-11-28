//! Dispatch handler for erosion functions.

use crate::engine::experience::experiment::ParameterValue;
use super::super::params::*;
use crate::domain::common::errors::HubError;
use crate::engine::experience::runner::RunOutput;

pub(super) fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<Option<RunOutput>, HubError> {
    match func {
        "fluvial_erosion_rate" => Ok(RunOutput::Scalar(crate::domain::geology::erosion::fluvial_erosion_rate(
            get_f(p, "k")?,
            get_f(p, "p")?,
            get_f(p, "alpha")?,
            get_f(p, "vc")?,
        ))),
        "chemical_weathering_rate" => {
            Ok(RunOutput::Scalar(crate::domain::geology::erosion::chemical_weathering_rate(
                get_f(p, "a")?,
                get_f(p, "ea")?,
                get_f(p, "t")?,
                get_f(p, "p")?,
            )))
        }
        "frost_weathering_rate" => Ok(RunOutput::Scalar(crate::domain::geology::erosion::frost_weathering_rate(
            get_f(p, "n_ft")?,
            get_f(p, "phi")?,
        ))),
        "wind_erosion_threshold" => Ok(RunOutput::Scalar(crate::domain::geology::erosion::wind_erosion_threshold(
            get_f(p, "rho_p")?,
            get_f(p, "rho_a")?,
            get_f(p, "g")?,
            get_f(p, "d")?,
        ))),
        "volcanic_explosivity_index" => Ok(RunOutput::Scalar(
            crate::domain::geology::erosion::volcanic_explosivity_index(get_f(p, "volume_km3")?) as f64,
        )),
        _ => return Ok(None),
    }.map(Some)
}
