pub mod dry_air;
pub mod wet_air;

use crate::constants::chemistry::molecules::Molecule;


pub fn all() -> Vec<Molecule> {
    vec![dry_air::molecule(), wet_air::molecule()]
}
