//! Dispatch handler for impact mechanics functions.

use crate::engine::experience::experiment::ParameterValue;
use super::super::params::*;
use crate::domain::common::errors::HubError;
use crate::engine::experience::runner::RunOutput;

pub(super) fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<Option<RunOutput>, HubError> {
    match func {
        "crater_diameter" => Ok(RunOutput::Scalar(crate::domain::astronomy::impacts::crater_diameter(
            get_f(p, "rho_i")?,
            get_f(p, "d_p")?,
            get_f(p, "v")?,
            get_f(p, "g")?,
            get_f(p, "rho_t")?,
        ))),
        "fireball_radius" => Ok(RunOutput::Scalar(crate::domain::astronomy::impacts::fireball_radius(get_f(
            p, "e_kt",
        )?))),
        "ejecta_volume" => Ok(RunOutput::Scalar(crate::domain::astronomy::impacts::ejecta_volume(
            get_f(p, "d")?,
            get_f(p, "depth")?,
        ))),
        "impact_velocity" => Ok(RunOutput::Scalar(crate::domain::astronomy::impacts::impact_velocity(
            get_f(p, "v_inf")?,
            get_f(p, "v_esc")?,
        ))),
        "ejecta_escape_fraction" => Ok(RunOutput::Scalar(crate::domain::astronomy::impacts::ejecta_escape_fraction(
            get_f(p, "v_esc")?,
            get_f(p, "v_ejecta")?,
        ))),
        _ => return Ok(None),
    }
    .map(Some)
}
