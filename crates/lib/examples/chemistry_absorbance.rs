//! Predict absorbance in a 1 cm cuvette with molar absorptivity 2000 L/(mol cm) and concentration 0.25 mmol/L.

use sciforge_lib::chemistry::analytical::spectrophotometry::beer_lambert;

fn main() {
    let result = beer_lambert(2000., 1., 0.00025);
    let expected: f64 = 0.5;
    println!("{result} absorbance");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
