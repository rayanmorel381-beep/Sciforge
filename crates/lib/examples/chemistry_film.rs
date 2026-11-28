use sciforge_lib::chemistry::transport::mass_transfer::{
    mass_flux, mass_transfer_coefficient_film,
};

fn main() {
    let coefficient = mass_transfer_coefficient_film(1e-9, 1e-4); // m²/s, m
    let flux = mass_flux(coefficient, 3., 1.); // concentrations in mol/m³
    println!("Film flux {flux} mol/(m² s)");
    assert!((flux - 2e-5).abs() < 1e-12);
}
