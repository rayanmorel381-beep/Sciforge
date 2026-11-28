//! Estimate the compensating crustal root below a 1 km mountain in Airy isostasy.

use sciforge_lib::geology::tectonics::airy_root;

fn main() {
    let result = airy_root(1000., 2700., 3300.);
    let expected: f64 = 4500.;
    println!("{result} m");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
