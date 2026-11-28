use sciforge_lib::{
    geology::kriging::{OrdinaryKriging, Shape, Variogram},
    spatial::Sample,
};

fn main() -> Result<(), &'static str> {
    let wells = [
        Sample {
            x: 0.,
            y: 0.,
            value: 10.,
        },
        Sample {
            x: 3.,
            y: 0.,
            value: 4.,
        },
        Sample {
            x: 1.,
            y: 2.,
            value: 7.,
        },
    ];
    let variogram = Variogram {
        shape: Shape::Spherical,
        nugget: 0.2,
        partial_sill: 2.,
        range: 4.,
    };
    let estimate = OrdinaryKriging::new(&wells, variogram)?.at(1., 0.75)?;
    println!(
        "Estimated head {:.9} m; kriging variance {:.9} m²",
        estimate.value, estimate.variance
    );
    assert!((estimate.value - 7.645584999903429).abs() < 1e-12);
    assert!((estimate.variance - 1.2467284535066208).abs() < 1e-12);
    Ok(())
}
