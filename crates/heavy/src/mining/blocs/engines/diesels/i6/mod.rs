pub mod turbo;

pub use turbo::*;

pub fn all() -> Vec<crate::components::powertrain::engines::thermals::assemblies::bloc::Bloc> {
    let mut v = Vec::new();
    v.extend(turbo::all());
    v
}