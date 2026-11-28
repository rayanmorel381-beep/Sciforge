#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TensorLayout<const N: usize> {
    shape: [usize; N],
    strides: [usize; N],
    offset: usize,
    elements: usize,
    span: usize,
}
impl<const N: usize> TensorLayout<N> {
    pub fn element_count(shape: [usize; N]) -> Option<usize> {
        shape.iter().try_fold(1usize, |n, &d| n.checked_mul(d))
    }
    pub fn contiguous_index(shape: [usize; N], coordinates: [usize; N]) -> Option<usize> {
        shape
            .into_iter()
            .zip(coordinates)
            .try_fold(0usize, |index, (dimension, coordinate)| {
                if coordinate >= dimension {
                    None
                } else {
                    index.checked_mul(dimension)?.checked_add(coordinate)
                }
            })
    }

    pub fn contiguous(shape: [usize; N]) -> Option<Self> {
        let elements = Self::element_count(shape)?;
        if elements == 0 {
            return Self::strided(shape, [0; N], 0);
        }
        let mut strides = [0usize; N];
        let mut count = 1usize;
        for axis in (0..N).rev() {
            strides[axis] = count;
            count = count.checked_mul(shape[axis])?;
        }
        Self::strided(shape, strides, 0)
    }
    pub fn strided(shape: [usize; N], strides: [usize; N], offset: usize) -> Option<Self> {
        let elements = Self::element_count(shape)?;
        let span = if elements == 0 {
            0
        } else {
            shape
                .iter()
                .zip(strides)
                .try_fold(offset, |n, (&d, s)| n.checked_add((d - 1).checked_mul(s)?))?
                .checked_add(1)?
        };
        Some(Self {
            shape,
            strides,
            offset,
            elements,
            span,
        })
    }
    pub const fn shape(&self) -> [usize; N] {
        self.shape
    }
    pub const fn strides(&self) -> [usize; N] {
        self.strides
    }
    pub const fn offset(&self) -> usize {
        self.offset
    }
    pub const fn len(&self) -> usize {
        self.elements
    }
    pub const fn is_empty(&self) -> bool {
        self.elements == 0
    }
    pub const fn span_elements(&self) -> usize {
        self.span
    }
    pub fn span_bytes(&self, element_bytes: usize) -> Option<usize> {
        if element_bytes == 0 {
            return None;
        }
        self.span.checked_mul(element_bytes)
    }
    pub fn index(&self, coordinates: [usize; N]) -> Option<usize> {
        coordinates
            .iter()
            .zip(self.shape)
            .zip(self.strides)
            .try_fold(self.offset, |n, ((&c, d), s)| {
                if c >= d {
                    None
                } else {
                    n.checked_add(c.checked_mul(s)?)
                }
            })
    }
    pub fn permuted(&self, axes: [usize; N]) -> Option<Self> {
        let mut seen = [false; N];
        let mut shape = [0; N];
        let mut strides = [0; N];
        for (i, axis) in axes.into_iter().enumerate() {
            if axis >= N || seen[axis] {
                return None;
            }
            seen[axis] = true;
            shape[i] = self.shape[axis];
            strides[i] = self.strides[axis];
        }
        Self::strided(shape, strides, self.offset)
    }
    pub fn is_contiguous(&self) -> bool {
        Self::contiguous(self.shape).is_some_and(|layout| self.strides == layout.strides)
    }
}
