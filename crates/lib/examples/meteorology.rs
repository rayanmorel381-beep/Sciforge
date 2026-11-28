use sciforge_lib::{
    meteorology::analysis::{Weight, interpolate},
    spatial::{Grid, Sample},
};

fn main() -> Result<(), &'static str> {
    let stations = [
        Sample {
            x: 0.,
            y: 0.,
            value: 10.,
        },
        Sample {
            x: 1.,
            y: 0.,
            value: 20.,
        },
    ];
    let grid = Grid {
        origin: [0., 0.],
        spacing: [10., 1.],
        columns: 2,
        rows: 1,
    };
    let cells = interpolate(&stations, grid, Weight::Cressman, 2., 2)?;
    let temperature = cells[0].ok_or("first cell lacks observations")?;
    println!("At x=0 km: {temperature:.2} °C. At x=10 km: {:?}", cells[1]);
    assert!((temperature - 13.75).abs() < 1e-12);
    assert!(cells[1].is_none());
    Ok(())
}
