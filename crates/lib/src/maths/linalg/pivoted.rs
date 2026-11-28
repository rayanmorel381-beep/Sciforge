#[inline]
#[must_use]
pub fn forward_substitution(l: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let n = b.len();
    let mut y = vec![0.0; n];
    for i in 0..n {
        let mut sum = 0.0;
        for (&lij, &yj) in l[i][..i].iter().zip(&y[..i]) {
            sum += lij * yj;
        }
        y[i] = (b[i] - sum) / l[i][i];
    }
    y
}

#[inline]
#[must_use]
pub fn back_substitution(u: &[Vec<f64>], y: &[f64]) -> Vec<f64> {
    let n = y.len();
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let mut sum = 0.0;
        for (&uij, &xj) in u[i][(i + 1)..].iter().zip(&x[(i + 1)..]) {
            sum += uij * xj;
        }
        x[i] = (y[i] - sum) / u[i][i];
    }
    x
}

#[inline]
#[must_use]
pub fn lu_decompose_partial_pivot(a: &[Vec<f64>]) -> (Vec<Vec<f64>>, Vec<Vec<f64>>, Vec<usize>) {
    let n = a.len();
    let mut work = a.to_vec();
    let mut l = vec![vec![0.0; n]; n];
    let mut perm: Vec<usize> = (0..n).collect();
    for k in 0..n {
        let mut max_row = k;
        for i in (k + 1)..n {
            if work[i][k].abs() > work[max_row][k].abs() {
                max_row = i;
            }
        }
        work.swap(k, max_row);
        l.swap(k, max_row);
        perm.swap(k, max_row);
        l[k][k] = 1.0;
        for i in (k + 1)..n {
            if work[k][k].abs() < 1e-30 {
                continue;
            }
            l[i][k] = work[i][k] / work[k][k];
            let lik = l[i][k];
            let (top, bot) = work.split_at_mut(i);
            for (d, &s) in bot[0][k..n].iter_mut().zip(&top[k][k..n]) {
                *d -= lik * s;
            }
        }
    }
    (l, work, perm)
}

#[cfg(any(feature = "geology", feature = "chemistry"))]
pub(crate) struct Factorization {
    lower: Vec<Vec<f64>>,
    upper: Vec<Vec<f64>>,
    perm: Vec<usize>,
}
#[cfg(any(feature = "geology", feature = "chemistry"))]
impl Factorization {
    pub(crate) fn new(a: &[Vec<f64>]) -> Result<Self, &'static str> {
        if a.is_empty()
            || a.iter()
                .any(|r| r.len() != a.len() || r.iter().any(|x| !x.is_finite()))
        {
            return Err("invalid coefficient matrix");
        }
        let (lower, upper, perm) = lu_decompose_partial_pivot(a);
        if upper
            .iter()
            .enumerate()
            .any(|(i, r)| !r[i].is_finite() || r[i].abs() < 1e-30)
        {
            return Err("singular coefficient matrix");
        }
        Ok(Self { lower, upper, perm })
    }
    pub(crate) fn solve(&self, b: &[f64]) -> Result<Vec<f64>, &'static str> {
        if b.len() != self.perm.len() {
            return Err("invalid right-hand side");
        }
        let ordered = self.perm.iter().map(|&i| b[i]).collect::<Vec<_>>();
        let x = back_substitution(&self.upper, &forward_substitution(&self.lower, &ordered));
        if !x.iter().all(|v| v.is_finite()) {
            return Err("nonfinite linear solution");
        }
        Ok(x)
    }
}
