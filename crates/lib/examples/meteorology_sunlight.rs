//! Find direct irradiance after passage through an optical depth of ln(2).

use sciforge_lib::meteorology::radiation::beer_lambert;

fn main() {
    let result = beer_lambert(900., std::f64::consts::LN_2);
    let expected: f64 = 450.;
    println!("{result} W/m²");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
