pub struct TrainingTensor<'a> {
    data: &'a mut [f64],
    grad: &'a mut [f64],
    shape: [usize; 5],
}

impl<'a> TrainingTensor<'a> {
    pub fn from_slices(
        data: &'a mut [f64],
        grad: &'a mut [f64],
        shape: [usize; 5],
    ) -> Option<Self> {
        let numel = shape
            .iter()
            .try_fold(1usize, |count, &dimension| count.checked_mul(dimension))?;
        if data.len() != numel || grad.len() != numel {
            return None;
        }
        Some(Self { data, grad, shape })
    }

    pub fn zero_grad(&mut self) {
        for g in self.grad.iter_mut() {
            *g = 0.0;
        }
    }

    pub fn data(&self) -> &[f64] {
        self.data
    }
    pub fn data_mut(&mut self) -> &mut [f64] {
        self.data
    }
    pub fn gradients(&self) -> &[f64] {
        self.grad
    }
    pub fn shape(&self) -> [usize; 5] {
        self.shape
    }

    pub fn accumulate_grad(&mut self, delta: &[f64]) {
        let n = self.grad.len().min(delta.len());
        for (i, grad) in self.grad.iter_mut().enumerate().take(n) {
            *grad += delta[i];
        }
    }

    pub fn apply_grad(&mut self, lr: f64) {
        let n = self.data.len().min(self.grad.len());
        for (i, data) in self.data.iter_mut().enumerate().take(n) {
            *data -= self.grad[i] * lr;
        }
    }

    pub fn numel(&self) -> usize {
        self.shape
            .iter()
            .try_fold(1usize, |count, &dimension| count.checked_mul(dimension))
            .unwrap_or(0)
    }
}
