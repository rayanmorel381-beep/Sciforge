//! Two-dimensional TMz Yee grid, SI units. Isotropic nondispersive
//! dielectrics, vacuum permeability and first-order Mur absorbing edges.
//! Nodes use index y*columns+x. Hx is staggered along y, Hy along x.
use crate::constants::{C, EPSILON_0, MU_0};
#[derive(Clone, Copy)]
pub struct Current {
    pub x: usize,
    pub y: usize,
    /// Impressed Jz at the half time step (A/m²).
    pub density: f64,
}
pub struct YeeGrid {
    columns: usize,
    rows: usize,
    dx: f64,
    dy: f64,
    dt: f64,
    epsilon_r: Vec<f64>,
    electric: Vec<f64>,
    previous: Vec<f64>,
    hx: Vec<f64>,
    hy: Vec<f64>,
}
impl YeeGrid {
    pub fn new(
        columns: usize,
        rows: usize,
        dx: f64,
        dy: f64,
        dt: f64,
        epsilon_r: Vec<f64>,
    ) -> Result<Self, &'static str> {
        if columns < 3
            || rows < 3
            || columns.checked_mul(rows) != Some(epsilon_r.len())
            || ![dx, dy, dt].iter().all(|&v| v > 0. && v.is_finite())
            || epsilon_r.iter().any(|&v| !(v > 0. && v.is_finite()))
        {
            return Err("invalid Yee grid or material");
        }
        let fastest = C / epsilon_r
            .iter()
            .copied()
            .fold(f64::INFINITY, f64::min)
            .sqrt();
        if dt * fastest * (1. / dx).hypot(1. / dy) > 1. {
            return Err("time step exceeds the Courant limit");
        }
        let n = epsilon_r.len();
        Ok(Self {
            columns,
            rows,
            dx,
            dy,
            dt,
            epsilon_r,
            electric: vec![0.; n],
            previous: vec![0.; n],
            hx: vec![0.; n],
            hy: vec![0.; n],
        })
    }
    pub fn electric_z(&self) -> &[f64] {
        &self.electric
    }
    /// Hx at y+1/2 and Hy at x+1/2, in A/m. The final row of Hx and
    /// final column of Hy are padding in the row-major storage.
    pub fn magnetic_half_step(&self) -> (&[f64], &[f64]) {
        (&self.hx, &self.hy)
    }
    /// Advance E by dt, and H from t-dt/2 to t+dt/2.
    pub fn step(&mut self, sources: &[Current]) -> Result<(), &'static str> {
        if sources.iter().any(|s| {
            s.x == 0
                || s.x >= self.columns - 1
                || s.y == 0
                || s.y >= self.rows - 1
                || !s.density.is_finite()
        }) {
            return Err("source must be finite and inside the grid");
        }
        let w = self.columns;
        let h = self.rows;
        std::mem::swap(&mut self.previous, &mut self.electric);
        let old = &self.previous;
        let e = &mut self.electric;
        let ch = self.dt / MU_0;
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if y + 1 < h {
                    self.hx[i] -= ch * (old[i + w] - old[i]) / self.dy;
                }
                if x + 1 < w {
                    self.hy[i] += ch * (old[i + 1] - old[i]) / self.dx;
                }
            }
        }
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let i = y * w + x;
                let curl = (self.hy[i] - self.hy[i - 1]) / self.dx
                    - (self.hx[i] - self.hx[i - w]) / self.dy;
                e[i] = old[i] + self.dt / (EPSILON_0 * self.epsilon_r[i]) * curl;
            }
        }
        for source in sources {
            let i = source.y * w + source.x;
            e[i] -= self.dt / (EPSILON_0 * self.epsilon_r[i]) * source.density;
        }
        let mur = |edge: usize, inside: usize, d: f64, new: &[f64]| {
            let cd = C * self.dt / self.epsilon_r[edge].sqrt();
            old[inside] + (cd - d) / (cd + d) * (new[inside] - old[edge])
        };
        for x in 1..w - 1 {
            let top = (h - 1) * w + x;
            e[x] = mur(x, x + w, self.dy, e);
            e[top] = mur(top, top - w, self.dy, e);
        }
        for y in 1..h - 1 {
            let left = y * w;
            let right = left + w - 1;
            e[left] = mur(left, left + 1, self.dx, e);
            e[right] = mur(right, right - 1, self.dx, e);
        }
        for (i, ix, iy) in [
            (0, 1, w),
            (w - 1, w - 2, 2 * w - 1),
            ((h - 1) * w, (h - 1) * w + 1, (h - 2) * w),
            (w * h - 1, w * h - 2, (h - 1) * w - 1),
        ] {
            e[i] = (mur(i, ix, self.dx, e) + mur(i, iy, self.dy, e)) / 2.;
        }
        Ok(())
    }
    /// Instantaneous +x Poynting flux across an interior vertical line at
    /// x+1/2, integrated over node-centred y cells [first_row,end_row), W/m.
    pub fn flux_x(&self, x: usize, first_row: usize, end_row: usize) -> Result<f64, &'static str> {
        if x >= self.columns - 1 || end_row > self.rows || first_row >= end_row {
            return Err("invalid flux monitor");
        }
        Ok((first_row..end_row)
            .map(|y| {
                let i = y * self.columns + x;
                let e = (self.electric[i]
                    + self.previous[i]
                    + self.electric[i + 1]
                    + self.previous[i + 1])
                    * 0.25;
                -e * self.hy[i] * self.dy
            })
            .sum())
    }
}
