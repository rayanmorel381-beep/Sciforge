//! Compute light transmitted by an absorbing slab one attenuation half-length thick.

use sciforge_lib::physics::optics::devices::beer_lambert;

fn main() {
    let result = beer_lambert(100., 2., std::f64::consts::LN_2 / 2.);
    let expected: f64 = 50.;
    println!("{result} W/m²");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
