//! Evaluate the second moment of a unit-rate exponential distribution using weighted quadrature.

use sciforge_lib::maths::integration::quadrature::gauss_laguerre_5;

fn main() {
    let result = gauss_laguerre_5(|x| x * x);
    let expected: f64 = 2.;
    println!("{result} dimensionless");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
