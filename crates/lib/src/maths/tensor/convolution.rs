#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConvolutionGeometry<const N: usize> {
    input: [usize; N],
    kernel: [usize; N],
    stride: [usize; N],
    dilation: [usize; N],
    padding: [usize; N],
    output: [usize; N],
}
impl<const N: usize> ConvolutionGeometry<N> {
    pub fn new(
        input: [usize; N],
        kernel: [usize; N],
        stride: [usize; N],
        dilation: [usize; N],
        padding_before: [usize; N],
        padding_after: [usize; N],
    ) -> Option<Self> {
        if N == 0 {
            return None;
        }
        let mut output = [0; N];
        for axis in 0..N {
            if input[axis] == 0 || kernel[axis] == 0 || stride[axis] == 0 || dilation[axis] == 0 {
                return None;
            }
            let effective = kernel[axis]
                .checked_sub(1)?
                .checked_mul(dilation[axis])?
                .checked_add(1)?;
            let padded = input[axis]
                .checked_add(padding_before[axis])?
                .checked_add(padding_after[axis])?;
            output[axis] = padded
                .checked_sub(effective)?
                .checked_div(stride[axis])?
                .checked_add(1)?;
        }
        Some(Self {
            input,
            kernel,
            stride,
            dilation,
            padding: padding_before,
            output,
        })
    }
    pub const fn output_shape(&self) -> [usize; N] {
        self.output
    }
    pub const fn kernel_shape(&self) -> [usize; N] {
        self.kernel
    }
    pub fn input_coordinate(&self, output: [usize; N], kernel: [usize; N]) -> Option<[usize; N]> {
        let mut result = [0; N];
        for axis in 0..N {
            if output[axis] >= self.output[axis] || kernel[axis] >= self.kernel[axis] {
                return None;
            }
            let index = output[axis]
                .checked_mul(self.stride[axis])?
                .checked_add(kernel[axis].checked_mul(self.dilation[axis])?)?
                .checked_sub(self.padding[axis])?;
            if index >= self.input[axis] {
                return None;
            }
            result[axis] = index;
        }
        Some(result)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConvolutionChannels {
    pub batch: usize,
    pub input: usize,
    pub output: usize,
    pub groups: usize,
}
impl<const N: usize> ConvolutionGeometry<N> {
    pub fn apply(
        &self,
        channels: ConvolutionChannels,
        input: &[f64],
        weights: &[f64],
        bias: Option<&[f64]>,
        output: &mut [f64],
    ) -> bool {
        let ConvolutionChannels {
            batch,
            input: ci,
            output: co,
            groups,
        } = channels;
        if groups == 0
            || ci == 0
            || co == 0
            || !ci.is_multiple_of(groups)
            || !co.is_multiple_of(groups)
        {
            return false;
        }
        let Some(input_size) = super::TensorLayout::element_count(self.input) else {
            return false;
        };
        let Some(kernel_size) = super::TensorLayout::element_count(self.kernel) else {
            return false;
        };
        let Some(output_size) = super::TensorLayout::element_count(self.output) else {
            return false;
        };
        if batch
            .checked_mul(ci)
            .and_then(|v| v.checked_mul(input_size))
            != Some(input.len())
            || co
                .checked_mul(ci / groups)
                .and_then(|v| v.checked_mul(kernel_size))
                != Some(weights.len())
            || batch
                .checked_mul(co)
                .and_then(|v| v.checked_mul(output_size))
                != Some(output.len())
            || bias.is_some_and(|values| values.len() != co)
        {
            return false;
        }
        for n in 0..batch {
            for oc in 0..co {
                for at in 0..output_size {
                    let mut coordinates = [0; N];
                    let mut remaining = at;
                    for axis in (0..N).rev() {
                        coordinates[axis] = remaining % self.output[axis];
                        remaining /= self.output[axis];
                    }
                    let mut sum = bias.map_or(0.0, |values| values[oc]);
                    for local_channel in 0..ci / groups {
                        for k in 0..kernel_size {
                            let mut kernel = [0; N];
                            let mut remaining = k;
                            for axis in (0..N).rev() {
                                kernel[axis] = remaining % self.kernel[axis];
                                remaining /= self.kernel[axis];
                            }
                            if let Some(coordinate) = self.input_coordinate(coordinates, kernel) {
                                let mut index = 0;
                                for (axis, value) in coordinate.into_iter().enumerate() {
                                    index = index * self.input[axis] + value;
                                }
                                let channel = oc / (co / groups) * (ci / groups) + local_channel;
                                sum += input[(n * ci + channel) * input_size + index]
                                    * weights
                                        [(oc * (ci / groups) + local_channel) * kernel_size + k];
                            }
                        }
                    }
                    output[(n * co + oc) * output_size + at] = sum;
                }
            }
        }
        true
    }
}
