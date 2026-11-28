pub mod diesels;

pub use diesels::*;

pub fn all() -> Vec<crate::components::powertrain::engines::thermals::assemblies::bloc::Bloc> {
    let mut v = Vec::new();
    v.extend(diesels::all());
    v
}
