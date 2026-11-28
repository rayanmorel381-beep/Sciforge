//! Emit the 2011-05-22 Norman observed sounding as SI CSV on stdout.
//! Supply the pinned MetPy staticdata/20110522_OUN_12Z.txt on stdin.
use sciforge_lib::meteorology::sounding::sounding_energy;
use std::io::{self, Read, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    if input.lines().next() != Some("72357 OUN Norman Observations at 12Z 22 May 2011") {
        return Err("unexpected station or observation time".into());
    }
    let mut pressure = Vec::new();
    let mut height = Vec::new();
    let mut temperature = Vec::new();
    let mut dewpoint = Vec::new();
    let mut csv = String::from(
        "profile_id,station,instant_utc,pressure_pa,height_m,temperature_k,dewpoint_k\n",
    );
    for line in input.lines().skip(6) {
        let field = |i: usize| line.get(i * 7..(i + 1) * 7).unwrap_or("").trim();
        if field(0) == "1000.0" && field(2).is_empty() && field(3).is_empty() {
            continue;
        }
        let p = field(0).parse::<f64>()? * 100.;
        let z = field(1).parse::<f64>()?;
        let t = field(2).parse::<f64>()? + 273.15;
        let td = field(3).parse::<f64>()? + 273.15;
        if !td.is_finite() || td <= 0. || td > t {
            return Err("invalid dew point".into());
        }
        pressure.push(p);
        height.push(z);
        temperature.push(t);
        dewpoint.push(td);
        use std::fmt::Write;
        writeln!(
            csv,
            "oun-20110522-12,72357,2011-05-22T12:00:00Z,{p:.0},{z:.0},{t:.2},{td:.2}"
        )?;
    }
    if pressure.len() != 70 {
        return Err("expected 70 measured levels".into());
    }
    let (cape, cin) = sounding_energy(&pressure, &height, &temperature, dewpoint[0])
        .ok_or("invalid atmospheric column")?;
    eprintln!(
        "{} levels; full-column positive/negative buoyancy: {cape:.3}, {cin:.3} J/kg",
        pressure.len()
    );
    io::stdout().lock().write_all(csv.as_bytes())?;
    Ok(())
}
