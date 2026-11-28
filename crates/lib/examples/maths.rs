use sciforge_lib::maths::signal::periodograms::welch_psd;
use std::f64::consts::TAU;

fn main() -> Result<(), &'static str> {
    let sample_rate_hz = 64.;
    let samples: Vec<_> = (0..192)
        .map(|i| 3. + (TAU * 7. * f64::from(i) / sample_rate_hz).sin())
        .collect();
    let spectrum = welch_psd(&samples, sample_rate_hz, 64, 32)?;
    let bin_width = spectrum.frequency_hz[1] - spectrum.frequency_hz[0];
    let peak = spectrum
        .power_per_hz
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .ok_or("empty spectrum")?
        .0;
    let power = spectrum.power_per_hz.iter().sum::<f64>() * bin_width;
    println!(
        "Peak {:.3} Hz, integrated mean-square voltage {power:.6} V²",
        spectrum.frequency_hz[peak]
    );
    assert_eq!(spectrum.frequency_hz[peak], 7.);
    assert!((power - 0.5).abs() < 1e-10);
    Ok(())
}
