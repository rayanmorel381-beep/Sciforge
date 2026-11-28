//! Update yesterday's wetness index after 5 mm of rain with daily retention 0.8.

use sciforge_lib::meteorology::precipitation::antecedent_precipitation_index;

fn main() {
    let result = antecedent_precipitation_index(20., 5., 0.8);
    let expected: f64 = 21.;
    println!("{result} mm");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
