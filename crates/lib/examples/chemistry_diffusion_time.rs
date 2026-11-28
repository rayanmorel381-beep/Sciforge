//! Estimate the time for a one-dimensional rms diffusion distance of 1 mm.

use sciforge_lib::chemistry::transport::diffusion::diffusion_time_estimate;

fn main() {
    let result = diffusion_time_estimate(1e-3, 1e-9);
    let expected: f64 = 500.;
    println!("{result} s");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
