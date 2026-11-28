//! A nearby star has an annual parallax of 50 milliarcseconds.

use sciforge_lib::astronomy::celestial::parallax_distance;

fn main() {
    let result = parallax_distance(0.05);
    let expected: f64 = 20.;
    println!("{result} pc");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
