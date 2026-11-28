//! From preferred walking speed to stride length.

use sciforge_lib::biology::biomechanics::gait::{
    froude_number, stride_length_walking, walking_speed_preferred,
};

fn main() {
    for leg_m in [0.7, 0.9, 1.1] {
        let speed = walking_speed_preferred(leg_m);
        let froude = froude_number(speed, leg_m);
        let stride = stride_length_walking(leg_m, froude);
        println!("Leg {leg_m} m: speed {speed} m/s, stride {stride} m");
        assert!((froude - 0.25).abs() < 1e-12 && (stride - leg_m).abs() < 1e-12);
    }
}
