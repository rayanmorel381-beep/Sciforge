//! Annual field-scale soil loss with two cover scenarios.

use sciforge_lib::geology::erosion::usle_soil_loss;

fn main() {
    let field_ha = 12.;
    for (cover_factor, expected_tonnes) in [(1., 72.), (0.25, 18.)] {
        let tonnes_per_ha = usle_soil_loss(100., 0.03, 2., cover_factor, 1.);
        let field_loss = tonnes_per_ha * field_ha;
        println!("Cover factor {cover_factor}: {field_loss} tonnes/year over {field_ha} ha");
        assert!((field_loss - expected_tonnes).abs() < 1e-12);
    }
}
