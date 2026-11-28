pub struct SharedTensor<'a> {
    data: &'a [f64],
    pub(crate) shape: [usize; 5],
}

impl<'a> SharedTensor<'a> {
    pub fn from_slice(data: &'a [f64], shape: [usize; 5]) -> Option<Self> {
        let len = shape.iter().fold(1usize, |a, &d| a.saturating_mul(d));

        if len == 0 || data.len() != len {
            return None;
        }

        Some(Self { data, shape })
    }

    pub fn as_slice(&self) -> &[f64] {
        self.data
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn shape(&self) -> [usize; 5] {
        self.shape
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}
