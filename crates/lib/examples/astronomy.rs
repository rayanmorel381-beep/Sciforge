use sciforge_lib::astronomy::transit::{Orbit, Transit};

fn main() -> Result<(), &'static str> {
    let orbit = Orbit {
        periastron_epoch: 0.,
        period: 4.,
        semi_major_axis: 8.,
        eccentricity: 0.,
        inclination_rad: 88_f64.to_radians(),
        argument_periastron_rad: std::f64::consts::FRAC_PI_2,
    };
    let star_and_planet = Transit {
        radius_ratio: 0.15,
        u1: 0.4,
        u2: 0.2,
    };
    let days = [0., 0.075, 0.083, 0.090];
    let flux = star_and_planet.light_curve(orbit, &days)?;
    let reference = [
        0.9735097979452751,
        0.9900363157910109,
        0.9972136763375661,
        1.,
    ];
    for ((day, value), expected) in days.into_iter().zip(flux).zip(reference) {
        println!("{day:.3} d  relative flux {value:.9}");
        assert!((value - expected).abs() < 2e-8);
    }
    Ok(())
}
