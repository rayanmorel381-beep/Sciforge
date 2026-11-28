#![cfg(feature = "biology")]

use sciforge_lib::biology::population;

#[test]
fn logistic_trajectory_matches_closed_form() {
    let trajectory = population::logistic_solve(10.0, 0.5, 100.0, 0.001, 2000);
    let expected = 100.0 / (1.0 + 9.0 * (-1.0_f64).exp());
    assert_eq!(trajectory.len(), 2001);
    assert!((trajectory[2000] - expected).abs() < 0.005);
    assert_eq!(population::logistic_growth(100.0, 0.5, 100.0), 0.0);
}

#[test]
fn interacting_populations_have_expected_rates() {
    let (prey, predators) = population::lotka_volterra(100.0, 10.0, 0.1, 0.02, 0.01, 0.3);
    assert!((prey + 10.0).abs() < 1e-12);
    assert!((predators - 7.0).abs() < 1e-12);
    let (first, second) =
        population::competitive_lotka_volterra(50.0, 20.0, 0.5, 0.3, 100.0, 80.0, 0.5, 0.4);
    assert!((first - 10.0).abs() < 1e-12);
    assert!((second - 3.0).abs() < 1e-12);
}

#[test]
fn leslie_projection_tracks_births_and_survivors() {
    let projected =
        population::leslie_matrix_multiply(&[vec![0.0, 2.0], vec![0.5, 0.0]], &[12.0, 3.0]);
    assert_eq!(projected, [6.0, 6.0]);
}
