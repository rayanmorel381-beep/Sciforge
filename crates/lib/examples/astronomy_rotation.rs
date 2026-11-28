//! Find the surface speed at latitude 60 degrees on a rotating sphere of radius 2000 km.

use sciforge_lib::astronomy::rotation::surface_velocity_at_latitude;

fn main() {
    let result = surface_velocity_at_latitude(1e-4, 2e6, 60_f64.to_radians());
    let expected: f64 = 100.;
    println!("{result} m/s");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
