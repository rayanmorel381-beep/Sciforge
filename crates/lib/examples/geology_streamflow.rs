//! Estimate uniform channel velocity with hydraulic radius 1 m and slope 0.0025.

use sciforge_lib::geology::hydrology::chezy_velocity;

fn main() {
    let result = chezy_velocity(40., 1., 0.0025);
    let expected: f64 = 2.;
    println!("{result} m/s");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
