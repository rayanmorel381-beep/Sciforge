//! Transpose a time-by-sensor tensor and retrieve a sensor trace.

use sciforge_lib::maths::tensor::Tensor;

fn main() {
    let readings = Tensor::from_vec(&[3, 2], vec![10., 20., 11., 22., 12., 24.]);
    let time_first = readings.view::<2>().expect("rank two");
    let sensor_first = time_first.permuted([1, 0]).expect("valid axis permutation");
    let trace = [0, 1, 2].map(|t| sensor_first.get([1, t]).expect("valid timestamp"));
    println!("Second sensor over time: {trace:?} °C");
    assert_eq!(trace, [20., 22., 24.]);
}
