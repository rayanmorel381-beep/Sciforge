//! Dispatch handler for radiometric dating functions.

use crate::engine::experience::experiment::ParameterValue;
use super::super::params::*;
use crate::domain::common::errors::HubError;
use crate::engine::experience::runner::RunOutput;

pub(super) fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<Option<RunOutput>, HubError> {
    match func {
        "radioactive_decay" => Ok(RunOutput::Scalar(crate::domain::geology::dating::radioactive_decay(
            get_f(p, "n0")?,
            get_f(p, "lambda")?,
            get_f(p, "t")?,
        ))),
        "half_life" => Ok(RunOutput::Scalar(crate::domain::geology::dating::half_life(get_f(
            p, "lambda",
        )?))),
        "decay_constant" => Ok(RunOutput::Scalar(crate::domain::geology::dating::decay_constant(get_f(
            p,
            "half_life",
        )?))),
        "age_from_ratio" => Ok(RunOutput::Scalar(crate::domain::geology::dating::age_from_ratio(
            get_f(p, "ratio_daughter_parent")?,
            get_f(p, "lambda")?,
        ))),
        "carbon14_age" => Ok(RunOutput::Scalar(crate::domain::geology::dating::carbon14_age(get_f(
            p, "ratio",
        )?))),
        "potassium_argon_age" => Ok(RunOutput::Scalar(crate::domain::geology::dating::potassium_argon_age(
            get_f(p, "ar40")?,
            get_f(p, "k40")?,
        ))),
        "uranium_lead_age" => Ok(RunOutput::Scalar(crate::domain::geology::dating::uranium_lead_age(
            get_f(p, "pb206")?,
            get_f(p, "u238")?,
        ))),
        "isochron_age" => Ok(RunOutput::Scalar(crate::domain::geology::dating::isochron_age(
            get_f(p, "slope")?,
            get_f(p, "lambda")?,
        ))),
        "fission_track_age" => Ok(RunOutput::Scalar(crate::domain::geology::dating::fission_track_age(
            get_f(p, "rho_s")?,
            get_f(p, "rho_i")?,
            get_f(p, "rho_d")?,
            get_f(p, "lambda")?,
        ))),
        "luminescence_dose" => Ok(RunOutput::Scalar(crate::domain::geology::dating::luminescence_dose(
            get_f(p, "natural_signal")?,
            get_f(p, "dose_rate")?,
        ))),
        "cosmogenic_exposure_age" => Ok(RunOutput::Scalar(crate::domain::geology::dating::cosmogenic_exposure_age(
            get_f(p, "concentration")?,
            get_f(p, "production_rate")?,
            get_f(p, "lambda")?,
        ))),
        "uranium_235_lead_age" => Ok(RunOutput::Scalar(crate::domain::geology::dating::uranium_235_lead_age(
            get_f(p, "pb207")?,
            get_f(p, "u235")?,
        ))),
        "concordia_u238_pb206" => Ok(RunOutput::Scalar(crate::domain::geology::dating::concordia_u238_pb206(get_f(
            p, "t",
        )?))),
        "concordia_u235_pb207" => Ok(RunOutput::Scalar(crate::domain::geology::dating::concordia_u235_pb207(get_f(
            p, "t",
        )?))),
        "concordia_age" => Ok(RunOutput::Scalar(crate::domain::geology::dating::concordia_age(
            get_f(p, "pb206_u238")?,
            get_f(p, "pb207_u235")?,
        ))),
        "thorium_232_lead_age" => Ok(RunOutput::Scalar(crate::domain::geology::dating::thorium_232_lead_age(
            get_f(p, "pb208")?,
            get_f(p, "th232")?,
        ))),
        "u_th_he_age" => Ok(RunOutput::Scalar(crate::domain::geology::dating::u_th_he_age(
            get_f(p, "he4")?,
            get_f(p, "u238")?,
            get_f(p, "u235")?,
            get_f(p, "th232")?,
        ))),
        "radiogenic_heat_production" => {
            Ok(RunOutput::Scalar(crate::domain::geology::dating::radiogenic_heat_production(
                get_f(p, "u238_ppm")?,
                get_f(p, "th232_ppm")?,
                get_f(p, "k40_ppm")?,
                get_f(p, "density")?,
            )))
        }
        _ => return Ok(None),
    }.map(Some)
}
