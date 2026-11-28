//! Track a step input for two samples with smoothing weight one half.

use sciforge_lib::maths::interpolation::methods::exponential_moving_average;

fn main() {
    let result = exponential_moving_average(&[0., 8., 8.], 0.5)[2];
    let expected: f64 = 6.;
    println!("{result} signal units");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
