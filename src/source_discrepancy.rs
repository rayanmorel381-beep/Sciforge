//! Evidence needed to attribute the published Charon density discrepancy.
use crate::Result;
use sciforge_hub::api::document::{Value, json};
use std::collections::BTreeMap;

pub fn charon(
    gm: f64,
    r: f64,
    density: f64,
    reference: &[f64],
    note: &Value,
    rows: &[Value],
    table: &BTreeMap<String, Value>,
) -> Result<Value> {
    use crate::diagnostic::verify_value;
    let g = sciforge_hub::domain::common::constants::G;
    let jpl = "https://ssd.jpl.nasa.gov/sats/phys_par/";
    let paper = "https://www.hou.usra.edu/meetings/lpsc2016/pdf/2176.pdf";
    // Bind the attribution to the reviewed editions and inputs. New mismatches need fresh evidence.
    if gm != 106.1
        || r != 606.
        || reference != [1.853, 0.004]
        || note["body"] != "Charon"
        || note["independent_source"] != paper
        || note["independent_density_g_cm3"].as_f64() != Some(1.702)
        || note["independent_uncertainty_g_cm3"].as_f64() != Some(0.021)
    {
        return Err("Charon evidence changed: repeat the source investigation".into());
    }
    let volume_m3 = |radius_km: f64| (4. / 3.) * std::f64::consts::PI * (radius_km * 1000.).powi(3);
    let density_si = |gm_km: f64, radius_km: f64| (gm_km * 1e9 / g) / volume_m3(radius_km) / 1000.;
    verify_value(density, density_si(gm, r), 1e-12)?;
    verify_value(density, 1.702, 0.021)?;
    let moon = rows
        .iter()
        .find(|row| row["body"] == "Moon")
        .ok_or("missing lunar control")?;
    let number = |v: &Value| v.as_f64().ok_or("missing lunar reference number");
    let lunar = density_si(
        number(&moon["gravitational_parameter"]["value"])?,
        number(&moon["radius"]["value"])?,
    );
    let lunar_ref = table.get("Moon").ok_or("missing lunar reference")?;
    verify_value(lunar, number(&lunar_ref[0])?, number(&lunar_ref[1])?)?;
    let q = |v: f64, u: &str| json!({"value":v,"unit":u});
    let example = |body: &str, actual: f64, published: f64, tol: f64, source: &str| json!({"subject":body,"calculated":q(actual,"g/cm3"),"published":q(published,"g/cm3"),"absolute_tolerance":tol,"source":source});
    Ok(
        json!({"classification":"source_inconsistent","subject":"Charon","quantity":"mean density","source":jpl,"source_locator":"Pluto / Charon (901), GM, mean radius and mean density; footnote *",
        "formula":"rho = (GM/G) / (4 pi r^3 / 3); convert to SI before division",
        "inputs":{"GM":q(gm,"km3/s2"),"mean_radius":q(r,"km"),"G":q(g,"m3/kg/s2")},
        "comparison":example("Charon",density,reference[0],reference[1],jpl),
        "corroboration":example("Charon",density,1.702,0.021,paper),
        "positive_control":example("Moon",lunar,number(&lunar_ref[0])?,number(&lunar_ref[1])?,jpl),
        "counterfactual":{"assumption":"Hold the JPL mean radius fixed and solve for GM using its printed density.","implied":q(reference[0]*1000.*volume_m3(r)*g/1e9,"km3/s2"),"published":q(gm,"km3/s2")},
        "conclusion":"The JPL density cell is inconsistent with the GM and mean radius in the same row. The published discrepancy is retained; its origin within JPL is unknown."}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attribution_requires_matching_inputs_independent_value_and_positive_control() {
        let rows = [
            json!({"body":"Moon","gravitational_parameter":{"value":4902.8},"radius":{"value":1737.4}}),
        ];
        let mut table = BTreeMap::from([("Moon".to_owned(), json!([3.344, 0.001]))]);
        let note = json!({"body":"Charon","jpl_g_cm3":1.853,"jpl_sigma_g_cm3":0.004,"independent_source":"https://www.hou.usra.edu/meetings/lpsc2016/pdf/2176.pdf","independent_density_g_cm3":1.702,"independent_uncertainty_g_cm3":0.021});
        let check = |gm, density, n: &Value, t: &BTreeMap<String, Value>| {
            charon(gm, 606., density, &[1.853, 0.004], n, &rows, t)
        };
        let actual = 1.705309370398771;
        assert!(check(106.1, actual, &note, &table).is_ok());
        assert!(check(107., actual, &note, &table).is_err());
        assert!(check(106.1, 1.853, &note, &table).is_err());
        assert!(check(106.1, actual, &Value::Null, &table).is_err());
        table.insert("Moon".into(), json!([1.853, 0.004]));
        assert!(check(106.1, actual, &note, &table).is_err());
    }
}
