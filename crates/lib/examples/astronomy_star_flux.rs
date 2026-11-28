//! Dilution of radiation from a spherical blackbody.

use sciforge_lib::astronomy::stellar::{luminosity_from_radius_temp, stellar_flux};

fn main() {
    let luminosity = luminosity_from_radius_temp(7e8, 5800.);
    let near = stellar_flux(luminosity, 1.5e11);
    let far = stellar_flux(luminosity, 3e11);
    println!("Irradiance at the two distances: {near} and {far} W/m²");
    assert!((near - 1397.).abs() < 5.);
    assert!((near / far - 4.).abs() < 1e-12);
}
