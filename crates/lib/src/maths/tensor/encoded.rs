use super::Tensor;

/// Little-endian IEEE 754 binary64 values, with dimensions supplied separately.
pub struct EncodedTensor {
    shape: Vec<usize>,
    bytes: Vec<u8>,
}
impl EncodedTensor {
    pub fn from_bytes(shape: Vec<usize>, bytes: Vec<u8>) -> Option<Self> {
        let elements = shape.iter().try_fold(1usize, |n, &d| n.checked_mul(d))?;
        (elements.checked_mul(8)? == bytes.len()).then_some(Self { shape, bytes })
    }
    pub fn encode(tensor: &Tensor) -> Self {
        Self {
            shape: tensor.shape().to_vec(),
            bytes: tensor.data().iter().flat_map(|x| x.to_le_bytes()).collect(),
        }
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn shape(&self) -> &[usize] {
        &self.shape
    }
    pub fn decode(&self) -> Tensor {
        Tensor::from_vec(
            &self.shape,
            self.bytes
                .as_chunks::<8>()
                .0
                .iter()
                .map(|&b| f64::from_le_bytes(b))
                .collect(),
        )
    }
}

/// Named matrix of model parameters.
pub struct ModelTensor {
    name: String,
    tensor: Tensor,
}
impl ModelTensor {
    pub fn new(name: String, tensor: Tensor) -> Option<Self> {
        (tensor.rank() == 2).then_some(Self { name, tensor })
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn tensor(&self) -> &Tensor {
        &self.tensor
    }
}
