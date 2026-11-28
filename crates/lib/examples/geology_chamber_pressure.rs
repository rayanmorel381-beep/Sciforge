//! Estimate the pressure rise when added magma occupies one ten-thousandth of the chamber volume.

use sciforge_lib::geology::volcanism::chamber_overpressure;

fn main() {
    let result = chamber_overpressure(1e10, 1e4, 1e8);
    let expected: f64 = 1e6;
    println!("{result} Pa");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
