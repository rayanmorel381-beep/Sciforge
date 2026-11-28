//! Predict the tone heard by a stationary listener as a 440 Hz source approaches at 30 m/s.

use sciforge_lib::physics::acoustics::doppler::doppler_approaching;

fn main() {
    let result = doppler_approaching(440., 330., 30.);
    let expected: f64 = 484.;
    println!("{result} Hz");
    assert!((result - expected).abs() <= expected.abs() * 1e-8);
}
