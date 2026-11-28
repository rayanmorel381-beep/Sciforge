pub mod biodiesel_b100;
pub mod biogas;
pub mod ethanol_e85;

use super::Fuel;


pub fn all() -> Vec<Fuel> {
    vec![
        ethanol_e85::fuel(),
        biodiesel_b100::fuel(),
        biogas::fuel(),
    ]
}
