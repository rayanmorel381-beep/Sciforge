//! Unconstrained nonlinear least squares for small dense parameter vectors.
use crate::maths::linalg::qr_solve;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FitStop {
    GradientTolerance,
    StepTolerance,
    IterationLimit,
    Stalled,
}
pub struct FitReport {
    pub parameters: Vec<f64>,
    pub residual_norm: f64,
    pub iterations: usize,
    pub stop: FitStop,
}
fn norm(x: &[f64]) -> f64 {
    x.iter().fold(0_f64, |v, z| v.hypot(*z))
}

/// Fits user-supplied residuals using a forward-difference Jacobian and an
/// augmented QR solve. Scale residuals by measurement uncertainty for weighted fits.
/// Each accepted or rejected trial counts against max_iterations.
pub fn levenberg_marquardt(
    initial: &[f64],
    residual: impl Fn(&[f64]) -> Vec<f64>,
    tolerance: f64,
    max_iterations: usize,
) -> Result<FitReport, &'static str> {
    if initial.is_empty()
        || initial.iter().any(|x| !x.is_finite())
        || !tolerance.is_finite()
        || tolerance <= 0.
    {
        return Err("invalid fit parameters");
    }
    let mut x = initial.to_vec();
    let mut r = residual(&x);
    let m = r.len();
    let n = x.len();
    let mut cost = norm(&r);
    if m == 0 || !cost.is_finite() {
        return Err("invalid initial residuals");
    }
    let mut lambda = 1e-3_f64;
    let mut iterations = 0;
    let mut stop = FitStop::IterationLimit;
    while iterations < max_iterations {
        let mut jac = vec![vec![0.; n]; m + n];
        let mut shifted = x.clone();
        for j in 0..n {
            shifted[j] = x[j] + f64::EPSILON.sqrt() * x[j].abs().max(1.);
            let h = shifted[j] - x[j];
            let v = residual(&shifted);
            shifted[j] = x[j];
            if v.len() != m {
                return Err("residual size changed");
            }
            for i in 0..m {
                jac[i][j] = (v[i] - r[i]) / h;
                if !jac[i][j].is_finite() {
                    return Err("nonfinite Jacobian");
                }
            }
        }
        let mut gradient = 0_f64;
        for j in 0..n {
            let g: f64 = (0..m).map(|i| jac[i][j] * r[i]).sum();
            if !g.is_finite() {
                return Err("gradient overflow");
            }
            gradient = gradient.max(g.abs());
            let column = (0..m).fold(0_f64, |a, i| a.hypot(jac[i][j]));
            jac[m + j][j] = lambda.sqrt() * column.max(1.);
        }
        if gradient <= tolerance {
            stop = FitStop::GradientTolerance;
            break;
        }
        let mut rhs: Vec<_> = r.iter().map(|v| -v).collect();
        rhs.resize(m + n, 0.);
        let step = qr_solve(&jac, &rhs);
        iterations += 1;
        let trial: Vec<_> = x.iter().zip(&step).map(|(x, d)| x + d).collect();
        if trial.iter().all(|p| p.is_finite()) {
            let new_r = residual(&trial);
            if new_r.len() != m {
                return Err("residual size changed");
            }
            let new_cost = norm(&new_r);
            if new_cost.is_finite() && new_cost < cost {
                x = trial;
                r = new_r;
                cost = new_cost;
                lambda = (lambda / 3.).max(1e-16);
                if norm(&step) <= tolerance * (norm(&x) + tolerance) {
                    stop = FitStop::StepTolerance;
                    break;
                }
                continue;
            }
        }
        lambda *= 10.;
        if lambda > 1e30 {
            stop = FitStop::Stalled;
            break;
        }
    }
    Ok(FitReport {
        parameters: x,
        residual_norm: cost,
        iterations,
        stop,
    })
}
