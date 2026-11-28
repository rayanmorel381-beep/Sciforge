//! Evaluate exponential memory retention after one half-life with a three-day time constant.

use sciforge_lib::biology::ethology::learning::memory_retention_ebbinghaus;

fn main() {
    let result = memory_retention_ebbinghaus(1., 3. * std::f64::consts::LN_2, 3.);
    let expected: f64 = 0.5;
    println!("{result} fraction retained");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
