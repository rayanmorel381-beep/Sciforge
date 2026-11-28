//! Estimate the surface displacement for a tidal acceleration of one micrometre per second squared and displacement Love number 0.5.

use sciforge_lib::astronomy::tides::tidal_bulge_height;

fn main() {
    let result = tidal_bulge_height(1e-6, 6e6, 10., 0.5);
    let expected: f64 = 0.3;
    println!("{result} m");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
