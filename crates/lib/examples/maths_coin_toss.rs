//! Find the probability of exactly two heads in four independent fair tosses.

use sciforge_lib::maths::statistics::distributions::binomial_pmf;

fn main() {
    let result = binomial_pmf(4, 2, 0.5);
    let expected: f64 = 0.375;
    println!("{result} probability");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
