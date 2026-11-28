//! Dense, time-independent Lindblad equation with hbar = 1. Matrices are
//! square, row-major. Collapse operators include the square root of the rate.
use crate::maths::complex::Complex;

fn product(a: &[Complex], b: &[Complex], n: usize) -> Vec<Complex> {
    let mut out = vec![Complex::zero(); a.len()];
    for i in 0..n {
        for k in 0..n {
            for j in 0..n {
                out[i * n + j] = out[i * n + j] + a[i * n + k] * b[k * n + j];
            }
        }
    }
    out
}
fn shifted(state: &[Complex], slope: &[Complex], h: f64) -> Vec<Complex> {
    state
        .iter()
        .zip(slope)
        .map(|(&x, &d)| x + d * Complex::new(h, 0.))
        .collect()
}
/// Integrates a density matrix over a duration with fixed-step RK4.
/// Choose steps to resolve the fastest Hamiltonian or dissipative timescale.
pub fn evolve(
    n: usize,
    h: &[Complex],
    rho: &[Complex],
    collapse: &[Vec<Complex>],
    duration: f64,
    steps: usize,
) -> Result<Vec<Complex>, &'static str> {
    if n == 0
        || steps == 0
        || !duration.is_finite()
        || duration < 0.
        || n.checked_mul(n) != Some(h.len())
        || rho.len() != h.len()
        || collapse.iter().any(|c| c.len() != h.len())
    {
        return Err("invalid dimensions or time grid");
    }
    let finite = |z: &Complex| z.re.is_finite() && z.im.is_finite();
    if !h
        .iter()
        .chain(rho)
        .chain(collapse.iter().flatten())
        .all(finite)
    {
        return Err("non-finite operator");
    }
    let generator = generator(n, collapse);
    let derivative = |r: &[Complex]| generator(h, r);
    let dt = duration / steps as f64;
    let mut r = rho.to_vec();
    for _ in 0..steps {
        let a = derivative(&r);
        let b = derivative(&shifted(&r, &a, dt / 2.));
        let c = derivative(&shifted(&r, &b, dt / 2.));
        let d = derivative(&shifted(&r, &c, dt));
        for i in 0..r.len() {
            r[i] = r[i]
                + (a[i] + (b[i] + c[i]) * Complex::new(2., 0.) + d[i]) * Complex::new(dt / 6., 0.);
        }
        if !r.iter().all(finite) {
            return Err("non-finite RK4 solution");
        }
    }
    Ok(r)
}

fn generator(
    n: usize,
    collapse: &[Vec<Complex>],
) -> impl Fn(&[Complex], &[Complex]) -> Vec<Complex> + '_ {
    let operators: Vec<_> = collapse
        .iter()
        .map(|c| {
            let adj: Vec<_> = (0..c.len())
                .map(|i| c[(i % n) * n + i / n].conj())
                .collect();
            let rate = product(&adj, c, n);
            (c, adj, rate)
        })
        .collect();
    move |h: &[Complex], r: &[Complex]| {
        let mut dr = product(h, r, n);
        for (v, rh) in dr.iter_mut().zip(product(r, h, n)) {
            *v = Complex::new(0., -1.) * (*v - rh);
        }
        for (c, adj, rate) in &operators {
            let jump = product(&product(c, r, n), adj, n);
            let left = product(rate, r, n);
            let right = product(r, rate, n);
            for i in 0..dr.len() {
                dr[i] = dr[i] + jump[i] - (left[i] + right[i]) * Complex::new(0.5, 0.);
            }
        }
        dr
    }
}

/// Complex expectation values Tr(rho O), sampled at each requested time.
pub fn driven_observables(
    n: usize,
    hamiltonian: impl Fn(f64) -> Vec<Complex>,
    rho: &[Complex],
    collapse: &[Vec<Complex>],
    times: &[f64],
    substeps: usize,
    observables: &[Vec<Complex>],
) -> Result<Vec<Vec<Complex>>, &'static str> {
    let len = n.checked_mul(n).ok_or("dimension overflow")?;
    if n == 0
        || rho.len() != len
        || substeps == 0
        || times.is_empty()
        || times.iter().any(|t| !t.is_finite())
        || times.windows(2).any(|t| t[1] <= t[0])
        || collapse.iter().chain(observables).any(|o| o.len() != len)
    {
        return Err("invalid time series or dimensions");
    }
    let finite = |z: &Complex| z.re.is_finite() && z.im.is_finite();
    if !rho
        .iter()
        .chain(collapse.iter().flatten())
        .chain(observables.iter().flatten())
        .all(finite)
    {
        return Err("nonfinite input");
    }
    let generator = generator(n, collapse);
    let h_at = |t| {
        let h = hamiltonian(t);
        if h.len() != len || !h.iter().all(finite) {
            return Err("invalid Hamiltonian");
        }
        Ok(h)
    };
    let sample = |r: &[Complex]| {
        observables
            .iter()
            .map(|o| {
                r.iter()
                    .enumerate()
                    .fold(Complex::zero(), |v, (i, &z)| v + z * o[(i % n) * n + i / n])
            })
            .collect()
    };
    let mut r = rho.to_vec();
    let mut output = vec![sample(&r)];
    for interval in times.windows(2) {
        let dt = (interval[1] - interval[0]) / substeps as f64;
        for k in 0..substeps {
            let t = interval[0] + k as f64 * dt;
            let hm = h_at(t + dt / 2.)?;
            let a = generator(&h_at(t)?, &r);
            let b = generator(&hm, &shifted(&r, &a, dt / 2.));
            let c = generator(&hm, &shifted(&r, &b, dt / 2.));
            let d = generator(&h_at(t + dt)?, &shifted(&r, &c, dt));
            for i in 0..len {
                r[i] = r[i]
                    + (a[i] + (b[i] + c[i]) * Complex::new(2., 0.) + d[i])
                        * Complex::new(dt / 6., 0.);
            }
            if !r.iter().all(finite) {
                return Err("nonfinite solution");
            }
        }
        output.push(sample(&r));
    }
    Ok(output)
}

