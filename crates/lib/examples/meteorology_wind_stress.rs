use sciforge_lib::meteorology::winds::wind_stress;

fn main() {
    for (speed, expected) in [(10., 0.18), (20., 0.72)] {
        let stress = wind_stress(1.2, 0.0015, speed);
        println!("Wind {speed} m/s: stress {stress} Pa");
        assert!((stress - expected).abs() < 1e-12);
    }
}
