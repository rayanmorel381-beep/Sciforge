//! Sum the kinetic energies of two particles with masses 2 and 1 and speeds 3 and 4 in consistent model units.

use sciforge_lib::biology::biophysics::molecular_dynamics::kinetic_energy;

fn main() {
    let result = kinetic_energy(&[3., 4.], &[2., 1.]);
    let expected: f64 = 17.;
    println!("{result} model energy units");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
