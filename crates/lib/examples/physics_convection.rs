use sciforge_lib::physics::transport::thermal_conduction::newton_cooling;

fn main() {
    for (surface_k, expected_w) in [(310., 200.), (300., 0.), (290., -200.)] {
        let watts = newton_cooling(10., 2., surface_k, 300.);
        println!("Surface {surface_k} K: outward heat transfer {watts} W");
        assert!((watts - expected_w).abs() < 1e-12);
    }
}
