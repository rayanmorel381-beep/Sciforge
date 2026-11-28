pub struct StaticTensor<const N: usize> {
    pub(crate) data: [f64; N],
    shape: [usize; 5],
    pub(crate) used: usize,
}

impl<const N: usize> StaticTensor<N> {
    pub fn zeroed(shape: [usize; 5]) -> Option<Self> {
        let used = shape
            .iter()
            .try_fold(1usize, |count, &dimension| count.checked_mul(dimension))?;
        if used != N {
            return None;
        }
        Some(Self {
            data: [0.0; N],
            shape,
            used,
        })
    }

    pub fn shape(&self) -> [usize; 5] {
        self.shape
    }

    pub fn as_slice(&self) -> &[f64] {
        &self.data[..self.used]
    }

    pub fn as_mut_slice(&mut self) -> &mut [f64] {
        &mut self.data[..self.used]
    }

    pub fn fill_zero(&mut self) {
        for v in self.data.iter_mut() {
            *v = 0.0;
        }
    }
}
