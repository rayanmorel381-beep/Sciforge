//! Estimate transmitted light under a uniform canopy with optical depth ln(2).

use sciforge_lib::biology::plant_biology::growth::beer_lambert_canopy;

fn main() {
    let result = beer_lambert_canopy(800., 0.5, 2. * std::f64::consts::LN_2);
    let expected: f64 = 400.;
    println!("{result} µmol/(m² s)");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
