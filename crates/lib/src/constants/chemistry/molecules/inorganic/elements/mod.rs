pub mod dichlorine;
pub mod difluorine;
pub mod dihydrogen;
pub mod dinitrogen;
pub mod dioxygen;
pub mod ozone;

use super::super::Molecule;


pub fn all() -> Vec<Molecule> {
    vec![
        dihydrogen::molecule(),
        dinitrogen::molecule(),
        dioxygen::molecule(),
        ozone::molecule(),
        dichlorine::molecule(),
        difluorine::molecule(),
    ]
}
