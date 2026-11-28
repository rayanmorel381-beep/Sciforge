pub mod i6;
pub mod v8;
pub mod v10;
pub mod v12;
pub mod v16;

pub fn all() -> Vec<crate::components::powertrain::engines::thermals::assemblies::bloc::Bloc> {
    let mut v = Vec::new();
    v.extend(i6::all());
    v.extend(v8::all());
    v.extend(v10::all());
    v.extend(v12::all());
    v.extend(v16::all());
    v
}
