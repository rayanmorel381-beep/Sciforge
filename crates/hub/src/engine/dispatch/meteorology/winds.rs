//! Dispatch handler for wind dynamics functions.

use crate::engine::experience::experiment::ParameterValue;
use super::super::params::*;
use crate::domain::common::errors::HubError;
use crate::engine::experience::runner::RunOutput;

pub(super) fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<Option<RunOutput>, HubError> {
    match func {
        "horizontal_wind_from_knots" => {
            let (east,north) = crate::domain::meteorology::winds::horizontal_wind_from_knots(
                get_f(p,"direction_from_deg")?,get_f(p,"knots")?,
            );
            Ok(RunOutput::Pair(east,north))
        }
        "beaufort_to_m_s" => Ok(RunOutput::Scalar(crate::domain::meteorology::winds::beaufort_to_m_s(get_f(
            p, "b",
        )?))),
        "wind_chill" => Ok(RunOutput::Scalar(crate::domain::meteorology::winds::wind_chill(
            get_f(p, "t")?,
            get_f(p, "v")?,
        ))),
        _ => return Ok(None),
    }
    .map(Some)
}
