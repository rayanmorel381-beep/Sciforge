use sciforge_lib::biology::ethology::learning::classical_conditioning_rescorla_wagner;

fn main() {
    let mut association = 0.;
    for trial in 1..=3 {
        association = classical_conditioning_rescorla_wagner(association, 0.5, 1., 1.);
        println!("Trial {trial}: association {association}");
    }
    assert!((association - 0.875).abs() < 1e-12);
}
