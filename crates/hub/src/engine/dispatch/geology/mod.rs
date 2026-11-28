//! Dispatch handler for geology functions.
//!
//! Delegates to sub-modules: radiometric dating, erosion, glaciology,
//! hydrology, petrology, seismology, and tectonics.

use crate::engine::experience::experiment::ParameterValue;
mod dating;
mod erosion;
mod glaciology;
mod hydrology;
mod petrology;
mod seismology;
mod tectonics;

use crate::domain::common::errors::HubError;
use crate::engine::experience::runner::RunOutput;

pub fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<RunOutput, HubError> {
    use super::params;
    use crate::domain::geology;
    let invalid = |message: &str| HubError::InvalidInput(message.to_owned());
    match func {
        "miniseed_records" => {
            let data = params::bytes(p)?;
            if data.is_empty() { return Err(invalid("empty miniSEED input")); }
            let mut remaining = data.as_slice();
            let mut records = Vec::new();
            while !remaining.is_empty() {
                let (r, rest) = geology::miniseed::read_record(remaining).map_err(invalid)?;
                records.push(RunOutput::Record(vec![
                    ("source_id",RunOutput::Text(r.source_id.into())),
                    ("year",RunOutput::Integer(r.year.into())),
                    ("ordinal_day",RunOutput::Integer(r.ordinal_day.into())),
                    ("hour",RunOutput::Integer(r.hour.into())),
                    ("minute",RunOutput::Integer(r.minute.into())),
                    ("second",RunOutput::Integer(r.second.into())),
                    ("nanosecond",RunOutput::Integer(r.nanosecond.into())),
                    ("sample_rate_hz",RunOutput::Scalar(r.sample_rate_hz)),
                    ("samples",RunOutput::Vector(r.samples)),
                ]));
                remaining = rest;
            }
            Ok(RunOutput::List(records))
        }
        "miniseed_samples" | "miniseed_v2_samples" => {
            let data = params::bytes(p)?;
            let mut remaining = data.as_slice();
            let mut records = Vec::new();
            if remaining.is_empty() {
                return Err(invalid("empty miniSEED input"));
            }
            while !remaining.is_empty() {
                let (samples, rest) = if func == "miniseed_samples" {
                    let (r, rest) = geology::miniseed::read_record(remaining).map_err(invalid)?;
                    (r.samples, rest)
                } else {
                    let (r, rest) =
                        geology::miniseed::read_record_v2(remaining).map_err(invalid)?;
                    (r.samples, rest)
                };
                records.push(samples);
                remaining = rest;
            }
            Ok(RunOutput::Matrix(records))
        }
        "drainage_area" => {
            let model = geology::drainage::Drainage::from_elevations(
                params::get_u(p, "rows")?,
                params::get_u(p, "cols")?,
                params::get_v(p, "height")?,
                params::get_f(p, "dx")?,
                params::get_f(p, "dy")?,
            )
            .map_err(invalid)?;
            Ok(RunOutput::Scalar(
                model
                    .drainage_area(params::get_u(p, "index")?)
                    .ok_or_else(|| invalid("invalid cell index"))?,
            ))
        }
        "ordinary_kriging" => {
            use geology::kriging::{OrdinaryKriging, Shape, Variogram};
            let shape = match params::get_str(p, "shape")? {
                "spherical" => Shape::Spherical,
                "gaussian" => Shape::Gaussian,
                "exponential" => Shape::Exponential,
                _ => return Err(invalid("unknown variogram shape")),
            };
            let samples = params::samples(p)?;
            let estimate = OrdinaryKriging::new(
                &samples,
                Variogram {
                    shape,
                    nugget: params::get_f(p, "nugget")?,
                    partial_sill: params::get_f(p, "partial_sill")?,
                    range: params::get_f(p, "range")?,
                },
            )
            .map_err(invalid)?
            .at(params::get_f(p, "x")?, params::get_f(p, "y")?)
            .map_err(invalid)?;
            Ok(RunOutput::Pair(estimate.value, estimate.variance))
        }
        "turning_arrivals" => {
            use geology::seismic_rays::{Wave, iasp91, turning_arrivals};
            let wave = match params::get_str(p, "wave")? {
                "P" => Wave::P,
                "S" => Wave::S,
                _ => return Err(invalid("expected P or S")),
            };
            Ok(RunOutput::PairVec(
                turning_arrivals(
                    &iasp91(wave),
                    params::get_f(p, "source_depth_km")?,
                    params::get_f(p, "distance_deg")?,
                )
                .into_iter()
                .map(|a| (a.time_s, a.ray_parameter_s))
                .collect(),
            ))
        }
        "read_channels" => {
            let channels =
                geology::stationxml::read_channels(params::get_str(p, "xml")?).map_err(invalid)?;
            Ok(RunOutput::List(
                channels
                    .into_iter()
                    .enumerate()
                    .map(|(i, c)| {
                        RunOutput::Record(vec![
                            ("channel_index", RunOutput::Integer(i as i64)),
                            ("network", RunOutput::Text(c.network)),
                            ("station", RunOutput::Text(c.station)),
                            ("location", RunOutput::Text(c.location)),
                            ("code", RunOutput::Text(c.code)),
                            (
                                "sample_rate_hz",
                                c.sample_rate_hz.map_or(RunOutput::Null, RunOutput::Scalar),
                            ),
                        ])
                    })
                    .collect(),
            ))
        }
        "station_frequency_response" | "correct_counts" => {
            let channels =
                geology::stationxml::read_channels(params::get_str(p, "xml")?).map_err(invalid)?;
            let channel = channels
                .get(params::get_u(p, "channel_index")?)
                .ok_or_else(|| invalid("invalid channel index"))?;
            if func == "correct_counts" {
                return Ok(RunOutput::Vector(
                    channel
                        .correct_counts(
                            params::get_v(p, "counts")?,
                            params::get_f(p, "sample_rate_hz")?,
                            params::get_f(p, "water_level")?,
                        )
                        .ok_or_else(|| invalid("invalid waveform or response"))?,
                ));
            }
            let (re, im) = channel
                .frequency_response(params::get_f(p, "hz")?)
                .map_err(invalid)?;
            Ok(RunOutput::Complex(re, im))
        }
        "fdsn_station_url" | "fdsn_waveform_url" => {
            let selection = geology::fdsn::Selection {
                network: params::get_str(p, "network")?,
                station: params::get_str(p, "station")?,
                location: params::get_str(p, "location")?,
                channel: params::get_str(p, "channel")?,
                start: params::get_str(p, "start")?,
                end: params::get_str(p, "end")?,
            };
            let service = params::get_str(p, "service")?;
            let url = if func == "fdsn_station_url" {
                selection.stations(service, |url| Ok::<_, HubError>(url.to_owned()))?
            } else {
                let bytes = selection
                    .waveforms(service, |url| Ok::<_, HubError>(url.as_bytes().to_vec()))?;
                String::from_utf8(bytes).map_err(|_| invalid("invalid URL encoding"))?
            };
            Ok(RunOutput::Text(url))
        }
        _ => super::dispatch_handlers(
            func,
            p,
            &[
                dating::dispatch,
                erosion::dispatch,
                glaciology::dispatch,
                hydrology::dispatch,
                petrology::dispatch,
                seismology::dispatch,
                tectonics::dispatch,
            ],
        )?
        .ok_or_else(|| invalid(&format!("geology: unknown function: {func}"))),
    }
}
