use sciforge_lib::maths::integration::quadrature::simpson;

fn main() {
    let area = simpson(|x| x * x, 0., 3., 12);
    println!("Integral of x² on [0, 3]: {area}");
    assert!((area - 9.).abs() < 1e-12);
}
