pub mod diesels;
pub mod gasolines;

pub fn all() -> Vec<crate::components::powertrain::engines::thermals::assemblies::bloc::Bloc> {
    let mut v = Vec::new();
    v.extend(diesels::all());
    v.extend(gasolines::all());
    v
}
