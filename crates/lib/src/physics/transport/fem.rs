//! Steady isotropic heat conduction on linear triangular elements of unit thickness.
//! Coordinates in m, conductivity in W/(m K), uniform source in W/m³.
//! Unconstrained boundary edges are insulated.
use crate::maths::sparse::{SparseMatrix, StopReason, gmres_operator};
use std::collections::BTreeMap;
pub fn steady_heat_2d(
    nodes: &[[f64; 2]],
    triangles: &[[usize; 3]],
    conductivity: f64,
    source: f64,
    fixed: &[(usize, f64)],
) -> Result<Vec<f64>, &'static str> {
    let n = nodes.len();
    if n == 0
        || triangles.is_empty()
        || fixed.is_empty()
        || nodes.iter().flatten().any(|v| !v.is_finite())
        || !source.is_finite()
        || !(conductivity.is_finite() && conductivity > 0.)
    {
        return Err("invalid mesh or material");
    }
    let mut bc = vec![None; n];
    for &(i, t) in fixed {
        if i >= n || !t.is_finite() || bc[i].replace(t).is_some() {
            return Err("invalid boundary condition");
        }
    }
    let mut rhs = vec![0.; n];
    let mut matrix = BTreeMap::new();
    let mut neighbors = vec![Vec::new(); n];
    for &ids in triangles {
        if ids.iter().any(|i| *i >= n) {
            return Err("invalid triangle index");
        }
        let [a, b, c] = ids.map(|i| nodes[i]);
        let twice = ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs();
        if !twice.is_finite() || twice == 0. {
            return Err("degenerate triangle");
        }
        let grad = [
            [b[1] - c[1], c[0] - b[0]],
            [c[1] - a[1], a[0] - c[0]],
            [a[1] - b[1], b[0] - a[0]],
        ];
        for (i, &row) in ids.iter().enumerate() {
            neighbors[row].extend(ids);
            if bc[row].is_some() {
                continue;
            }
            rhs[row] += source * twice / 6.;
            for (j, &col) in ids.iter().enumerate() {
                let k = conductivity * (grad[i][0] * grad[j][0] + grad[i][1] * grad[j][1])
                    / (2. * twice);
                if let Some(t) = bc[col] {
                    rhs[row] -= k * t;
                } else {
                    *matrix.entry((row, col)).or_insert(0.) += k;
                }
            }
        }
    }
    let mut stack: Vec<usize> = fixed.iter().map(|v| v.0).collect();
    let mut visited = vec![false; n];
    while let Some(i) = stack.pop() {
        if !visited[i] {
            visited[i] = true;
            stack.extend(&neighbors[i]);
        }
    }
    if visited.contains(&false) {
        return Err("unanchored mesh component");
    }
    for &(i, t) in fixed {
        matrix.insert((i, i), 1.);
        rhs[i] = t;
    }
    let mut entries: Vec<_> = matrix.into_iter().map(|((i, j), v)| (i, j, v)).collect();
    let a = SparseMatrix::from_triplets(n, n, &mut entries);
    let tol = 1e-11 * rhs.iter().fold(0.0_f64, |r, v| r.hypot(*v)).max(1.);
    let report = gmres_operator(&rhs, tol, 10 * n, 32, |x| a.mul_vec(x), |x| x.to_vec())?;
    if report.status == StopReason::Converged {
        Ok(report.solution)
    } else {
        Err("heat solve did not converge")
    }
}
