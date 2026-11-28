//! Correct bulk diffusivity for a porous medium with porosity 0.4 and tortuosity factor 2.

use sciforge_lib::chemistry::transport::diffusion::effective_diffusivity;

fn main() {
    let result = effective_diffusivity(2e-9, 0.4, 2.);
    let expected: f64 = 4e-10;
    println!("{result} m²/s");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
