//! Checked row-major operations. Reductions remove the selected axis.
use super::Tensor;

fn checked_shape(shape: &[usize]) -> Result<(), &'static str> {
    let n = shape
        .iter()
        .rev()
        .try_fold(1usize, |n, d| n.checked_mul(*d))
        .ok_or("shape overflow")?;
    if n > isize::MAX as usize / size_of::<f64>() {
        return Err("tensor too large");
    }
    Ok(())
}

impl Tensor {
    /// Materialize a tensor expanded to an explicitly requested shape.
    pub fn broadcast_to(&self, shape: &[usize]) -> Result<Self, &'static str> {
        checked_shape(shape)?;
        let offset = shape
            .len()
            .checked_sub(self.rank())
            .ok_or("broadcast cannot reduce rank")?;
        if self
            .shape
            .iter()
            .zip(&shape[offset..])
            .any(|(&from, &to)| from != 1 && from != to)
        {
            return Err("incompatible broadcast dimensions");
        }
        Ok(Self::from_fn(shape, |idx| {
            self.broadcast_value(&idx[offset..])
        }))
    }
    fn broadcast_value(&self, aligned: &[usize]) -> f64 {
        let address = self
            .shape
            .iter()
            .zip(aligned)
            .zip(&self.strides)
            .map(|((&d, &coord), &stride)| if d == 1 { 0 } else { coord * stride })
            .sum::<usize>();
        self.data[address]
    }
    /// Align trailing dimensions; absent and singleton axes repeat.
    pub fn broadcast_with(
        &self,
        other: &Self,
        f: impl Fn(f64, f64) -> f64,
    ) -> Result<Self, &'static str> {
        let rank = self.rank().max(other.rank());
        let dim = |t: &Self, i: usize| i.checked_sub(rank - t.rank()).map_or(1, |a| t.shape[a]);
        let shape = (0..rank)
            .map(|i| match (dim(self, i), dim(other, i)) {
                (1, b) => Ok(b),
                (a, 1) => Ok(a),
                (a, b) if a == b => Ok(a),
                _ => Err("incompatible broadcast dimensions"),
            })
            .collect::<Result<Vec<_>, _>>()?;
        checked_shape(&shape)?;
        Ok(Self::from_fn(&shape, |idx| {
            f(
                self.broadcast_value(&idx[rank - self.rank()..]),
                other.broadcast_value(&idx[rank - other.rank()..]),
            )
        }))
    }
    fn lanes(&self, axis: usize) -> Result<(usize, usize, usize), &'static str> {
        let &len = self.shape.get(axis).ok_or("axis out of range")?;
        Ok((self.shape[..axis].iter().product(), len, self.strides[axis]))
    }
    pub fn sum_axis(&self, axis: usize) -> Result<Self, &'static str> {
        let (outer, len, inner) = self.lanes(axis)?;
        let mut shape = self.shape.clone();
        shape.remove(axis);
        checked_shape(&shape)?;
        let mut result = Self::zeros(&shape);
        for o in 0..outer {
            for j in 0..inner {
                result.data[o * inner + j] =
                    (0..len).map(|k| self.data[(o * len + k) * inner + j]).sum();
            }
        }
        Ok(result)
    }
    pub fn mean_axis(&self, axis: usize) -> Result<Self, &'static str> {
        let mut out = self.sum_axis(axis)?;
        let n = self.shape[axis] as f64;
        for x in &mut out.data {
            *x /= n;
        }
        Ok(out)
    }
    /// Stable, in-place softmax. Invalid inputs leave all values unchanged.
    pub fn softmax_axis_in_place(&mut self, axis: usize) -> Result<(), &'static str> {
        let (outer, len, inner) = self.lanes(axis)?;
        if len == 0 || self.data.iter().any(|x| !x.is_finite()) {
            return Err("expected nonempty finite lanes");
        }
        for o in 0..outer {
            for j in 0..inner {
                let at = |k: usize| (o * len + k) * inner + j;
                let peak = (0..len)
                    .map(|k| self.data[at(k)])
                    .fold(f64::NEG_INFINITY, f64::max);
                let mut sum = 0.;
                for k in 0..len {
                    let x = &mut self.data[at(k)];
                    *x = (*x - peak).exp();
                    sum += *x;
                }
                for k in 0..len {
                    self.data[at(k)] /= sum;
                }
            }
        }
        Ok(())
    }
    /// Weighted RMS normalization along one axis. Epsilon is added to mean square.
    pub fn rms_norm_axis(
        &self,
        axis: usize,
        weights: &[f64],
        epsilon: f64,
    ) -> Result<Self, &'static str> {
        let (outer, len, inner) = self.lanes(axis)?;
        if len == 0
            || weights.len() != len
            || !epsilon.is_finite()
            || epsilon <= 0.
            || self.data.iter().chain(weights).any(|x| !x.is_finite())
        {
            return Err("invalid RMSNorm inputs");
        }
        let mut out = self.clone();
        for o in 0..outer {
            for j in 0..inner {
                let at = |k: usize| (o * len + k) * inner + j;
                let scale = (0..len)
                    .map(|k| self.data[at(k)].abs())
                    .fold(epsilon.sqrt(), f64::max);
                let mean = (0..len)
                    .map(|k| (self.data[at(k)] / scale).powi(2))
                    .sum::<f64>()
                    / len as f64;
                let denom = mean.sqrt().hypot(epsilon.sqrt() / scale);
                for (k, w) in weights.iter().enumerate() {
                    out.data[at(k)] = (self.data[at(k)] / scale) / denom * w;
                }
            }
        }
        Ok(out)
    }
}
