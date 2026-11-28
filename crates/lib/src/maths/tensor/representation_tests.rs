use super::*;

#[test]
fn views_share_storage_and_validate_axes() {
    let mut tensor = Tensor::from_vec(&[2, 3], vec![0., 1., 2., 3., 4., 5.]);
    *tensor.view_mut::<2>().unwrap().get_mut([1, 0]).unwrap() = 9.;
    let view = tensor.view::<2>().unwrap();
    assert_eq!(view.permuted([1, 0]).unwrap().get([0, 1]), Some(9.));
    assert!(view.permuted([0, 0]).is_none());
    assert!(view.get([2, 0]).is_none());
}
#[test]
fn binary64_roundtrip_preserves_bits() {
    let values = vec![-0.0, f64::from_bits(0x7ff8000000000001), f64::MIN_POSITIVE];
    let tensor = Tensor::from_vec(&[3], values.clone());
    let restored = EncodedTensor::encode(&tensor).decode();
    assert!(
        values
            .iter()
            .zip(restored.data())
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
    assert!(EncodedTensor::from_bytes(vec![2], vec![0; 8]).is_none());
}
#[test]
fn representations_check_shapes_and_compute() {
    let sparse = SparseTensor::new([1, 2], &[(0, 0, 2.), (0, 1, 3.)]).unwrap();
    assert_eq!(sparse.matvec(&[1., 2.]), Some(vec![8.]));
    assert!(sparse.matvec(&[]).is_none());
    let mut output = [0.; 2];
    let lazy = LazyTensor::new([2], |out: &mut [f64]| out.copy_from_slice(&[3., 4.])).unwrap();
    assert!(lazy.evaluate_into(&mut output));
    assert_eq!(output, [3., 4.]);
    let q = QuantizedTensor::from_qweight(&[2., -1.], &[0.25], 2, [1, 1, 1, 1, 2]).unwrap();
    q.dequant_into(&mut output);
    assert_eq!(output, [0.5, -0.25]);
}
