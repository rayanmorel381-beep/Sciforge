//! Estimate buffer pH for a tenfold molar excess of conjugate base.

use sciforge_lib::chemistry::acid_base::equilibria::henderson_hasselbalch;

fn main() {
    let result = henderson_hasselbalch(4.75, 0.1, 0.01);
    let expected: f64 = 5.75;
    println!("{result} pH");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
