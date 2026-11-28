//! Dispatch handler for radiation transfer functions.

use crate::engine::experience::experiment::ParameterValue;
use super::super::params::*;
use crate::domain::common::errors::HubError;
use crate::engine::experience::runner::RunOutput;

pub(super) fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<Option<RunOutput>, HubError> {
    match func {
        "stefan_boltzmann_flux" => Ok(RunOutput::Scalar(crate::domain::meteorology::radiation::stefan_boltzmann_flux(
            get_f(p, "t")?,
        ))),
        "solar_constant" => Ok(RunOutput::Scalar(crate::domain::meteorology::radiation::solar_constant())),
        "albedo_reflected" => Ok(RunOutput::Scalar(crate::domain::meteorology::radiation::albedo_reflected(
            get_f(p, "solar_flux")?,
            get_f(p, "albedo")?,
        ))),
        "effective_temperature" => Ok(RunOutput::Scalar(crate::domain::meteorology::radiation::effective_temperature(
            get_f(p, "solar_flux")?,
            get_f(p, "albedo")?,
        ))),
        "greenhouse_effect" => Ok(RunOutput::Scalar(crate::domain::meteorology::radiation::greenhouse_effect(
            get_f(p, "t_surface")?,
            get_f(p, "t_effective")?,
        ))),
        "optical_depth" => Ok(RunOutput::Scalar(crate::domain::meteorology::radiation::optical_depth(
            get_f(p, "absorption_coeff")?,
            get_f(p, "path_length")?,
        ))),
        "beer_lambert" => Ok(RunOutput::Scalar(crate::domain::meteorology::radiation::beer_lambert(
            get_f(p, "i0")?,
            get_f(p, "tau")?,
        ))),
        "planck_function" => Ok(RunOutput::Scalar(crate::domain::meteorology::radiation::planck_function(
            get_f(p, "wavelength")?,
            get_f(p, "t")?,
        ))),
        "solar_zenith_angle" => Ok(RunOutput::Scalar(crate::domain::meteorology::radiation::solar_zenith_angle(
            get_f(p, "lat")?,
            get_f(p, "declination")?,
            get_f(p, "hour_angle")?,
        ))),
        "radiative_forcing_co2" => Ok(RunOutput::Scalar(crate::domain::meteorology::radiation::radiative_forcing_co2(
            get_f(p, "c")?,
            get_f(p, "c0")?,
        ))),
        "climate_sensitivity" => Ok(RunOutput::Scalar(crate::domain::meteorology::radiation::climate_sensitivity(
            get_f(p, "delta_t")?,
            get_f(p, "delta_f")?,
        ))),
        "outgoing_longwave_radiation" => Ok(RunOutput::Scalar(
            crate::domain::meteorology::radiation::outgoing_longwave_radiation(get_f(p, "t")?, get_f(p, "emissivity")?),
        )),
        _ => return Ok(None),
    }
    .map(Some)
}
