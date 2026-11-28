#![cfg(feature = "astronomy")]
use sciforge_lib::astronomy::{orbits::*, stellar::*, tides::*};
use sciforge_lib::constants::{AU, SOLAR_LUMINOSITY, SOLAR_MASS};

#[test]
fn binary_and_orbit_reference_cases() {
    assert!((chirp_mass(SOLAR_MASS, SOLAR_MASS) / SOLAR_MASS - 2f64.powf(-0.2)).abs() < 1e-13);
    assert!((roche_lobe_radius(1.0, 1.0) - 0.378920518).abs() < 1e-9);
    assert_eq!(tisserand(1.0, 0.0, 0.0, 1.0), 3.0);
    assert!(tisserand(1.0, 2.0, 0.0, 1.0).is_nan());
}

#[test]
fn dust_wind_and_tides() {
    let years = poynting_robertson_drag_timescale(1e-6, 1000.0, AU, SOLAR_LUMINOSITY) / 31557600.0;
    assert!((690.0..710.0).contains(&years));
    assert_eq!(drag_based_cme_speed(600.0, 400.0, 1.0, 0.0), 600.0);
    assert!((drag_based_cme_speed(600.0, 400.0, 1.0, 2f64.ln()) - 500.0).abs() < 1e-12);
    let radial = tidal_tensor_radial(SOLAR_MASS, AU);
    assert!(radial > 0.0);
    assert_eq!(radial + 2.0 * tidal_tensor_tangential(SOLAR_MASS, AU), 0.0);
}
