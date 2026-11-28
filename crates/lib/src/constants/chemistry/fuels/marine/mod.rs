pub mod hfo;
pub mod mdo;

use super::Fuel;


pub fn all() -> Vec<Fuel> {
    vec![hfo::fuel(), mdo::fuel()]
}
