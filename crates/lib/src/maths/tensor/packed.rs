pub struct PackedTensor<'a> {
    q: &'a [f64],
    shape: [usize; 5],
}

impl<'a> PackedTensor<'a> {
    pub fn from_raw(q: &'a [f64], shape: [usize; 5]) -> Option<Self> {
        let numel = shape
            .iter()
            .try_fold(1usize, |count, &dimension| count.checked_mul(dimension))?;
        if q.len() < numel {
            return None;
        }
        Some(Self { q, shape })
    }

    pub fn numel(&self) -> usize {
        self.shape
            .iter()
            .try_fold(1usize, |count, &dimension| count.checked_mul(dimension))
            .unwrap_or(0)
    }

    pub fn shape(&self) -> [usize; 5] {
        self.shape
    }

    pub fn dequant_row(&self, row: usize, scale: f64, out: &mut [f64]) {
        let n = out.len();
        let base = match row.checked_mul(n) {
            Some(value) => value,
            None => return,
        };
        for (i, o) in out.iter_mut().enumerate() {
            let Some(idx) = base.checked_add(i) else {
                *o = 0.0;
                continue;
            };
            if idx < self.q.len() {
                *o = self.q[idx] * scale;
            } else {
                *o = 0.0;
            }
        }
    }
}
