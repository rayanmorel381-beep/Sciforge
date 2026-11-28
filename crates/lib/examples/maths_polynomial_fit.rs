//! Recover the slope of a straight line from three observations.

use sciforge_lib::maths::interpolation::methods::least_squares_fit;

fn main() {
    let result = least_squares_fit(&[(0., 2.), (1., 5.), (2., 8.)], 1)[1];
    let expected: f64 = 3.;
    println!("{result} slope");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
