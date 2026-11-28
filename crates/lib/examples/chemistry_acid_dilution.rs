//! Calculate the pH increase after tenfold dilution of an ideal strong monoprotic acid.

use sciforge_lib::chemistry::acid_base::equilibria::ph_strong_acid;

fn main() {
    let result = ph_strong_acid(0.001) - ph_strong_acid(0.01);
    let expected: f64 = 1.;
    println!("{result} pH units");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
