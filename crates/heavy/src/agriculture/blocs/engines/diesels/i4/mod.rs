pub mod na;
pub mod turbo;
pub mod supercharged;

pub use na::*;
pub use turbo::*;
pub use supercharged::*;

pub fn all() -> Vec<crate::components::powertrain::engines::thermals::assemblies::bloc::Bloc> {
    let mut v = Vec::new();
    v.extend(na::all());
    v.extend(turbo::all());
    v.extend(supercharged::all());
    v
}