use sciforge_lib::geology::tectonics::plate_velocity;

fn main() {
    let distance_m = 150_000.;
    let elapsed_years = 5_000_000.;
    let mm_per_year = 1000. * plate_velocity(distance_m, elapsed_years);
    println!("Mean plate speed {mm_per_year} mm/year");
    assert!((mm_per_year - 30.).abs() < 1e-12);
}
