//! Estimate the low-speed Doppler redshift of a star receding at 299.792458 km/s.

use sciforge_lib::astronomy::cosmology::expansion::redshift_velocity;

fn main() {
    let result = redshift_velocity(299.792458, 299792.458);
    let expected: f64 = 0.001;
    println!("{result} dimensionless");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
