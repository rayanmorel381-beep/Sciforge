//! Calculate the energy of a photon of frequency 500 THz.

use sciforge_lib::physics::quantum::particle::photon_energy;

fn main() {
    let result = photon_energy(5e14);
    let expected: f64 = 3.313035075e-19;
    println!("{result} J");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
