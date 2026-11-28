//! Dispatch handler for meteorology functions.
//!
//! Delegates to sub-modules: atmosphere, dynamics, ocean coupling,
//! precipitation, radiation, storms, and winds.

use crate::engine::dispatch::dispatch_handlers;
use crate::engine::experience::experiment::ParameterValue;
mod atmosphere;
mod dynamics;
mod ocean;
mod precipitation;
mod radiation;
mod storms;
mod winds;

use crate::domain::common::errors::HubError;
use crate::engine::experience::runner::RunOutput;

pub fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<RunOutput, HubError> {
    use super::params;
    use crate::domain::meteorology;
    let invalid = |message: &str| HubError::InvalidInput(message.to_owned());
    match func {
        "ensemble_crps" => {
            let (empirical, fair) = meteorology::analysis::ensemble_crps(
                params::get_v(p,"members")?, params::get_f(p,"observation")?,
            ).map_err(invalid)?;
            Ok(RunOutput::Pair(empirical, fair))
        }
        "hourly_temperature_cycle" => {
            let hours = params::get_u(p, "hours")?;
            let days = params::get_f(p, "days_per_year")?;
            if hours > 1_000_000 || !days.is_finite() || days <= 0. {
                return Err(invalid("invalid sampling duration or annual period"));
            }
            Ok(RunOutput::Vector(meteorology::atmosphere::hourly_temperature_cycle(
                hours, params::get_f(p,"mean")?, params::get_f(p,"annual_amplitude")?,
                params::get_f(p,"daily_amplitude")?, params::get_f(p,"peak_hour")?, days,
            )))
        }
        "advected_temperature_wave" => {
            let wavelength = params::get_f(p, "wavelength")?;
            if !wavelength.is_finite() || wavelength <= 0. { return Err(invalid("invalid wavelength")); }
            Ok(RunOutput::Scalar(meteorology::dynamics::advected_temperature_wave(
                [params::get_f(p,"x")?, params::get_f(p,"y")?], params::get_f(p,"time")?,
                params::get_f(p,"wind")?, wavelength, params::get_f(p,"mean")?, params::get_f(p,"amplitude")?,
            )))
        }
        "metar" => {
            let obs =
                meteorology::observations::metar(params::get_str(p, "text")?).map_err(invalid)?;
            let optional = |v: Option<f64>| v.map_or(RunOutput::Null, RunOutput::Scalar);
            Ok(RunOutput::Record(vec![
                ("station", RunOutput::Text(obs.station.into())),
                ("utc_group", RunOutput::Text(obs.utc_group.into())),
                ("wind_deg", optional(obs.wind_deg.map(f64::from))),
                ("wind_m_s", optional(obs.wind_m_s)),
                ("gust_m_s", optional(obs.gust_m_s)),
                ("visibility_m", optional(obs.visibility_m)),
                (
                    "visibility_limit",
                    obs.visibility_limit
                        .map_or(RunOutput::Null, |c| RunOutput::Text(c.to_string())),
                ),
                ("temperature_c", optional(obs.temperature_c)),
                ("dewpoint_c", optional(obs.dewpoint_c)),
                ("pressure_hpa", optional(obs.pressure_hpa)),
                (
                    "weather",
                    RunOutput::List(
                        obs.weather
                            .into_iter()
                            .map(|s| RunOutput::Text(s.into()))
                            .collect(),
                    ),
                ),
                (
                    "clouds",
                    RunOutput::List(
                        obs.clouds
                            .into_iter()
                            .map(|c| {
                                RunOutput::Record(vec![
                                    ("cover", RunOutput::Text(c.cover.into())),
                                    ("base_m", optional(c.base_m)),
                                    (
                                        "cloud_type",
                                        if c.cloud_type.is_empty() {
                                            RunOutput::Null
                                        } else {
                                            RunOutput::Text(c.cloud_type.into())
                                        },
                                    ),
                                ])
                            })
                            .collect(),
                    ),
                ),
            ]))
        }
        "parcel_profile" => Ok(RunOutput::Vector(
            meteorology::sounding::parcel_profile(
                params::get_v(p, "pressure")?,
                params::get_f(p, "temperature")?,
                params::get_f(p, "dewpoint")?,
            )
            .ok_or_else(|| invalid("invalid sounding profile"))?,
        )),
        "sounding_energy" => {
            let (cape, cin) = meteorology::sounding::sounding_energy(
                params::get_v(p, "pressure")?,
                params::get_v(p, "height")?,
                params::get_v(p, "environment_k")?,
                params::get_f(p, "dewpoint_k")?,
            )
            .ok_or_else(|| invalid("invalid sounding profile"))?;
            Ok(RunOutput::Pair(cape, cin))
        }
        "skew_t_svg" => {
            let profile = params::get_m(p, "profile")?
                .iter()
                .map(|row| match row.as_slice() {
                    &[a, b, c] => Ok((a, b, c)),
                    _ => Err(invalid("expected three columns in profile")),
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(RunOutput::Text(
                meteorology::observations::skew_t_svg(&profile).map_err(invalid)?,
            ))
        }
        "radar_level2_angles" | "radar_level3_angles" => {
            let bytes = params::bytes(p)?;
            let angles = if func == "radar_level2_angles" {
                meteorology::radar::level2(&bytes)
                    .map_err(invalid)?
                    .into_iter()
                    .map(|r| (r.azimuth_deg, r.elevation_deg))
                    .collect()
            } else {
                meteorology::radar::level3(&bytes)
                    .map_err(invalid)?
                    .radials
                    .into_iter()
                    .map(|r| (r.start_deg, r.width_deg))
                    .collect()
            };
            Ok(RunOutput::PairVec(angles))
        }
        "objective_analysis" => {
            use meteorology::analysis::{Weight, interpolate};
            let method = match params::get_str(p, "method")? {
                "cressman" => Weight::Cressman,
                "barnes" => Weight::Barnes {
                    length: params::get_f(p, "length")?,
                },
                _ => return Err(invalid("unknown weighting method")),
            };
            let grid = sciforge_lib::maths::interpolation::spatial::Grid {
                origin: [params::get_f(p, "x0")?, params::get_f(p, "y0")?],
                spacing: [params::get_f(p, "dx")?, params::get_f(p, "dy")?],
                columns: params::get_u(p, "columns")?,
                rows: params::get_u(p, "rows")?,
            };
            let cells = interpolate(
                &params::samples(p)?,
                grid,
                method,
                params::get_f(p, "radius")?,
                params::get_u(p, "min_neighbors")?,
            )
            .map_err(invalid)?;
            Ok(RunOutput::TensorOut {
                data: cells.into_iter().map(|c| c.unwrap_or(f64::NAN)).collect(),
                shape: vec![grid.rows, grid.columns],
            })
        }
        _ => dispatch_handlers(
            func,
            p,
            &[
                atmosphere::dispatch,
                dynamics::dispatch,
                ocean::dispatch,
                precipitation::dispatch,
                radiation::dispatch,
                storms::dispatch,
                winds::dispatch,
            ],
        )?
        .ok_or_else(|| HubError::InvalidInput(format!("meteorology: unknown function: {func}"))),
    }
}
