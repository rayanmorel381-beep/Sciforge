//! Infer distance from apparent magnitude 10 and absolute magnitude 5 assuming negligible extinction.

use sciforge_lib::astronomy::stellar::distance_modulus;

fn main() {
    let result = distance_modulus(10., 5.);
    let expected: f64 = 100.;
    println!("{result} pc");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
