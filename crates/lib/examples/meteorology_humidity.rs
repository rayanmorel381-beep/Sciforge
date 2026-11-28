//! Estimate relative humidity from actual and saturation vapour pressures measured in hPa.

use sciforge_lib::meteorology::atmosphere::relative_humidity;

fn main() {
    let result = relative_humidity(12., 20.);
    let expected: f64 = 60.;
    println!("{result} %");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
