//! Controls applicable to the serialized model inputs, with explicit scope.
use crate::Result;
use sciforge_hub::prelude::{DomainType, Experiment,  ParameterValue, RunOutput};

fn replay(domain: DomainType, operation: &str, inputs: &[(&str,f64)]) -> Result<f64> {
    crate::generate::scalar(&mut std::io::sink(),domain,operation,inputs)
}
use sciforge_hub::api::document::{Value, json};
use std::{fs::File, path::Path};
fn num(v: &Value) -> Result<f64> {
    v.as_f64().ok_or_else(|| "expected number".into())
}
#[track_caller]
fn near(a:f64,b:f64,t:f64)->Result<()> { Ok(crate::diagnostic::verify_value(a,b,t)?) }
pub fn row(profile: &str, r: &Value) -> Result<Option<&'static str>> {
    let q = |key: &str| num(&r[key]["value"]);
    let source = match profile {
        "astronomy/astrometric_catalogue" => {
            let i = r["source_id"]
                .as_str()
                .and_then(|s| s.strip_prefix("model-equator-"))
                .ok_or("source ID")?
                .parse::<u32>()?;
            if r["parallax"]["unit"]["symbol"] != "mas" || !(1..=36).contains(&i) {
                return Err("astrometric inputs".into());
            }
            near(
                replay(DomainType::Astronomy,"parallax_distance",&[("parallax_arcsec",q("parallax")?/1000.)])?,
                10. * f64::from(i),
                1e-10,
            )?;
            near(q("ra")?, 10. * f64::from(i - 1), 1e-12)?;
            near(q("dec")?, 0., 0.)?;
            "docs/modules/Astronomy.md: reciprocal parallax and prescribed equatorial grid; no observed catalogue match"
        }
        "astronomy/orbital_elements" => {
            if r["anomaly_type"]=="mean; unwrapped JPL Table 1 fit" {
                let table:std::collections::BTreeMap<String,[[f64;6];2]>=sciforge_hub::api::document::from_str(include_str!("reference_inputs/jpl-table1.json"))?;
                let [base,rate]=table.get(r["body"].as_str().ok_or("missing planet")?).ok_or("unknown JPL planet")?;
                let t=(r["epoch"]["epoch"].as_str().ok_or("missing epoch")?.parse::<f64>()?-2451545.)/36525.;
                if ![-1.,0.,0.25].contains(&t) || r["epoch"]["scale"]!="JD TDB" || r["centre"]!="Sun" {return Err("incorrect JPL epoch or centre".into());}
                let at=|i:usize|base[i]+t*rate[i];
                for (name,unit,value) in [("semimajor_axis","au",at(0)),("inclination","deg",at(2)),("ascending_node","deg",at(5)),("periapsis_argument","deg",at(4)-at(5)),("anomaly","deg",at(3)-at(4))] {
                    if r[name]["unit"]["symbol"]!=unit{return Err(format!("JPL {name} unit").into());}
                    near(q(name)?,value,5e-11)?;
                }
                near(num(&r["eccentricity"])?,at(1),1e-14)?;
                return Ok(Some("JPL Table 1 secular elements at the same TDB epoch and ecliptic J2000 frame"));
            }
            let a = q("semimajor_axis")?;
            let e = num(&r["eccentricity"])?;
            near(replay(DomainType::Astronomy,"periapsis",&[("a",a),("e",e)])?, a, 1e-12)?;
            near(replay(DomainType::Astronomy,"apoapsis",&[("a",a),("e",e)])?, a, 1e-12)?;
            near(q("inclination")?, 0., 0.)?;
            "tests/astronomy/orbits.rs: circular periapsis/apoapsis identities; not JPL planetary elements"
        }
        "chemistry/acid_base_dissociation" => {
            if let Some(expected)=match r["reaction"].as_str(){Some("acetic acid")=>Some(4.757),Some("formic acid")=>Some(3.752),_=>None}{
                if r["solvent"]!="water" || r["temperature"]["unit"]["symbol"]!="K" || q("temperature")?!=298.15 {
                    return Err("acid reference requires water at 25 Celsius".into());
                }
                near(num(&r["pka"])?,expected,0.0005)?;
                return Ok(Some("Texas A&M Table 3.1: pKa from tabulated Ka at 25 Celsius"));
            }
            let i = r["reaction"]
                .as_str()
                .and_then(|s| s.split_whitespace().next())
                .and_then(|s| s.strip_prefix("HA_"))
                .ok_or("model acid")?
                .parse::<i32>()?;
            let p = num(&r["pka"])?;
            let ka = replay(DomainType::Chemistry,"ka_from_pka",&[("pka",p)])?;
            near(ka * 10f64.powi(i), 1., 1e-12)?;
            "docs/modules/Chemistry.md: Ka/pKa definition; simulated labels only, no measured dissociation constants"
        }
        "physics/tribology_measurement" => {
            let n = q("load")?;
            let mu = num(&r["friction_coefficient"])?;
            near(
                replay(DomainType::Physics,"coulomb_friction_force",&[("normal",n),("coefficient",mu)])?,
                0.3 * n,
                1e-12,
            )?;
            "docs/modules/Physics.md: Coulomb friction for prescribed coefficient; no experimental validation of coefficient"
        }
        "geology/rock_composition" => {
            if r["analyte"] != "SiO2" || r["content"]["unit"]["symbol"] != "1" {
                return Err("quartz composition basis".into());
            }
            near(
                replay(DomainType::Geology,"cipw_quartz_norm",&[("sio2",q("content")?),("feldspars",0.),("mafics",0.)])?,
                1.,
                0.,
            )?;
            "docs/modules/Geology.md: simplified quartz norm at the pure SiO2 endmember; no natural rock assay"
        }
        "meteorology/surface_observation" => {
            if r["pressure"]["unit"]["symbol"] != "Pa" {
                return Err("station pressure unit".into());
            }
            near(q("pressure")?, 101325., 0.)?;
            "Boost.Units metric/atmosphere.hpp and tests/scientific_validation.rs: one standard atmosphere in pascals; pressure only"
        }
        "meteorology/precipitation_accumulation" => {
            let h = r["start"]["epoch"]
                .as_str()
                .ok_or("start")?
                .parse::<usize>()?;
            let end = r["end"]["epoch"].as_str().ok_or("end")?.parse::<usize>()?;
            if h >= 24 || end != h + 1 {
                return Err("rain interval".into());
            }
            let expected = if (9..15).contains(&h) {
                [1., 3., 5., 5., 3., 1.][h - 9]
            } else {
                0.
            };
            near(num(&r["amount_mm"])?, expected, 1e-12)?;
            "Exact interval integrals of the specified triangular pulse, total 18 mm; synthetic storm, not NOAA daily station data"
        }
        _ => return Ok(None),
    };
    Ok(Some(source))
}
pub fn collection(profile: &str, rows: &[Value], dir: &Path) -> Result<Option<Value>> {
    let read =
        |p: &str| -> Result<Value> { Ok(sciforge_hub::api::document::from_reader(File::open(dir.join(p))?)?) };
    let control = match profile {
        "astronomy/filter_response" | "chemistry/spectrum" | "astronomy/sky_image" => {
            let reference: Value = sciforge_hub::api::document::from_str(include_str!("reference_inputs/opencv-gaussian.json"))?;
            let case = &reference["cases"][profile];
            let expected = case["values"].as_array().ok_or("missing Gaussian reference")?;
            let width = usize::try_from(case["width"].as_u64().ok_or("missing Gaussian width")?)?;
            let image = profile == "astronomy/sky_image";
            let actual:Vec<f64> = if image {
                let pixels = read("pixels.json")?;
                if pixels["shape"] != json!([width,width]) {return Err("Gaussian image dimensions differ".into());}
                pixels["values"].as_array().ok_or("missing pixels")?.iter().map(num).collect::<Result<_>>()?
            } else {
                rows.iter().enumerate().map(|(index,row)| {
                    let coordinate=num(&case["first_coordinate"])?+index as f64*num(&case["step"])?;
                    if row["coordinate"]["unit"]["symbol"]!="nm" || num(&row["coordinate"]["value"])?!=coordinate {
                        return Err(format!("{profile}: wavelength mismatch at {index}").into());
                    }
                    if profile=="chemistry/spectrum" {num(&row["signal"]["value"])} else {num(&row["response"])}
                }).collect::<Result<_>>()?
            };
            if actual.len()!=expected.len() || expected.len()!=if image {width*width}else{width} {
                return Err(format!("{profile}: incomplete Gaussian reference or result").into());
            }
            let mut max_relative_error=0.0_f64;
            for (i,(actual,expected)) in actual.iter().zip(expected).enumerate() {
                let expected=num(expected)?;
                let relative_error=(actual-expected).abs()/expected;
                if !relative_error.is_finite() || relative_error>2e-13 {
                    return Err(format!("{profile}: sample {i}, SciForge {actual}, OpenCV {expected}").into());
                }
                max_relative_error=max_relative_error.max(relative_error);
            }
            json!({"comparison":"Independent Gaussian model implementation, sampled at identical coordinates and normalized to unit peak","reference":reference["source"],"revision":reference["version"],"sigma":case["sigma"],"samples":actual.len(),"maximum_relative_error":max_relative_error,"relative_tolerance":2e-13})
        }
        "maths/weighted_graph" => {
            let graph = &rows.first().ok_or("graph row")?["graph"];
            let nodes = graph["nodes"].as_array().ok_or("nodes")?;
            if nodes.len() != 33 || graph["directed"] != false {
                return Err("graph geometry".into());
            }
            let mut adj = vec![vec![]; 33];
            for edge in graph["edges"].as_array().ok_or("edges")? {
                let index = |k: &str| {
                    nodes
                        .iter()
                        .position(|n| n == &edge[k])
                        .ok_or("edge endpoint")
                };
                let a = index("source")?;
                let b = index("target")?;
                let w = num(&edge["weight"])?;
                adj[a].extend([b as f64,w]);
                adj[b].extend([a as f64,w]);
            }
            for (a, node) in nodes.iter().enumerate() {
                let i = node.as_str().ok_or("node")?.parse::<i32>()?;
                let experiment = Experiment::new(DomainType::Maths,"dijkstra")
                    .param("adj",ParameterValue::Matrix(adj.clone())).param("start",ParameterValue::Integer(a as i64));
                let RunOutput::Vector(distances) = crate::generate::execute(&mut std::io::sink(), &experiment)? else { return Err("expected distances".into()); };
                if distances.len()!=nodes.len() { return Err("incomplete shortest-path results".into()); }
                for (b,d) in distances.into_iter().enumerate() {
                    let j = nodes[b].as_str().ok_or("node")?.parse::<i32>()?;
                    near(d, f64::from((i - j).abs()) / 32., 0.)?;
                }
            }
            json!({"reference":"docs/modules/Mathematics.md, shortest paths","comparison":"Dijkstra versus exact distances for all 1089 node pairs in the manufactured chain"})
        }
        "maths/manifold_coordinates" => {
            let metric = read("metric.json")?;
            if metric["components"] != json!([["1", "0"], ["0", "r^2"]])
                || metric["basis"] != json!(["dr", "dtheta"])
            {
                return Err("polar metric mismatch".into());
            }
            for radius in [0.125_f64, 1., 8.] {

                for theta in [-2.1_f64, 0., 1.75] {
                    let (s, c) = theta.sin_cos();
                    for (dr, dt) in [(1., 0.), (0., 1.), (-0.25, 0.75)] {
                        let dx = dr * c - radius * s * dt;
                        let dy = dr * s + radius * c * dt;
                        near(
                            crate::generate::finite_scalar(&mut std::io::sink(),&Experiment::new(DomainType::Maths,"custom_line_element")
                                .param("metric",ParameterValue::Vector(vec![1.,0.,0.,radius*radius]))
                                .param("position",ParameterValue::Vector(vec![radius,theta])).param("delta",ParameterValue::Vector(vec![dr,dt])))?,
                            dx * dx + dy * dy,
                            1e-12,
                        )?;
                    }
                }
                near(crate::generate::finite_scalar(&mut std::io::sink(),&Experiment::new(DomainType::Maths,"custom_volume_element").param("metric",ParameterValue::Vector(vec![1.,0.,0.,radius*radius])).param("position",ParameterValue::Vector(vec![radius,0.])))?, radius, 1e-12)?;
            }
            json!({"comparison":"Polar line element versus Cartesian Jacobian (27 tangent vectors) and three volume elements","reference":"docs/modules/Mathematics.md, Metric Tensors","scope":"analytic chart, not an observed manifold"})
        }
        "chemistry/crystal_structure" => {
            let mut sites = std::collections::BTreeMap::new();
            for r in rows {
                let a = num(&r["cell_lengths"]["components"][0])?;
                if r["cell_lengths"]["unit"]["symbol"] != "nm"
                    || r["coordinate_type"] != "fractional"
                    || r["cell_angles"]["components"] != json!([90., 90., 90.])
                {
                    return Err("cell conventions".into());
                }
                for axis in 0..3 {
                    near(num(&r["cell_lengths"]["components"][axis])?, a, 0.)?;
                }
                near(replay(DomainType::Chemistry,"interplanar_spacing_cubic",&[("a",a),("h",1.),("k",1.),("l",1.)])?,0.4/3f64.sqrt(),1e-14)?;
                sites.insert(
                    r["species"].as_str().ok_or("species")?,
                    r["site_position"]["components"].clone(),
                );
            }
            if sites.get("Cs") != Some(&json!([0., 0., 0.]))
                || sites.get("Cl") != Some(&json!([0.5, 0.5, 0.5]))
            {
                return Err("CsCl basis mismatch".into());
            }
            json!({"comparison":"Cubic metric and (111) spacing of the prescribed two-site cell; fractional coordinates checked","reference":"docs/modules/Chemistry.md, Lattice","scope":"ideal prototype; no measured lattice constant"})
        }
        "maths/optimization_problem" => {
            let r = rows.first().ok_or("optimization problem")?;
            if r["objective"] != "(a-x)^2+b*(y-x^2)^2"
                || r["parameters"]["a"] != 1
                || r["parameters"]["b"] != 100
                || r["sense"] != "minimize"
                || read("constraints.json")? != json!([])
            {
                return Err("unexpected objective".into());
            }
            let bounds = read("bounds.json")?;
            let experiment = Experiment::new(DomainType::Maths,"bfgs_rosenbrock")
                .param("a",ParameterValue::Scalar(1.)).param("b",ParameterValue::Scalar(100.))
                .param("start",ParameterValue::Vector(vec![-1.2,1.]))
                .param("max_iter",ParameterValue::Integer(500)).param("tol",ParameterValue::Scalar(1e-9));
            let RunOutput::Vector(minimum) = crate::generate::execute(&mut std::io::sink(), &experiment)? else { return Err("expected minimizer".into()); };
            for (axis, x) in ["x", "y"].iter().zip(&minimum) {
                near(*x, 1., 1e-7)?;
                if !(num(&bounds[*axis][0])?..=num(&bounds[*axis][1])?).contains(x) {
                    return Err("infeasible optimum".into());
                }
            }
            json!({"comparison":"SciForge BFGS versus the unique zero of the sum of two nonnegative squares; optimum inside supplied bounds","solution":minimum,"absolute_tolerance":1e-7})
        }
        "chemistry/kinetic_rate_law" => {
            let peroxide=rows.iter().find(|r|r["reaction"]=="2 H2O2 -> 2 H2O + O2").ok_or("missing peroxide rate law")?;
            if peroxide["rate_constant"]["unit"]["symbol"]!="1/h" || num(&peroxide["rate_constant"]["value"])?!=0.1155 || peroxide["reaction_orders"]["H2O2"]!=1. {return Err("peroxide conditions differ".into());}
            let data=read("openstax-peroxide.json")?;
            let series=data.as_array().ok_or("missing peroxide trajectory")?;
            if series.len()!=5 {return Err("incomplete peroxide trajectory".into());}
            let mut comparisons=Vec::new();
            for (point,(hours,published,half_digit)) in series.iter().zip([(0.,1.,0.0005),(6.,0.5,0.0005),(12.,0.25,0.0005),(18.,0.125,0.0005),(24.,0.0625,0.00005)]) {
                if num(&point["hours"])?!=hours {return Err("peroxide time mismatch".into());}
                let actual=num(&point["molarity"])?;
                let tolerance=half_digit+actual*(0.00005_f64*hours).exp_m1();
                near(actual,published,tolerance)?;
                comparisons.push(json!({"hours":hours,"calculated_M":actual,"published_M":published,"tolerance_M":tolerance}));
            }
            let r = rows.iter().find(|r|r["reaction"]=="A -> B").ok_or("model rate law")?;
            let k = num(&r["rate_constant"]["value"])?;
            if r["reaction_orders"]["A"] != 1. || r["rate_constant"]["unit"]["symbol"] != "1/s" {
                return Err("rate law order or units".into());
            }
            let bytes = std::fs::read(
                dir.with_file_name("concentration_time_series")
                    .join("data.csv"),
            )?;
            let mut reader = crate::records::Records::new(&bytes)?;
            let cols = reader.header.clone();
            let col = |s: &str| cols.iter().position(|x| x == s).ok_or("column");
            let (ti, ci) = (col("time")?, col("concentration")?);
            let mut n = 0;
            while let Some(rec) = reader.next()? {
                let t: Value = sciforge_hub::api::document::from_str(&rec[ti])?;
                let c: Value = sciforge_hub::api::document::from_str(&rec[ci])?;
                near(-num(&c["value"])?.ln(), k * num(&t["value"])?, 1e-12)?;
                n += 1;
            }
            if n != 601 {
                return Err("incomplete concentration series".into());
            }
            json!({"reference":"https://openstax.org/books/chemistry-atoms-first/pages/17-4-integrated-rate-laws","comparison":"Hydrogen peroxide trajectory using published rounded rate constant in inverse hours","results":comparisons,"internal_model_samples":n})
        }
        _ => return Ok(None),
    };
    Ok(Some(control))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_instantaneous_rate_as_hourly_rainfall() {
        let mut r = json!({"start":{"epoch":"12"},"end":{"epoch":"13"},"amount_mm":6.});
        assert!(row("meteorology/precipitation_accumulation", &r).is_err());
        r["amount_mm"] = json!(5.);
        assert!(row("meteorology/precipitation_accumulation", &r).is_ok());
    }
}
