//! Acceptance cone of a step-index optical fibre in two media.

use sciforge_lib::physics::optics::devices::{fiber_acceptance_angle, fiber_numerical_aperture};

fn main() {
    let aperture = fiber_numerical_aperture(1.5, 1.2);
    for (medium_index, expected_deg) in [(1., 64.15806724), (1.5, 36.86989765)] {
        let angle_deg = fiber_acceptance_angle(aperture, medium_index).to_degrees();
        println!("External index {medium_index}: acceptance half-angle {angle_deg}°");
        assert!((angle_deg - expected_deg).abs() < 1e-7);
    }
}
