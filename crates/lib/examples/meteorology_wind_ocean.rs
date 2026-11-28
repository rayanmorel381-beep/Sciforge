//! From surface wind to vertically integrated Ekman transport.

use sciforge_lib::meteorology::{ocean::ekman_transport, winds::wind_stress};

fn main() {
    let stress = wind_stress(1.2, 0.0015, 10.);
    for (coriolis, expected) in [(1e-4, 1.8), (-1e-4, -1.8)] {
        let transport = ekman_transport(stress, coriolis, 1000.);
        println!("Coriolis {coriolis} /s: signed transport {transport} m²/s");
        assert!((transport - expected).abs() < 1e-12);
    }
}
