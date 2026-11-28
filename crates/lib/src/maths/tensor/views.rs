use super::{Tensor, TensorLayout};

/// Read-only window into existing storage. Layouts may be strided or permuted.
pub struct TensorView<'a, const N: usize> {
    data: &'a [f64],
    layout: TensorLayout<N>,
}

impl<'a, const N: usize> TensorView<'a, N> {
    pub fn new(data: &'a [f64], layout: TensorLayout<N>) -> Option<Self> {
        (layout.span_elements() <= data.len()).then_some(Self { data, layout })
    }
    pub fn layout(&self) -> TensorLayout<N> {
        self.layout
    }
    pub fn get(&self, coordinates: [usize; N]) -> Option<f64> {
        self.data.get(self.layout.index(coordinates)?).copied()
    }
    pub fn permuted(&self, axes: [usize; N]) -> Option<Self> {
        Self::new(self.data, self.layout.permuted(axes)?)
    }
}

pub struct TensorViewMut<'a, const N: usize> {
    data: &'a mut [f64],
    layout: TensorLayout<N>,
}

impl<'a, const N: usize> TensorViewMut<'a, N> {
    pub fn new(data: &'a mut [f64], layout: TensorLayout<N>) -> Option<Self> {
        (layout.span_elements() <= data.len()).then_some(Self { data, layout })
    }
    pub fn get_mut(&mut self, coordinates: [usize; N]) -> Option<&mut f64> {
        self.data.get_mut(self.layout.index(coordinates)?)
    }
    pub fn read(&self) -> TensorView<'_, N> {
        TensorView {
            data: self.data,
            layout: self.layout,
        }
    }
}

impl Tensor {
    pub fn view<const N: usize>(&self) -> Option<TensorView<'_, N>> {
        TensorView::new(
            &self.data,
            TensorLayout::contiguous(self.shape().try_into().ok()?)?,
        )
    }
    pub fn view_mut<const N: usize>(&mut self) -> Option<TensorViewMut<'_, N>> {
        let layout = TensorLayout::contiguous(self.shape().try_into().ok()?)?;
        TensorViewMut::new(&mut self.data, layout)
    }
}
