//! Dispatch handler for mathematics functions.
//!
//! Delegates to sub-modules: complex numbers, FFT, graph theory,
//! integration, interpolation, linear algebra, PDEs, probability,
//! signal processing, statistics, tensors, and more.

use crate::engine::dispatch::dispatch_handlers;
use crate::engine::experience::experiment::ParameterValue;
mod complex;
mod fft;
mod graph;
pub(super) mod helpers;
mod integration;
mod interpolation;
mod linalg;
mod misc;
mod non_euclidean;
mod optimization;
mod pde;
mod polynomial;
mod probability;
mod signal;
mod sparse;
mod statistics;
mod tensor;
mod vector;

use crate::domain::common::errors::HubError;
use crate::engine::experience::runner::RunOutput;

pub fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<RunOutput, HubError> {
    use super::params;
    use crate::domain::maths;
    let invalid = |message: &str| HubError::InvalidInput(message.to_owned());
    match func {
        "custom_line_element" | "custom_volume_element" => {
            let metric = params::get_v(p,"metric")?;
            let position = params::get_v(p,"position")?;
            if position.is_empty() || position.len().checked_mul(position.len())!=Some(metric.len()) {
                return Err(invalid("invalid metric or tangent dimensions"));
            }
            let space = maths::non_euclidean::metric::MetricSpace::custom(position.len(),metric.to_vec());
            if func == "custom_volume_element" { return Ok(RunOutput::Scalar(space.volume_element(position))); }
            let delta = params::get_v(p,"delta")?;
            if delta.len()!=position.len() {return Err(invalid("invalid tangent dimensions"));}
            Ok(RunOutput::Scalar(space.line_element(position,delta)))
        }
        "gaussian_field" => {
            let sigma = params::get_f(p,"sigma")?;
            let x = params::get_f(p,"x")?;
            let y = params::get_f(p,"y")?;
            let amplitude = params::get_f(p,"amplitude")?;
            let baseline = params::get_f(p,"baseline")?;
            if !sigma.is_finite() || sigma<=0. {return Err(invalid("invalid Gaussian width"));}
            Ok(RunOutput::Scalar(baseline + amplitude * (-0.5*((x/sigma).powi(2)+(y/sigma).powi(2))).exp()))
        }
        "secant_slope" => {
            let span = params::get_f(p,"x1")? - params::get_f(p,"x0")?;
            if span == 0. {return Err(invalid("secant endpoints coincide"));}
            Ok(RunOutput::Scalar((params::get_f(p,"y1")?-params::get_f(p,"y0")?)/span))
        }
        "standard_error_from_sd" => {
            let n = params::get_i(p,"n")?;
            let sd = params::get_f(p,"sd")?;
            if n<2 || sd<0. {return Err(invalid("invalid sample size or standard deviation"));}
            Ok(RunOutput::Scalar(sd/(n as f64).sqrt()))
        }
        "modular_progression" => {
            let first = params::get_i(p,"first")?;
            let step = params::get_i(p,"step")?;
            let modulus = params::get_i(p,"modulus")?;
            let count = params::get_i(p,"count")?;
            if modulus<=0 || !(0..=1_000_000).contains(&count) { return Err(invalid("invalid modulus or count")); }
            let values = (0..count).map(|i| (i128::from(first) + i128::from(i)*i128::from(step))
                .rem_euclid(i128::from(modulus)) as i64).collect();
            Ok(RunOutput::IntVector(values))
        }
        "harmonic_samples" => Ok(RunOutput::Vector(maths::signal::spectral::harmonic_samples(
            params::get_v(p, "coordinates")?, params::get_f(p, "frequency")?,
            params::get_f(p, "amplitude")?, params::get_f(p, "phase")?, params::get_f(p, "offset")?,
        ))),
        "rk4_harmonic_oscillator" => {
            let initial = params::get_v(p,"initial")?;
            let omega = params::get_f(p,"omega")?;
            let end = params::get_f(p,"duration")?;
            let steps = params::get_u(p,"steps")?;
            if initial.len()!=2 || !(1..=1_000_000).contains(&steps) || !end.is_finite() || end<=1e-12 || !omega.is_finite() {
                return Err(invalid("invalid oscillator state or integration interval"));
            }
            let run = maths::ode::solvers::rk4(|_, y| vec![y[1], -omega*omega*y[0]], (0.,end),initial,end/steps as f64);
            Ok(RunOutput::Matrix(run.t.into_iter().zip(run.y).map(|(t,y)|vec![t,y[0],y[1]]).collect()))
        }
        "rk4_exponential_decay" => {
            let rate = params::get_f(p, "rate")?;
            let initial = params::get_f(p, "initial")?;
            let duration = params::get_f(p, "duration")?;
            let steps = params::get_u(p, "steps")?;
            if !(1..=1_000_000).contains(&steps) || !duration.is_finite() || duration <= 1e-12
                || !rate.is_finite() || rate < 0.0 || !initial.is_finite() {
                return Err(invalid("invalid decay rate, initial state, duration or step count"));
            }
            let solution = maths::ode::solvers::rk4(
                |_, state| vec![-rate * state[0]], (0., duration), &[initial], duration / steps as f64,
            );
            let values: Vec<_> = solution.y.into_iter().map(|state| state[0]).collect();
            if values.iter().any(|value| !value.is_finite()) {
                return Err(invalid("non-finite decay trajectory"));
            }
            Ok(RunOutput::TimeSeries { times: solution.t, values })
        }
        "lomb_scargle" => {
            let sigma = if p.iter().any(|(name, _)| name == "sigma") {
                Some(params::get_v(p, "sigma")?)
            } else {
                None
            };
            let power = maths::signal::periodograms::lomb_scargle(
                params::get_v(p, "times")?,
                params::get_v(p, "values")?,
                sigma,
                params::get_v(p, "frequencies")?,
            )
            .map_err(invalid)?;
            Ok(RunOutput::Vector(power))
        }
        "welch_psd" => {
            let spectrum = maths::signal::periodograms::welch_psd(
                params::get_v(p, "samples")?,
                params::get_f(p, "sample_rate_hz")?,
                params::get_u(p, "length")?,
                params::get_u(p, "overlap")?,
            )
            .map_err(invalid)?;
            Ok(RunOutput::PairVec(
                spectrum
                    .frequency_hz
                    .into_iter()
                    .zip(spectrum.power_per_hz)
                    .collect(),
            ))
        }
        _ => dispatch_handlers(
            func,
            p,
            &[
                complex::dispatch,
                fft::dispatch,
                graph::dispatch,
                integration::dispatch,
                interpolation::dispatch,
                linalg::dispatch,
                misc::dispatch,
                non_euclidean::dispatch,
                optimization::dispatch,
                pde::dispatch,
                polynomial::dispatch,
                probability::dispatch,
                signal::dispatch,
                sparse::dispatch,
                statistics::dispatch,
                tensor::dispatch,
                vector::dispatch,
            ],
        )?
        .ok_or_else(|| HubError::InvalidInput(format!("maths: unknown function: {func}"))),
    }
}
