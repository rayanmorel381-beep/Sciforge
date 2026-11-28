//! Extrapolate a surface temperature of 12 degrees down a 2 km borehole at 30 K/km.

use sciforge_lib::geology::tectonics::geothermal_gradient;

fn main() {
    let result = geothermal_gradient(12., 2000., 0.03);
    let expected: f64 = 72.;
    println!("{result} °C");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
