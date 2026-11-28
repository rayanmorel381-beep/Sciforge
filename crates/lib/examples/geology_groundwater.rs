//! Compute signed Darcy flux for a hydraulic head decreasing along the flow axis.

use sciforge_lib::geology::hydrology::darcy_velocity;

fn main() {
    let result = darcy_velocity(0.001, -0.02);
    let expected: f64 = 2e-5;
    println!("{result} m/s");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
