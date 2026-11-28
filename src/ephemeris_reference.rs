//! Independent solver for the JPL Table 1 fit transcribed in SciForge.
//! It checks the implementation of the fit, not accuracy against observed positions.
use crate::Result;
use sciforge_hub::api::document::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    f64::consts::TAU,
};
type Elements = [[f64; 6]; 2];
fn position(elements: &Elements, days: f64) -> [f64; 3] {
    let [a, e, inc, l, peri, node] =
        std::array::from_fn(|k| elements[0][k] + days / 36525. * elements[1][k]);
    let mean = (l - peri).to_radians().rem_euclid(TAU);
    let (mut lo, mut hi) = (0., TAU);
    for _ in 0..56 {
        let mid = (lo + hi) / 2.;
        if mid - e * mid.sin() < mean {
            lo = mid
        } else {
            hi = mid
        }
    }
    let eccentric = (lo + hi) / 2.;
    let true_anomaly = ((1. - e * e).sqrt() * eccentric.sin()).atan2(eccentric.cos() - e);
    let radius = a * (1. - e * eccentric.cos());
    let angle = true_anomaly + (peri - node).to_radians();
    let (sn, cn) = node.to_radians().sin_cos();
    let (si, ci) = inc.to_radians().sin_cos();
    let (s, c) = angle.sin_cos();
    [
        radius * (cn * c - sn * s * ci),
        radius * (sn * c + cn * s * ci),
        radius * s * si,
    ]
}
pub fn check(rows: &[Value]) -> Result<Value> {
    let table: BTreeMap<String, Elements> =
        sciforge_hub::api::document::from_str(include_str!("reference_inputs/jpl-table1.json"))?;
    let mut seen = BTreeSet::new();
    let mut pos_err = 0f64;
    let mut vel_err = 0f64;
    for row in rows {
        let body = row["body"].as_str().ok_or("missing body")?;
        let days = row["instant"]["epoch"]
            .as_str()
            .ok_or("missing epoch")?
            .parse::<f64>()?
            - 2451545.;
        let year = days / 365.25 + 2000.;
        if year.fract() != 0.
            || !(1801. ..=2049.).contains(&year)
            || !seen.insert((body, year as i32))
        {
            return Err("duplicate or unexpected orbital epoch".into());
        }
        if row["instant"]["scale"] != "JD TDB"
            || row["frame"]["name"] != "Ecliptic J2000"
            || row["frame"]["origin"] != "Sun"
            || row["position"]["unit"]["symbol"] != "au"
            || row["velocity"]["unit"]["symbol"] != "au/d"
        {
            return Err("ephemeris convention mismatch".into());
        }
        let e = table.get(body).ok_or("unknown planet")?;
        let p = position(e, days);
        let h = 0.02;
        let offsets = [-2., -1., 1., 2.].map(|n| position(e, days + n * h));
        for axis in 0..3 {
            let v = (offsets[0][axis] - 8. * offsets[1][axis] + 8. * offsets[2][axis]
                - offsets[3][axis])
                / (12. * h);
            pos_err = pos_err.max(
                (row["position"]["components"][axis]
                    .as_f64()
                    .ok_or("position")?
                    - p[axis])
                    .abs(),
            );
            vel_err = vel_err.max(
                (row["velocity"]["components"][axis]
                    .as_f64()
                    .ok_or("velocity")?
                    - v)
                    .abs(),
            );
        }
    }
    if seen.len() != 8 * 249 || pos_err > 1e-10 || vel_err > 1e-8 {
        return Err(format!(
            "JPL fit coverage {}, max residuals {pos_err} au and {vel_err} au/day",
            seen.len()
        )
        .into());
    }
    Ok(
        json!({"reference":"https://ssd.jpl.nasa.gov/planets/approx_pos.html","local_table":"dataset/references/jpl-table1.json","comparison":"All components against a bisection solution of the same documented fit; velocities by five-point differentiation","rows":seen.len(),"max_position_error_au":pos_err,"max_velocity_error_au_per_day":vel_err,"absolute_tolerance_au":1e-10,"absolute_tolerance_au_per_day":1e-8}),
    )
}
