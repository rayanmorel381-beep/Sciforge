//! Planar coordinates in a common projected coordinate system; distances,
//! grid spacings and search radii all use the same length unit.
#[derive(Debug, Clone, Copy)]
pub struct Sample {
    pub x: f64,
    pub y: f64,
    pub value: f64,
}
#[cfg(any(feature = "meteorology", feature = "geology"))]
impl Sample {
    pub(crate) fn valid(&self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.value.is_finite()
    }
    pub(crate) fn distance(&self, x: f64, y: f64) -> f64 {
        (self.x - x).hypot(self.y - y)
    }
}
#[derive(Debug, Clone, Copy)]
pub struct Grid {
    pub origin: [f64; 2],
    pub spacing: [f64; 2],
    pub columns: usize,
    pub rows: usize,
}
impl Grid {
    /// Evaluates each point in row-major order, x varying fastest.
    pub fn evaluate<T>(
        &self,
        mut f: impl FnMut(f64, f64) -> Result<T, &'static str>,
    ) -> Result<Vec<T>, &'static str> {
        if self.columns == 0
            || self.rows == 0
            || !self.spacing.iter().all(|x| x.is_finite() && *x > 0.)
            || !self.origin.iter().all(|x| x.is_finite())
        {
            return Err("invalid spatial grid");
        }
        let count = self
            .columns
            .checked_mul(self.rows)
            .ok_or("grid size overflow")?;
        let mut out = Vec::new();
        out.try_reserve_exact(count).map_err(|_| "grid too large")?;
        for j in 0..self.rows {
            for i in 0..self.columns {
                let x = self.origin[0] + i as f64 * self.spacing[0];
                let y = self.origin[1] + j as f64 * self.spacing[1];
                if !x.is_finite() || !y.is_finite() {
                    return Err("grid coordinate overflow");
                }
                out.push(f(x, y)?);
            }
        }
        Ok(out)
    }
}

#[cfg(any(feature = "meteorology", feature = "geology"))]
pub(crate) fn neighbors(
    samples: &[Sample],
    x: f64,
    y: f64,
    radius: f64,
) -> impl Iterator<Item = (&Sample, f64)> {
    samples.iter().filter_map(move |s| {
        let d = s.distance(x, y);
        (d <= radius).then_some((s, d))
    })
}