/// Unique stationary density matrix from L(rho)=0 and Tr(rho)=1.
pub fn stationary_state(
    n: usize,
    h: &[Complex],
    collapse: &[Vec<Complex>],
) -> Result<Vec<Complex>, &'static str> {
    let m = n.checked_mul(n).ok_or("dimension overflow")?;
    if n == 0
        || h.len() != m
        || collapse.iter().any(|c| c.len() != m)
        || h.iter()
            .chain(collapse.iter().flatten())
            .any(|z| !z.norm().is_finite())
    {
        return Err("invalid generator");
    }
    let apply = generator(n, collapse);
    let mut a = vec![vec![Complex::zero(); m + 1]; m];
    for j in 0..m {
        let mut basis = vec![Complex::zero(); m];
        basis[j] = Complex::one();
        for (i, v) in apply(h, &basis).into_iter().enumerate().skip(1) {
            a[i][j] = v;
        }
        if j / n == j % n {
            a[0][j] = Complex::one();
        }
    }
    a[0][m] = Complex::one();
    for row in &mut a {
        let scale = row[..m].iter().map(Complex::norm).fold(0., f64::max);
        if scale == 0. {
            return Err("non-unique stationary state");
        }
        for v in row {
            *v = *v * Complex::new(1. / scale, 0.);
        }
    }
    for j in 0..m {
        let pivot = (j..m)
            .max_by(|&x, &y| a[x][j].norm().total_cmp(&a[y][j].norm()))
            .unwrap();
        a.swap(j, pivot);
        let v = a[j][j];
        if v.norm() < f64::EPSILON * m as f64 {
            return Err("singular stationary equation");
        }
        for x in &mut a[j][j..] {
            *x = *x / v;
        }
        let row = a[j].clone();
        for (i, r) in a.iter_mut().enumerate() {
            if i != j {
                let factor = r[j];
                for k in j..=m {
                    r[k] = r[k] - factor * row[k];
                }
            }
        }
    }
    Ok(a.iter().map(|r| r[m]).collect())
}

/// First-order quantum-jump trajectory with user-supplied uniform draws in [0,1).
/// Choose dt small relative to both coherent evolution and jump rates.
pub fn quantum_trajectory(
    h: &[Complex],
    initial: &[Complex],
    collapse: &[Vec<Complex>],
    dt: f64,
    steps: usize,
    mut uniform: impl FnMut() -> f64,
) -> Result<Vec<Vec<Complex>>, &'static str> {
    let n = initial.len();
    if n == 0
        || n.checked_mul(n) != Some(h.len())
        || collapse.iter().any(|c| c.len() != h.len())
        || !(dt > 0. && dt.is_finite())
    {
        return Err("invalid trajectory parameters");
    }
    let apply = |a: &[Complex], v: &[Complex]| {
        a.chunks_exact(n)
            .map(|row| {
                row.iter()
                    .zip(v)
                    .fold(Complex::zero(), |x, (&a, &b)| x + a * b)
            })
            .collect::<Vec<_>>()
    };
    let normalize = |v: &mut [Complex]| {
        let norm = v.iter().map(Complex::norm_sq).sum::<f64>().sqrt();
        if !norm.is_finite() || norm == 0. {
            return Err("invalid state norm");
        }
        for x in v {
            *x = *x * Complex::new(1. / norm, 0.);
        }
        Ok(())
    };
    let mut state = initial.to_vec();
    normalize(&mut state)?;
    let mut series = vec![state.clone()];
    for _ in 0..steps {
        let jumps: Vec<_> = collapse.iter().map(|c| apply(c, &state)).collect();
        let rates: Vec<_> = jumps
            .iter()
            .map(|v| dt * v.iter().map(Complex::norm_sq).sum::<f64>())
            .collect();
        if !(..=1.).contains(&rates.iter().sum::<f64>()) {
            return Err("jump probability exceeds one");
        }
        let mut draw = uniform();
        if !(0. ..1.).contains(&draw) {
            return Err("invalid uniform draw");
        }
        if let Some(i) = rates.iter().position(|p| {
            draw -= p;
            draw < 0.
        }) {
            state = jumps[i].clone();
        } else {
            let mut update = apply(h, &state);
            for d in &mut update {
                *d = *d * Complex::new(0., -1.);
            }
            for (c, jump) in collapse.iter().zip(jumps) {
                for i in 0..n {
                    for j in 0..n {
                        update[i] =
                            update[i] - c[j * n + i].conj() * jump[j] * Complex::new(0.5, 0.);
                    }
                }
            }
            state = shifted(&state, &update, dt);
        }
        normalize(&mut state)?;
        series.push(state.clone());
    }
    Ok(series)
}
