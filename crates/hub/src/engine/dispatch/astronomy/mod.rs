//! Dispatch handler for astronomy functions.
//!
//! Delegates to sub-modules by topic: celestial mechanics, cosmology,
//! galactic dynamics, impacts, orbits, rotation, stellar physics, tides.

use crate::engine::dispatch::dispatch_handlers;
use crate::engine::experience::experiment::ParameterValue;
mod celestial;
mod cosmology;
mod galactic;
mod impacts;
mod orbits;
mod rotation;
mod stellar;
mod tides;

use crate::domain::common::errors::HubError;
use crate::engine::experience::runner::RunOutput;

pub fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<RunOutput, HubError> {
    use super::params;
    use crate::domain::astronomy;
    let invalid = |message: &str| HubError::InvalidInput(message.to_owned());
    match func {
        "read_iers_dut1" => {
            let rows = astronomy::timescales::read_iers_dut1(params::get_str(p, "text")?)
                .map_err(invalid)?;
            Ok(RunOutput::PairVec(
                rows.into_iter()
                    .map(|(day, v)| (f64::from(day), v))
                    .collect(),
            ))
        }
        "pixel_to_sky" | "sky_to_pixel" => {
            let wcs =
                astronomy::wcs::TanWcs::from_fits_header(params::get_str(p, "header")?.as_bytes())
                    .map_err(invalid)?;
            let [a, b] = if func == "pixel_to_sky" {
                wcs.pixel_to_sky(params::get_f(p, "x")?, params::get_f(p, "y")?)
            } else {
                wcs.sky_to_pixel(params::get_f(p, "ra")?, params::get_f(p, "dec")?)
                    .ok_or_else(|| invalid("outside projection"))?
            };
            Ok(RunOutput::Pair(a, b))
        }
        "spherical_bulk_density" => {
            let radius = params::get_f(p,"radius_m")?;
            let mass = params::get_f(p,"mass_kg")?;
            if radius<=0. || mass<0. {return Err(invalid("invalid mass or radius"));}
            Ok(RunOutput::Scalar(mass / ((4./3.)*std::f64::consts::PI*radius.powi(3))))
        }
        "central_chord_transit" => {
            let ratio = params::get_f(p,"radius_ratio")?;
            let speed = params::get_f(p,"speed_stellar_radii_per_second")?;
            if speed <= 0. || !speed.is_finite() { return Err(invalid("invalid chord speed")); }
            let transit = astronomy::transit::Transit { radius_ratio:ratio, u1:params::get_f(p,"u1")?, u2:params::get_f(p,"u2")? };
            Ok(RunOutput::Pair(2. * (1. + ratio) / speed, 1. - transit.flux_at_separation(0.).map_err(invalid)?))
        }
        "light_curve" | "flux_at_separation" => {
            let transit = astronomy::transit::Transit {
                radius_ratio: params::get_f(p, "radius_ratio")?,
                u1: params::get_f(p, "u1")?,
                u2: params::get_f(p, "u2")?,
            };
            if func == "flux_at_separation" {
                return Ok(RunOutput::Scalar(
                    transit
                        .flux_at_separation(params::get_f(p, "z")?)
                        .map_err(invalid)?,
                ));
            }
            let orbit = astronomy::transit::Orbit {
                periastron_epoch: params::get_f(p, "periastron_epoch")?,
                period: params::get_f(p, "period")?,
                semi_major_axis: params::get_f(p, "semi_major_axis")?,
                eccentricity: params::get_f(p, "eccentricity")?,
                inclination_rad: params::get_f(p, "inclination_rad")?,
                argument_periastron_rad: params::get_f(p, "argument_periastron_rad")?,
            };
            Ok(RunOutput::Vector(
                transit
                    .light_curve(orbit, params::get_v(p, "times")?)
                    .map_err(invalid)?,
            ))
        }
        "body_properties" => {
            use crate::domain::common::constants::astronomy::{SOLAR_MASS, SOLAR_RADIUS, SUN_ROTATION_PERIOD};
            let name = params::get_str(p, "body")?;
            // SI units: mass, mean radius, and rotation period when catalogued.
            let values = if name == "Sun" {
                vec![SOLAR_MASS, SOLAR_RADIUS, SUN_ROTATION_PERIOD]
            } else if let Some((_, planet)) = astronomy::planetary::PLANETS.iter().find(|(n, _)| *n == name) {
                vec![planet.mass, planet.radius, planet.sidereal_day]
            } else if let Some((_, _, moon)) = astronomy::celestial::MOONS.iter().find(|(n, _, _)| *n == name) {
                vec![moon.mass, moon.radius]
            } else {
                return Err(invalid("unknown catalogued body"));
            };
            Ok(RunOutput::Vector(values))
        }
        "ephemeris_state" => {
            use astronomy::ephemeris::{Body, Frame};
            let body = match params::get_str(p, "body")? {
                "mercury" => Body::Mercury,
                "venus" => Body::Venus,
                "earth_moon_barycenter" => Body::EarthMoonBarycenter,
                "mars" => Body::Mars,
                "jupiter" => Body::Jupiter,
                "saturn" => Body::Saturn,
                "uranus" => Body::Uranus,
                "neptune" => Body::Neptune,
                _ => return Err(invalid("unknown body")),
            };
            let frame = match params::get_str(p, "frame")? {
                "ecliptic_j2000" => Frame::EclipticJ2000,
                "equatorial_j2000" => Frame::EquatorialJ2000,
                _ => return Err(invalid("unknown frame")),
            };
            let state = astronomy::ephemeris::state(body, params::get_f(p, "jd_tdb")?, frame)
                .ok_or_else(|| invalid("date outside ephemeris"))?;
            Ok(RunOutput::Matrix(vec![
                state.position_au.to_vec(),
                state.velocity_au_per_day.to_vec(),
            ]))
        }
        _ => dispatch_handlers(
            func,
            p,
            &[
                celestial::dispatch,
                cosmology::dispatch,
                galactic::dispatch,
                impacts::dispatch,
                orbits::dispatch,
                rotation::dispatch,
                stellar::dispatch,
                tides::dispatch,
            ],
        )?
        .ok_or_else(|| HubError::InvalidInput(format!("astronomy: unknown function: {func}"))),
    }
}
