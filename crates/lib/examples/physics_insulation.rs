//! Combine two plane insulating layers in series using area-normalized thermal resistance.

use sciforge_lib::physics::transport::thermal_conduction::series_thermal_resistance;

fn main() {
    let result = series_thermal_resistance(&[0.1, 0.02], &[0.2, 0.04]);
    let expected: f64 = 1.;
    println!("{result} m² K/W");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
