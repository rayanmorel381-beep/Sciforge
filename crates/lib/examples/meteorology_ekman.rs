//! Estimate vertical ocean velocity from wind stress curl at constant density and Coriolis parameter.

use sciforge_lib::meteorology::winds::ekman_pumping_velocity;

fn main() {
    let result = ekman_pumping_velocity(1e-7, 1000., 1e-4);
    let expected: f64 = 1e-6;
    println!("{result} m/s");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
