//! Find the current through a 300 ohm resistor supplied with 9 V.

use sciforge_lib::physics::electronics::circuits::ohm_current;

fn main() {
    let result = ohm_current(9., 300.);
    let expected: f64 = 0.03;
    println!("{result} A");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
