pub mod dimethyl_methylphosphonate;
pub mod glyphosate;
pub mod malathion;
pub mod triethyl_phosphate;
pub mod trimethyl_phosphate;

use super::super::Molecule;


pub fn all() -> Vec<Molecule> {
    vec![
        trimethyl_phosphate::molecule(),
        triethyl_phosphate::molecule(),
        dimethyl_methylphosphonate::molecule(),
        glyphosate::molecule(),
        malathion::molecule(),
    ]
}
