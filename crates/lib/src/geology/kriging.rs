//! Isotropic ordinary kriging, exact interpolation at observed sites.
use crate::{
    maths::linalg::pivoted::Factorization,
    maths::interpolation::spatial::{Grid, Sample},
};
#[derive(Debug, Clone, Copy)]
pub enum Shape {
    Spherical,
    Exponential,
    Gaussian,
}
#[derive(Debug, Clone, Copy)]
pub struct Variogram {
    pub shape: Shape,
    pub nugget: f64,
    pub partial_sill: f64,
    /// Spherical range or exponential/Gaussian scale length.
    pub range: f64,
}
impl Variogram {
    pub fn semivariance(&self, h: f64) -> Result<f64, &'static str> {
        if self.nugget < 0. || self.partial_sill <= 0. || self.range <= 0. || h < 0.
            || ![self.nugget, self.partial_sill, self.range, h]
                .iter()
                .all(|v| v.is_finite())
        {
            return Err("invalid variogram");
        }
        if h == 0. {
            return Ok(0.);
        }
        let t = h / self.range;
        let v = match self.shape {
            Shape::Spherical if t < 1. => 1.5 * t - 0.5 * t.powi(3),
            Shape::Spherical => 1.,
            Shape::Exponential => -(-t).exp_m1(),
            Shape::Gaussian => -(-t * t).exp_m1(),
        };
        Ok(self.nugget + self.partial_sill * v)
    }
}
/// Sample semivariances for distance bins [i*width,(i+1)*width).
pub fn empirical(
    samples: &[Sample],
    width: f64,
    bins: usize,
) -> Result<Vec<Option<(usize, f64)>>, &'static str> {
    if !(width.is_finite() && width > 0.) || bins == 0 || samples.iter().any(|s| !s.valid()) {
        return Err("invalid variogram bins or observations");
    }
    let mut sums = vec![(0, 0.); bins];
    for (i, a) in samples.iter().enumerate() {
        for b in &samples[..i] {
            let k = (a.distance(b.x, b.y) / width).floor() as usize;
            if let Some((n, sum)) = sums.get_mut(k) {
                *n += 1;
                *sum += 0.5 * (a.value - b.value).powi(2);
            }
        }
    }
    Ok(sums
        .into_iter()
        .map(|(n, s)| (n > 0).then(|| (n, s / n as f64)))
        .collect())
}
pub struct OrdinaryKriging<'a> {
    samples: &'a [Sample],
    model: Variogram,
    system: Factorization,
}
#[derive(Debug, Clone, Copy)]
pub struct Estimate {
    pub value: f64,
    pub variance: f64,
}
impl<'a> OrdinaryKriging<'a> {
    pub fn new(samples: &'a [Sample], model: Variogram) -> Result<Self, &'static str> {
        let n = samples.len();
        model.semivariance(0.)?;
        if n == 0 || samples.iter().any(|s| !s.valid()) {
            return Err("invalid observations");
        }
        let mut a = vec![vec![1.; n + 1]; n + 1];
        a[n][n] = 0.;
        for (i, s) in samples.iter().enumerate() {
            a[i][i] = 0.;
            for (j, o) in samples[..i].iter().enumerate() {
                let h = s.distance(o.x, o.y);
                if h == 0. {
                    return Err("duplicate observation site");
                }
                a[i][j] = model.semivariance(h)?;
                a[j][i] = a[i][j];
            }
        }
        Ok(Self {
            samples,
            model,
            system: Factorization::new(&a)?,
        })
    }
    pub fn at(&self, x: f64, y: f64) -> Result<Estimate, &'static str> {
        let mut rhs = self
            .samples
            .iter()
            .map(|s| self.model.semivariance(s.distance(x, y)))
            .collect::<Result<Vec<_>, _>>()?;
        rhs.push(1.);
        let w = self.system.solve(&rhs)?;
        let value = self.samples.iter().zip(&w).map(|(s, w)| s.value * w).sum();
        let variance: f64 = rhs.iter().zip(&w).map(|(g, w)| g * w).sum();
        if variance < -1e-10 * (self.model.nugget + self.model.partial_sill) {
            return Err("negative kriging variance");
        }
        Ok(Estimate {
            value,
            variance: variance.max(0.),
        })
    }
    pub fn grid(&self, grid: Grid) -> Result<Vec<Estimate>, &'static str> {
        grid.evaluate(|x, y| self.at(x, y))
    }
}

/// Ordinary kriging on a moving neighbourhood. Cells with insufficient
/// observations have no estimate. Use OrdinaryKriging::grid for a global fit.
pub fn local_grid(
    samples: &[Sample],
    grid: Grid,
    model: Variogram,
    radius: f64,
    min_neighbors: usize,
) -> Result<Vec<Option<Estimate>>, &'static str> {
    model.semivariance(0.)?;
    if min_neighbors == 0
        || !(radius > 0. && radius.is_finite())
        || samples.iter().any(|s| !s.valid())
    {
        return Err("invalid kriging neighbourhood");
    }
    grid.evaluate(|x, y| {
        let subset: Vec<_> = crate::maths::interpolation::spatial::neighbors(samples, x, y, radius)
            .map(|(s, _)| *s)
            .collect();
        if subset.len() < min_neighbors {
            return Ok(None);
        }
        Ok(Some(OrdinaryKriging::new(&subset, model)?.at(x, y)?))
    })
}
