use super::TensorLayout;

/// Two-dimensional coordinate storage. Duplicate entries contribute additively.
pub struct SparseTensor<'a> {
    shape: [usize; 2],
    entries: &'a [(usize, usize, f64)],
}
impl<'a> SparseTensor<'a> {
    pub fn new(shape: [usize; 2], entries: &'a [(usize, usize, f64)]) -> Option<Self> {
        entries
            .iter()
            .all(|&(r, c, _)| r < shape[0] && c < shape[1])
            .then_some(Self { shape, entries })
    }
    pub fn matvec(&self, x: &[f64]) -> Option<Vec<f64>> {
        if x.len() != self.shape[1] {
            return None;
        }
        let mut y = vec![0.0; self.shape[0]];
        for &(row, col, v) in self.entries {
            y[row] += v * x[col];
        }
        Some(y)
    }
}

pub struct LazyTensor<F, const N: usize> {
    layout: TensorLayout<N>,
    evaluate: F,
}
impl<F: Fn(&mut [f64]), const N: usize> LazyTensor<F, N> {
    pub fn new(shape: [usize; N], evaluate: F) -> Option<Self> {
        Some(Self {
            layout: TensorLayout::contiguous(shape)?,
            evaluate,
        })
    }
    pub fn evaluate_into(&self, output: &mut [f64]) -> bool {
        if output.len() != self.layout.len() {
            return false;
        }
        (self.evaluate)(output);
        true
    }
}

/// The backend owns the device allocation and reports its capacity in f64 elements.
pub trait F64DeviceBuffer {
    fn element_capacity(&self) -> usize;
}
pub struct GpuTensor<B, const N: usize> {
    buffer: B,
    layout: TensorLayout<N>,
}
impl<B: F64DeviceBuffer, const N: usize> GpuTensor<B, N> {
    pub fn new(buffer: B, layout: TensorLayout<N>) -> Option<Self> {
        (layout.span_elements() <= buffer.element_capacity()).then_some(Self { buffer, layout })
    }
    pub fn buffer(&self) -> &B {
        &self.buffer
    }
    pub fn layout(&self) -> TensorLayout<N> {
        self.layout
    }
}
