//! Estimate the centre of five observations including one large outlier.

use sciforge_lib::maths::statistics::descriptive::median;

fn main() {
    let result = median(&mut [1000., 2., 1., 3., 4.]);
    let expected: f64 = 3.;
    println!("{result} sample units");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
