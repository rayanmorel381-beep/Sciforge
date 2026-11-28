pub mod i4;
pub mod i6;
pub mod v6;

pub fn all() -> Vec<crate::components::powertrain::engines::thermals::assemblies::bloc::Bloc> {
    let mut v = Vec::new();
    v.extend(i4::all());
    v.extend(i6::all());
    v.extend(v6::all());
    v
}
