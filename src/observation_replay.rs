//! Derived quantities from public measurements; predictions require separate reference outputs.
use crate::Result;
use sciforge_hub::prelude::DomainType;
fn replay(domain: DomainType, operation: &str, params: &[(&str, f64)]) -> Result<f64> {
    crate::generate::scalar(&mut std::io::sink(), domain, operation, params)
}
use sciforge_hub::api::document::{Value, json};
use std::collections::BTreeMap;

fn numeric(v: &Value) -> Result<f64> {
    v.as_f64()
        .filter(|n| n.is_finite())
        .ok_or_else(|| "expected finite observation".into())
}
fn measured(row: &Value, key: &str, unit: &str) -> Result<f64> {
    if row[key]["unit"]["symbol"] != unit {
        return Err(format!("{key}: expected {unit}").into());
    }
    numeric(&row[key]["value"])
}
fn series(groups: BTreeMap<String, Vec<(f64, f64)>>, time_unit: &str, unit: &str) -> Result<Value> {
    let mut results = Vec::new();
    for (group, mut data) in groups {
        data.sort_by(|a, b| a.0.total_cmp(&b.0));
        if data.len() < 2 {
            return Err("series requires two distinct dates".into());
        }
        let mut intervals = Vec::new();
        for pair in data.windows(2) {
            let ((a, x), (b, y)) = (pair[0], pair[1]);
            if b <= a {
                return Err("repeated observation time".into());
            }
            intervals.push(json!({"from":a,"to":b,"change_per_time_unit":replay(DomainType::Maths,"secant_slope",&[("x0",a),("x1",b),("y0",x),("y1",y)])?}));
        }
        results.push(json!({"series":group,"observations":data.len(),"intervals":intervals}));
    }
    Ok(
        json!({"quantity":"observed interval growth rates","time_unit":time_unit,"measurement_unit":unit,"series":results,"scope":"finite differences of observed measurements; not a fitted growth prediction"}),
    )
}
pub fn run(
    directory: &str,
    rows: &[Value],
    assets: &BTreeMap<String, Value>,
) -> Result<Option<Value>> {
    use crate::diagnostic::verify_value;
    let output = match directory {
        "physics/material_property/pdas-standard-air" => {
            let mut results = Vec::with_capacity(rows.len());
            for row in rows {
                let t = measured(row,"temperature","K")?;
                let p = measured(row,"pressure","Pa")?;
                let published = measured(row,"value","kg/m3")?;
                let density = |pressure,temperature| replay(DomainType::Chemistry,"gas_density",&[("p",pressure),("mw",0.0289644),("t",temperature)]);
                let calculated = density(p,t)?;
                let lower = density(p-0.5,t+0.05)?-0.0005;
                let upper = density(p+0.5,t-0.05)?+0.0005;
                if !(lower..=upper).contains(&published) {return Err(format!("PDAS at {p} Pa and {t} K: {published} outside [{lower},{upper}]").into());}
                results.push(json!({"pressure_pa":p,"temperature_k":t,"calculated":calculated,"published":published,"difference":calculated-published,"rounding_interval":[lower,upper]}));
            }
            json!({"scope":"Ideal dry air evaluated at each published pressure and temperature with the tabulated rounding precision.","unit":"kg/m3","results":results})
        }
        "chemistry/heat_capacity_curve/janaf-helium" => {
            let calculated=replay(DomainType::Chemistry,"molar_isobaric_heat_capacity",&[("degrees_of_freedom",3.)])?;
            let mut results=Vec::with_capacity(rows.len());
            for row in rows {
                let published=measured(row,"heat_capacity","J/mol/K")?;
                verify_value(calculated,published,0.0005)?;
                results.push(json!({"temperature_k":measured(row,"temperature","K")?,"published":published,"calculated":calculated,"difference":calculated-published}));
            }
            json!({"scope":"Temperature-independent monatomic ideal-gas Cp compared at each archived JANAF helium temperature.","unit":"J/mol/K","absolute_tolerance":0.0005,"results":results})
        }
        "biology/biodiversity_traits/orange-growth"
        | "biology/biodiversity_traits/loblolly-growth" => {
            let orange = directory.ends_with("orange-growth");
            let mut groups: BTreeMap<String, Vec<(f64, f64)>> = BTreeMap::new();
            for row in rows {
                let (id, time, unit) = if orange {
                    ("individual_id", numeric(&row["age_days"])?, "mm")
                } else {
                    let age = row["life_stage"]
                        .as_str()
                        .and_then(|s| s.strip_suffix(" years"))
                        .ok_or("missing age in years")?
                        .parse()?;
                    ("accession", age, "ft")
                };
                groups
                    .entry(row[id].as_str().ok_or("missing series identifier")?.into())
                    .or_default()
                    .push((time, measured(row, "value", unit)?));
            }
            series(
                groups,
                if orange { "day" } else { "year" },
                if orange { "mm" } else { "ft" },
            )?
        }
        "maths/statistical_sample/orange-longitudinal" => {
            let data = assets.get("data.json").ok_or("missing sample")?;
            let mut groups: BTreeMap<String, Vec<(f64, f64)>> = BTreeMap::new();
            let ids = data["tree"].as_array().ok_or("missing individuals")?;
            if ["age_days", "circumference_mm"]
                .iter()
                .any(|key| data[*key].as_array().map(Vec::len) != Some(ids.len()))
            {
                return Err("unaligned longitudinal sample".into());
            }
            for (i, id) in ids.iter().enumerate() {
                groups
                    .entry(id.as_str().ok_or("invalid individual")?.into())
                    .or_default()
                    .push((
                        numeric(&data["age_days"][i])?,
                        numeric(&data["circumference_mm"][i])?,
                    ));
            }
            series(groups, "day", "mm")?
        }
        "biology/biodiversity_traits/rosette-four-weeks" => {
            let mut values = Vec::new();
            for r in rows {
                let n = numeric(&r["sample_size"])?;
                if n < 2. {
                    return Err("insufficient replicates".into());
                }
                values.push(json!({"accession":r["accession"],"mean_mm":measured(r,"value","mm")?,"standard_error_mm":replay(DomainType::Maths,"standard_error_from_sd",&[("sd",measured(r,"standard_deviation","mm")?),("n",n)])?}));
            }
            json!({"scope":"standard errors derived from published group SD and sample size; individual measurements unavailable","results":values})
        }
        "geology/instrument_response/anmo-bhz" => {
            let mut values = Vec::new();
            for r in rows {
                let sensitivity = measured(r, "sensitivity", "count/(m/s)")?;
                if sensitivity <= 0. {
                    return Err("invalid stage-zero sensitivity".into());
                }
                values.push(json!({"epoch":r["validity"],"frequency_Hz":measured(r,"reference_frequency","Hz")?,"velocity_m_per_s_per_count":replay(DomainType::Maths,"secant_slope",&[("x0",0.),("x1",sensitivity),("y0",0.),("y1",1.)])?}));
            }
            json!({"scope":"inverse calibration at the published reference frequency only","epochs":values})
        }
        "geology/stratigraphic_column/bond-creek" => {
            let mut values = Vec::new();
            for r in rows {
                let thickness = measured(r, "bottom", "ft")? - measured(r, "top", "ft")?;
                if thickness <= 0. {
                    return Err("inverted sampled interval".into());
                }
                values.push(json!({"sample":r["sample_id"],"thickness_m":crate::generate::polynomial(&mut std::io::sink(),&[0.,0.3048],thickness)?}));
            }
            json!({"scope":"sampled interval thickness; excludes unsampled gaps","intervals":values})
        }
        "geology/earth_velocity_model/ak135-interfaces" => {
            let mut values = Vec::new();
            let pairs = rows.chunks_exact(2);
            if !pairs.remainder().is_empty() {
                return Err("unpaired AK135 interface".into());
            }
            for pair in pairs {
                if pair[0]["depth_km"] != pair[1]["depth_km"]
                    || pair[0]["interface_side"] != "above"
                    || pair[1]["interface_side"] != "below"
                {
                    return Err("AK135 interface order mismatch".into());
                }
                let impedance = |r: &Value| -> Result<f64> {
                    replay(
                        DomainType::Physics,
                        "acoustic_impedance",
                        &[
                            ("rho", measured(r, "density", "g/cm3")? * 1000.),
                            ("c", numeric(&r["vp_km_s"])? * 1000.),
                        ],
                    )
                };
                let (a, b) = (impedance(&pair[0])?, impedance(&pair[1])?);
                values.push(json!({"depth_km":pair[0]["depth_km"],"p_impedance_above_kg_m2_s":a,"p_impedance_below_kg_m2_s":b,"normal_incidence_reflection":replay(DomainType::Maths,"wave_reflection_coefficient",&[("z1",a),("z2",b)])?}));
            }
            json!({"scope":"derived normal-incidence compressional impedance contrast at each tabulated discontinuity","interfaces":values})
        }
        "astronomy/body_properties/jpl-planets" => {
            let table = [
                ("Mercury", 5.4289, 0.0007),
                ("Venus", 5.243, 0.003),
                ("Earth", 5.5134, 0.0003),
                ("Mars", 3.9340, 0.0007),
                ("Jupiter", 1.3262, 0.0003),
                ("Saturn", 0.6871, 0.0002),
                ("Uranus", 1.270, 0.001),
                ("Neptune", 1.638, 0.004),
            ];
            let mut values = Vec::new();
            for (name, expected, tol) in table {
                let r = rows
                    .iter()
                    .find(|r| r["body"] == name)
                    .ok_or("missing JPL planet")?;
                let density = replay(
                    DomainType::Astronomy,
                    "spherical_bulk_density",
                    &[
                        ("mass_kg", measured(r, "mass", "kg")?),
                        ("radius_m", measured(r, "radius", "m")?),
                    ],
                )? / 1000.;
                verify_value(density, expected, tol)?;
                values.push(json!({"body":name,"calculated":density,"published":expected,"absolute_tolerance":tol}));
            }
            json!({"scope":"mean density from mass and mean radius compared with the published JPL bulk-density column","unit":"g/cm3","source":"https://ssd.jpl.nasa.gov/planets/phys_par.html","results":values})
        }
        _ => return Ok(None),
    };
    Ok(Some(output))
}
