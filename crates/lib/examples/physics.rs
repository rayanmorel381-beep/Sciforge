use sciforge_lib::{
    constants::{C, EPSILON_0},
    physics::electrodynamics::fdtd::{Current, YeeGrid},
};

fn main() -> Result<(), &'static str> {
    let columns = 15;
    let dt = 0.5 / C;
    let mut grid = YeeGrid::new(columns, 15, 1., 1., dt, vec![1.; 225])?;
    let pulse = Current {
        x: 7,
        y: 7,
        density: -EPSILON_0 / dt,
    };
    grid.step(&[pulse])?;
    grid.step(&[])?;
    let neighbor = grid.electric_z()[7 * columns + 8];
    let flux = grid.flux_x(7, 7, 8)?;
    println!("After two steps: Ez={neighbor:.6} V/m, +x flux={flux:.12} W/m");
    assert!((neighbor - 0.25).abs() < 1e-12);
    assert!((flux - 0.00041475292624889936).abs() < 1e-14);
    Ok(())
}
