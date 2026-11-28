pub mod cng;
pub mod lng;
pub mod lpg;

use super::Fuel;


pub fn all() -> Vec<Fuel> {
    vec![lpg::fuel(), cng::fuel(), lng::fuel()]
}
