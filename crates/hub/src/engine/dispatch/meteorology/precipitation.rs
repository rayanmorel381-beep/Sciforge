//! Dispatch handler for precipitation functions.

use crate::engine::experience::experiment::ParameterValue;
use super::super::params::*;
use crate::domain::common::errors::HubError;
use crate::engine::experience::runner::RunOutput;

pub(super) fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<Option<RunOutput>, HubError> {
    match func {
        "accumulated_precipitation" => {
            let total = crate::domain::meteorology::precipitation::accumulated_precipitation(get_v(p, "depths")?)
                .ok_or_else(|| HubError::InvalidInput("expected finite nonnegative interval depths".into()))?;
            Ok(RunOutput::Scalar(total))
        }
        "triangular_rain_depth" => {
            let start = get_f(p,"start")?;
            let end = get_f(p,"end")?;
            let width = get_f(p,"half_width")?;
            let peak = get_f(p,"peak_rate")?;
            if width <= 0. || peak < 0. || end < start { return Err(HubError::InvalidInput("invalid rain pulse or interval".into())); }
            Ok(RunOutput::Scalar(crate::domain::meteorology::precipitation::triangular_rain_depth(
                start,end,get_f(p,"peak_hour")?,width,peak,
            )))
        }
        "rain_rate_marshall_palmer" => Ok(RunOutput::Scalar(
            crate::domain::meteorology::precipitation::rain_rate_marshall_palmer(get_f(p, "z")?),
        )),
        "radar_reflectivity_dbz" => {
            let rate = get_f(p, "rain_rate")?;
            if !rate.is_finite() || rate <= 0.0 {
                return Err(HubError::InvalidInput("positive rain rate required for dBZ".into()));
            }
            Ok(RunOutput::Scalar(10. * crate::domain::meteorology::precipitation::radar_reflectivity(rate).log10()))
        },
        "radar_reflectivity" => Ok(RunOutput::Scalar(crate::domain::meteorology::precipitation::radar_reflectivity(
            get_f(p, "rain_rate")?,
        ))),
        "terminal_velocity_raindrop" => Ok(RunOutput::Scalar(
            crate::domain::meteorology::precipitation::terminal_velocity_raindrop(get_f(p, "diameter_mm")?),
        )),
        "thornthwaite_pet" => Ok(RunOutput::Scalar(crate::domain::meteorology::precipitation::thornthwaite_pet(
            get_f(p, "t_mean")?,
            get_f(p, "heat_index")?,
            get_f(p, "day_length_hours")?,
        ))),
        "penman_evaporation" => Ok(RunOutput::Scalar(crate::domain::meteorology::precipitation::penman_evaporation(
            get_f(p, "delta")?,
            get_f(p, "rn")?,
            get_f(p, "gamma")?,
            get_f(p, "ea")?,
            get_f(p, "u")?,
        ))),
        "intensity_duration_frequency" => Ok(RunOutput::Scalar(
            crate::domain::meteorology::precipitation::intensity_duration_frequency(
                get_f(p, "a")?,
                get_f(p, "b")?,
                get_f(p, "duration")?,
                get_f(p, "return_period")?,
            ),
        )),
        "scs_curve_number_runoff" => Ok(RunOutput::Scalar(
            crate::domain::meteorology::precipitation::scs_curve_number_runoff(get_f(p, "p")?, get_f(p, "cn")?),
        )),
        "rational_method_runoff" => Ok(RunOutput::Scalar(
            crate::domain::meteorology::precipitation::rational_method_runoff(
                get_f(p, "c")?,
                get_f(p, "i")?,
                get_f(p, "a")?,
            ),
        )),
        "unit_hydrograph_peak" => Ok(RunOutput::Scalar(
            crate::domain::meteorology::precipitation::unit_hydrograph_peak(get_f(p, "a")?, get_f(p, "tp")?),
        )),
        "antecedent_precipitation_index" => Ok(RunOutput::Scalar(
            crate::domain::meteorology::precipitation::antecedent_precipitation_index(
                get_f(p, "prev_api")?,
                get_f(p, "rainfall")?,
                get_f(p, "k")?,
            ),
        )),
        _ => return Ok(None),
    }
    .map(Some)
}
