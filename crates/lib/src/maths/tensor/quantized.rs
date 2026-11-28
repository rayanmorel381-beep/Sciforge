pub struct QuantizedTensor<'a> {
    q: &'a [f64],
    scales: &'a [f64],
    group_size: usize,
    shape: [usize; 5],
}

impl<'a> QuantizedTensor<'a> {
    pub fn from_qweight(
        q: &'a [f64],
        scales: &'a [f64],
        group_size: usize,
        shape: [usize; 5],
    ) -> Option<Self> {
        if group_size == 0 || q.iter().any(|v| !v.is_finite() || v.fract() != 0.0) {
            return None;
        }
        let numel = shape
            .iter()
            .try_fold(1usize, |count, &dimension| count.checked_mul(dimension))?;
        let groups = numel.checked_add(group_size - 1)?.checked_div(group_size)?;
        if q.len() != numel || scales.len() < groups {
            return None;
        }
        Some(Self {
            q,
            scales,
            group_size,
            shape,
        })
    }

    pub fn numel(&self) -> usize {
        self.shape
            .iter()
            .try_fold(1usize, |count, &dimension| count.checked_mul(dimension))
            .unwrap_or(0)
    }

    pub fn group_size(&self) -> usize {
        self.group_size
    }
    pub fn shape(&self) -> [usize; 5] {
        self.shape
    }

    pub fn dequant_into(&self, out: &mut [f64]) {
        let gs = self.group_size;
        for (i, o) in out.iter_mut().enumerate() {
            if i >= self.numel() || i >= self.q.len() {
                *o = 0.0;
                continue;
            }
            let scale_idx = i / gs;
            let scale = if scale_idx < self.scales.len() {
                self.scales[scale_idx]
            } else {
                1.0
            };
            *o = self.q[i] * scale;
        }
    }
}
