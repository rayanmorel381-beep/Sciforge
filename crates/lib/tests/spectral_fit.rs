#![cfg(feature = "maths")]
use sciforge_lib::maths::{
    interpolation::pchip_interpolate, optimization::nonlinear_fit::*, signal::periodograms::*,
};
use std::f64::consts::TAU;
#[test]
fn uneven_grid_pchip() {
    let (x, y) = (&[0., 1., 3.][..], &[0., 1., 2.][..]);
    assert!((pchip_interpolate(x, y, 0.5) - (0.5 + (7. / 6. - 9. / 13.) / 8.)).abs() < 1e-14);
    assert_eq!(pchip_interpolate(&[0., 2.], &[2., 6.], 1.), 4.);
    assert!(pchip_interpolate(&[], &[], 0.).is_nan());
    assert!(pchip_interpolate(&[1., 1.], &[1., 2.], 1.).is_nan());
}
#[test]
fn recover_period_with_gaps_and_outlier() {
    let t = [0., 0.4, 1.1, 2.6, 5.2, 6.7, 8.8, 10.1, 12.4, 16.2, 20.5];
    let mut y: Vec<_> = t.iter().map(|t| 4. + (TAU * t / 3.7).sin()).collect();
    y[3] += 10.;
    let mut sigma = [1.; 11];
    sigma[3] = 1e6;
    let p = lomb_scargle(&t, &y, Some(&sigma), &[0.12, 1. / 3.7, 0.41]).unwrap();
    assert!(p[1] > 0.99999 && p[1] > p[0] && p[1] > p[2]);
    assert!(lomb_scargle(&t, &y, Some(&[0.; 11]), &[1.]).is_err());
}
#[test]
fn welch_sine_power() {
    for n in [63usize, 64] {
        let fs = n as f64;
        let x: Vec<_> = (0..3 * n)
            .map(|i| 3. + (TAU * 7. * i as f64 / fs).sin())
            .collect();
        let p = welch_psd(&x, fs, n, n / 2).unwrap();
        assert!(p.segments >= 4);
        let peak = (0..p.frequency_hz.len())
            .max_by(|&a, &b| p.power_per_hz[a].total_cmp(&p.power_per_hz[b]))
            .unwrap();
        assert_eq!(p.frequency_hz[peak], 7.);
        assert!((p.power_per_hz.iter().sum::<f64>() * fs / n as f64 - 0.5).abs() < 1e-10);
    }
    assert!(welch_psd(&[1., 2.], 2., 2, 2).is_err());
}
#[test]
fn cooling_fit() {
    let f = |p: &[f64]| {
        (0..25)
            .map(|i| {
                let t = i as f64 / 2.;
                p[0] + p[1] * (-t / p[2]).exp() - (20. + 70. * (-t / 3.).exp())
            })
            .collect()
    };
    let r = levenberg_marquardt(&[10., 50., 2.], f, 1e-9, 100).unwrap();
    assert!(matches!(
        r.stop,
        FitStop::GradientTolerance | FitStop::StepTolerance
    ));
    for (a, b) in r.parameters.iter().zip([20., 70., 3.]) {
        assert!((a - b).abs() < 1e-7);
    }
    assert!(r.residual_norm < 1e-7);
    assert_eq!(
        levenberg_marquardt(&[10., 50., 2.], f, 1e-9, 0)
            .unwrap()
            .stop,
        FitStop::IterationLimit
    );
}
