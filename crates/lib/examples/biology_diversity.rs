//! Compute Shannon diversity for a census of four equally abundant species.

use sciforge_lib::biology::ecology::diversity::shannon_diversity;

fn main() {
    let result = shannon_diversity(&[10., 10., 10., 10.]);
    let expected: f64 = 4_f64.ln();
    println!("{result} nats");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
