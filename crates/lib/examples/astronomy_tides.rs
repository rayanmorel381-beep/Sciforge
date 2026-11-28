use sciforge_lib::astronomy::tides::{neap_tide_amplitude, spring_tide_amplitude};

fn main() {
    let spring = spring_tide_amplitude(0.6, 0.2);
    let neap = neap_tide_amplitude(0.6, 0.2);
    println!("Ideal spring and neap amplitudes: {spring} m and {neap} m");
    assert!((spring - 0.8).abs() < 1e-12 && (neap - 0.4).abs() < 1e-12);
}
