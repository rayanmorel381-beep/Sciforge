//! Compute the Coriolis parameter at 30 degrees north.

use sciforge_lib::meteorology::winds::planetary_vorticity;

fn main() {
    let result = planetary_vorticity(7.3e-5, 30_f64.to_radians());
    let expected: f64 = 7.3e-5;
    println!("{result} 1/s");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
