//! Partial pressures after isothermal compression.

use sciforge_lib::chemistry::gas_laws::ideal::{boyles_law, dalton_partial_pressure};

fn main() {
    let compressed_pa = boyles_law(100_000., 0.01, 0.005);
    let partials = [0.2, 0.8].map(|fraction| dalton_partial_pressure(fraction, compressed_pa));
    println!("Partial pressures after compression: {partials:?} Pa");
    assert_eq!(partials, [40_000., 160_000.]);
    assert_eq!(partials.iter().sum::<f64>(), compressed_pa);
}
