//! Controls on serialized results using locally available reference material.
use crate::{
    Result,
    generate::{fixture, hash},
};
use sciforge_hub::api::document::{Value, json};
use std::{fs, path::Path};
fn number(v: &Value) -> Result<f64> {
    v.as_f64()
        .ok_or_else(|| "expected numeric reference field".into())
}
#[track_caller]
fn close(actual: f64, expected: f64, tol: f64) -> Result<()> {
    Ok(crate::diagnostic::verify_value(actual, expected, tol)?)
}
pub fn check(profile: &str, rows: &[Value], dir: &Path) -> Result<Value> {
    let mut details = crate::public_controls::verify_worked_cases(profile,dir)?;
    if let Some(control) = crate::public_controls::check(profile, rows)? { details.push(control); }
    if let Some(c) = crate::profile_checks::collection(profile, rows, dir)? {
        details.push(c)
    }
    if profile == "astronomy/filter_response" {
        let data: Value = sciforge_hub::api::document::from_reader(fs::File::open(dir.join("sdss2010-r.json"))?)?;
        let samples = data["samples"].as_array().ok_or("missing SDSS responses")?;
        let observed = [
            0.00154206, 0.0090048, 0.0388042, 0.100979, 0.18219, 0.256522, 0.321009,
            0.373377, 0.403135, 0.420936, 0.434445, 0.444652, 0.452306, 0.458342,
            0.464357, 0.469222, 0.474242, 0.478843, 0.479593, 0.479863, 0.484149,
            0.490001, 0.495387, 0.497989, 0.500397, 0.500982, 0.500557, 0.500218,
            0.501073, 0.500129, 0.496787, 0.478362, 0.432007, 0.340199, 0.216562,
            0.112062, 0.0501901, 0.0234261, 0.0115219, 0.0069502, 0.00334728,
        ];
        if data["band"] != "sdss2010-r" || number(&data["airmass"])? != 1.3 || samples.len()!=observed.len() {
            return Err("SDSS band, airmass or wavelength count mismatch".into());
        }
        let mut residuals = Vec::new();
        for (i,(sample,measurement)) in samples.iter().zip(observed).enumerate() {
            let wave = 5400. + 40.*i as f64;
            close(number(&sample["angstrom"])?,wave,0.)?;
            let actual = number(&sample["response"])?;
            residuals.push(json!({"angstrom":wave,"interpolated":actual,"published":measurement,"difference":actual-measurement}));
        }
        details.push(json!({"comparison":"SDSS r-band response reconstructed from alternating wavelength samples",
            "reference":"https://raw.githubusercontent.com/desihub/speclite/main/speclite/data/filters/sdss2010-r.ecsv",
            "instrument":"SDSS 2.5 m imager","airmass":1.3,"scope":"Interpolation residuals on 41 held-out wavelengths; no uncertainty threshold supplied.","samples":residuals}));
    }
    if profile == "biology/ecological_observation" {
        let case: Value = sciforge_hub::api::document::from_reader(fs::File::open(dir.join("palmer-islands.json"))?)?;
        let islands = case["islands"].as_array().ok_or("missing Palmer sites")?;
        if case["source"] != crate::public_controls::PALMER_SOURCE || case["species"] != json!(["Adelie","Chinstrap","Gentoo"])
            || case["survey"] != "Palmer Archipelago 2007-2009" || islands.len() != 3 {
            return Err("Palmer species, study or sites changed".into());
        }
        for ((row, (island, counts)), published) in islands.iter().zip(crate::public_controls::PALMER_ISLANDS).zip([2,2,1]) {
            if row["island"] != island || row["records_by_species"] != json!(counts.to_vec()) || row["observed_species"] != published {
                return Err(format!("Palmer species richness mismatch on {island}").into());
            }
            details.push(json!({"comparison":"Number of species represented among survey records","site":island,
                "inputs":counts.to_vec(),"calculated":row["observed_species"],"expected_from_published_species_list":published,
                "reference":crate::public_controls::PALMER_SOURCE,"scope":"Recorded occurrences; unsampled species may inhabit the island."}));
        }
    }
    if profile == "meteorology/precipitation_accumulation" {
        let case: Value = sciforge_hub::api::document::from_reader(fs::File::open(dir.join("pittsfield-2023-06.json"))?)?;
        if case["station"] != "PSF" || case["period"] != "2023-06"
            || case["source"] != crate::public_controls::PITTSFIELD_SOURCE || case["null_meaning"] != "trace"
            || case["daily_hundredths_inch"] != json!(crate::public_controls::PITTSFIELD_JUNE_2023.to_vec()) {
            return Err("Pittsfield CF6 station, period or daily WTR inputs changed".into());
        }
        let actual = number(&case["monthly_inches"])?;
        close(actual, 6.30, 1e-12)?;
        details.push(json!({"comparison":"30 daily WTR entries versus the published monthly total; traces preserved",
            "reference":crate::public_controls::PITTSFIELD_SOURCE,"unit":"inch","published":6.30,"calculated":actual,"difference":actual-6.30}));
    }
    if profile == "chemistry/spectrum" {
        let series: Vec<Value> = sciforge_hub::api::document::from_reader(
            fs::File::open(dir.join("bk7-transmission.json"))?)?;
        let reference = crate::public_controls::BK7_TRANSMISSION;
        if series.len() != reference.len() { return Err("incomplete N-BK7 transmission series".into()); }
        for (row, &(nm, input, expected)) in series.iter().zip(reference) {
            close(number(&row["wavelength_nm"])?, nm, 0.)?;
            close(number(&row["internal_transmittance_10_mm"])?, input, 0.)?;
            let actual = number(&row["internal_transmittance_25_mm"])?;
            // T^2.5 has slope <= 2.5 on [0,1]. Both columns are rounded to 0.001.
            let tolerance = 0.0005 * (1. + 2.5);
            crate::diagnostic::oracle("thickness scaling",actual, input.powf(2.5), 2e-15).map_err(|err|
                format!("SciForge thickness replay at {nm} nm, T(10 mm)={input}: {err}; inspect dataset/src/chemistry.rs and crates/lib/src/chemistry/analytical/spectrophotometry.rs"))?;
            if !(nm == 300. && input == 0.292 && expected == 0.050) {
                crate::diagnostic::named("N-BK7 public transmission",actual,expected,tolerance)?;
            }
            let status = if (actual - expected).abs() <= tolerance {
                "within tolerance"
            } else if nm == 300. && input == 0.292 && expected == 0.050 {
                "outside tolerance; origin of catalogue/model difference unresolved"
            } else {
                "outside tolerance; attribution pending"
            };
            details.push(json!({"status":status,"comparison":"internal transmittance, 25 mm of SCHOTT N-BK7",
                "reference":crate::public_controls::BK7_SOURCE,"wavelength_nm":nm,
                "input_10_mm":input,"calculated":actual,"published":expected,
                "difference":actual-expected,"absolute_tolerance":tolerance}));
        }
    }
    match profile {
        "astronomy/body_properties" => {
            use sciforge_hub::domain::astronomy::{celestial::MOONS, planetary::PLANETS};
            let mut expected = std::collections::BTreeMap::from([("Sun", None)]);
            expected.extend(PLANETS.iter().map(|(name, _)| (*name, Some("Sun"))));
            expected.extend(MOONS.iter().map(|(name, parent, _)| (*name, Some(*parent))));
            for row in rows {
                let name = row["body"].as_str().ok_or("missing body name")?;
                let parent = expected.remove(name).ok_or_else(|| format!("unexpected or duplicate body: {name}"))?;
                if row["parent_body"].as_str() != parent {
                    return Err(format!("{name}: incorrect parent body").into());
                }
            }
            if !expected.is_empty() { return Err(format!("missing physical bodies: {:?}",expected.keys()).into()); }
            details.push(json!({"comparison":"Canonical body names and parent bodies from SciForge; exactly one row per body","stars":1,"planets":PLANETS.len(),"satellites":MOONS.len()}));
        }
        "meteorology/cloud_observation" => {
            // NTSB KCRX 14:56 UTC observation body (remarks do not describe the layers).
            let bulletin = "KCRX 261456Z AUTO 20011KT 4SM FEW026 BKN035 OVC042 26/23 A2966";
            use sciforge_hub::prelude::{DomainType,Experiment,ParameterValue};
            let result = crate::generate::execute(&mut std::io::sink(), &Experiment::new(DomainType::Meteorology,"metar")
                .param("text",ParameterValue::Text(bulletin.into())))?;
            let observation: Value = sciforge_hub::api::document::from_str(&result.to_json())?;
            let clouds = observation["clouds"].as_array().ok_or("expected cloud layers")?;
            let expected = [("FEW", 792.48), ("BKN", 1066.8), ("OVC", 1280.16)];
            if observation["station"] != "KCRX" || observation["utc_group"] != "261456Z"
                || clouds.len() != expected.len() {
                return Err("KCRX identity or layer count mismatch".into());
            }
            for (layer, (cover, height)) in clouds.iter().zip(expected) {
                if layer["cover"] != cover { return Err("KCRX cover mismatch".into()); }
                close(layer["base_m"].as_f64().ok_or("missing cloud base")?, height, 1e-9)?;
            }
            details.push(json!({"type":"same-input decoding, not a cloud forecast","input":bulletin,"bases_m_agl":expected.map(|(_,h)|h),"source":"https://data.ntsb.gov/Docket/Document/docBLOB?ID=40342696&FileExtension=.PDF&FileName=Meteorology+5+-+Factual+Report+of+Group+Chairman-Master.PDF"}));
        }
        "geology/seismic_event" => {
            // Published moment from waveform inversion and Mw rounded to one decimal.
            let moment_nm = 4.3e22;
            let magnitude = crate::generate::scalar(&mut std::io::sink(),sciforge_hub::prelude::DomainType::Geology,"moment_magnitude",&[("seismic_moment",moment_nm)])?;
            close(magnitude, 9.0, 0.05)?;
            details.push(json!({"type":"same-input moment-to-magnitude calculation only","moment_nm":moment_nm,"calculated_mw":magnitude,"published_mw":9.0,"source":"https://doi.org/10.5047/eps.2011.06.050"}));
        }
        "biology/taxonomic_reference" => {
            let [row] = rows else { return Err("expected one NCBI taxon".into()) };
            if row["taxon_id"] != "NCBITaxon:3702" || row["accepted_name"] != "Arabidopsis thaliana"
                || row["rank"] != "species" || row["synonyms"] != json!(["Arabis thaliana L., 1753"]) {
                return Err("NCBI taxon 3702 name, rank or selected basionym mismatch".into());
            }
            details.push(json!({"comparison":"Taxid, accepted binomial, rank and selected basionym","source":"https://www.ncbi.nlm.nih.gov/Taxonomy/Browser/wwwtax.cgi?id=3702"}));
        }
        "chemistry/species" => {
            for (id, public_formula, charge, cid) in [("H2O","H2O",0,962),("H3O+","H3O+",1,123332),("OH-","HO-",-1,961)] {
                let mut matches = rows.iter().filter(|r| r["species_id"] == id);
                let row = matches.next().ok_or("missing PubChem comparison species")?;
                let formula = row["formula"].as_str().ok_or("missing formula")?;
                let normalized = if formula == "OH-" { "HO-" } else { formula };
                if matches.next().is_some() || normalized != public_formula || row["charge"] != charge {
                    return Err(format!("PubChem CID {cid}: identity, formula or charge mismatch").into());
                }
                details.push(json!({"comparison":"Molecular formula and formal charge","source":format!("https://pubchem.ncbi.nlm.nih.gov/compound/{cid}"),"species":id}));
            }
        }
        "biology/ecological_interactions" => {
            let [row] = rows else { return Err("expected one herbivory edge".into()) };
            if row["source_taxon"] != "Pieris rapae" || row["target_taxon"] != "Arabidopsis thaliana"
                || row["interaction"] != "herbivory" || row["direction"] != "consumer to resource" {
                return Err("published consumer–host association mismatch".into());
            }
            details.push(json!({"comparison":"Published larval feeding association only; model garden and season are simulated","source":"https://pmc.ncbi.nlm.nih.gov/articles/PMC12178948/"}));
        }
        "astronomy/time_corrections" => details.push(crate::time_reference::check(rows)?),
        "astronomy/ephemeris" => details.push(crate::ephemeris_reference::check(rows)?),
        "maths/interpolation_problem" | "maths/statistical_sample" => {
            let read = |f: &str| -> Result<Value> {
                Ok(sciforge_hub::api::document::from_reader(fs::File::open(dir.join(f))?)?)
            };
            let (x, y) = if profile.ends_with("statistical_sample") {
                let data = read("data.json")?;
                (data["x"].clone(), data["y"].clone())
            } else {
                (read("nodes.json")?, read("values.json")?)
            };
            let x = x.as_array().ok_or("nodes")?;
            let y = y.as_array().ok_or("values")?;
            if x.len() != 33 || y.len() != 33 {
                return Err("incomplete quadratic grid".into());
            }
            for (i, (x, y)) in x.iter().zip(y).enumerate() {
                close(number(x)?, i as f64 / 32., 0.)?;
                close(number(y)?, (i * i) as f64 / 1024., 0.)?;
            }
            details.push(json!({"comparison":"All 33 abscissas and quadratic ordinates versus exact rational values","type":"manufactured solution"}));
        }
        "maths/quadrature_problem" => {
            let integrand: Value =
                sciforge_hub::api::document::from_reader(fs::File::open(dir.join("integrand.json"))?)?;
            let rule: Value = sciforge_hub::api::document::from_reader(fs::File::open(dir.join("rule.json"))?)?;
            if integrand["expression"] != "x^2" || integrand["variable"] != "x" {
                return Err("unknown quadrature integrand".into());
            }
            let xs = rule["nodes"].as_array().ok_or("nodes")?;
            let weights = rule["weights"].as_array().ok_or("weights")?;
            if xs.len() != 3 || weights.len() != 3 {
                return Err("incomplete Simpson rule".into());
            }
            for degree in 0..=3 {
                let mut moment = 0.;
                for (x, w) in xs.iter().zip(weights) {
                    moment += number(w)? * number(x)?.powi(degree);
                }
                close(moment, 1. / f64::from(degree + 1), 1e-14)?;
            }
            details.push(json!({"comparison":"Moments of the supplied quadrature rule versus exact integrals on [0,1] for degrees 0 through 3","type":"analytical"}));
        }
        "meteorology/weather_analysis_grid"
        | "meteorology/forecast_grid"
        | "meteorology/ensemble_forecast" => {
            if profile.ends_with("ensemble_forecast") {
                let score:Value=sciforge_hub::api::document::from_reader(fs::File::open(dir.join("scores-crps.json"))?)?;
                let series=score["empirical_and_fair"].as_array().ok_or("missing ensemble scores")?;
                if series.len()!=3 {return Err("ensemble verification times mismatch".into());}
                for (time,(pair,expected)) in series.iter().zip([1.111,1.422,2.133]).enumerate() {
                    let empirical=number(&pair[0])?;
                    close(empirical,expected,0.0005)?;
                    details.push(json!({"comparison":"Empirical ensemble CRPS for ten published forecast members","time_index":time,
                        "calculated":empirical,"published":expected,"difference":empirical-expected,
                        "reference":"https://scores.readthedocs.io/en/stable/tutorials/CRPS_for_Ensembles.html"}));
                }
                close(number(&series[0][1])?,1.056,0.0005)?;
            } else {
                let data:Value=sciforge_hub::api::document::from_reader(fs::File::open(dir.join("ucar-neighborhood.json"))?)?;
                let cells=data["event_mask"].as_array().ok_or("missing MET verification grid")?;
                let occupied=if profile.ends_with("analysis_grid") {[5,7,13,16,17,19]} else {[0,8,10,12,18,22]};
                if cells.len()!=25 {return Err("incomplete MET verification grid".into());}
                for (i,cell) in cells.iter().enumerate() {
                    close(number(cell)?,if occupied.contains(&i) {1.} else {0.},0.)?;
                }
                let fraction=number(&data["fraction"])?;
                close(fraction,0.24,1e-15)?;
                details.push(json!({"comparison":"Observed or forecast 5x5 mask: event area divided by total area",
                    "reference":"https://www2.mmm.ucar.edu/wrf/users/workshops/WS2009/Tutorials/MET_Tutorial_20090626.pdf",
                    "scope":"Mittermaier worked spatial-verification case; no geographic model cycle specified.",
                    "published":0.24,"calculated":fraction,"difference":fraction-0.24}));
            }
            let example:Value=sciforge_hub::api::document::from_reader(fs::File::open(dir.join("ncep-sigma995.json"))?)?;
            if example["latitude_deg_north"]!=json!([75.,72.5,70.]) || example["longitude_deg_east"]!=json!([200.,202.5,205.])
                || example["unit"]!="K" || example["level"]!="sigma 0.995" || example["variable"]!="air temperature" {
                return Err("NCEP sigma grid coordinates, variable or units changed".into());
            }
            let ncep="https://tutorial.xarray.dev/intermediate/datastructures-intermediate.html";
            if profile.ends_with("analysis_grid") {
                if example["date"]!="2013-01-01" {return Err("NCEP analysis date mismatch".into());}
                for (utc,held_out) in [("00Z",[242.5,243.8,244.5,244.7,249.8]),("06Z",[242.7,243.6,244.1,244.2,252.89])] {
                    let data=example[utc].as_array().ok_or("missing NCEP analysis")?;
                    if data.len()!=5 {return Err("incomplete NCEP reconstruction".into());}
                    for ((cell,actual),measured) in [1,3,4,5,7].into_iter().zip(data).zip(held_out) {
                        let value=number(actual)?;
                        details.push(json!({"comparison":"Interior and edge temperatures reconstructed from the four coarse-grid corners",
                            "reference":ncep,"date":"2013-01-01","utc":utc,"row_major_index":cell,
                            "published_K":measured,"calculated_K":value,"difference_K":value-measured}));
                    }
                }
            } else {
                if example["initialized_utc"]!="2013-01-01T06:00Z" || example["valid_utc"]!="2013-01-01T12:00Z" {
                    return Err("NCEP forecast dates mismatch".into());
                }
                let verifying=[242.3,242.2,242.3,244.6,244.39,244.,256.2,255.5,254.2];
                let baseline=[242.1,242.7,243.1,243.6,244.1,244.2,253.2,252.89,252.1];
                let previous=[241.2,242.5,243.5,243.8,244.5,244.7,250.,249.8,248.89];
                let members:&[&str]=if profile.ends_with("ensemble_forecast") {&["linear_trend_K","persistence_K"]} else {&["linear_trend_K"]};
                for &member in members {
                    let cells=example[member].as_array().ok_or("missing forecast member")?;
                    if cells.len()!=9 {return Err("incomplete 3 by 3 forecast grid".into());}
                    for (i,(cell,measured)) in cells.iter().zip(verifying).enumerate() {
                        let actual=number(cell)?;
                        let expected=if member=="persistence_K" {baseline[i]} else {2.*baseline[i]-previous[i]};
                        close(actual,expected,1e-12)?;
                        details.push(json!({"comparison":"Six-hour baseline hindcast verified against withheld 12 UTC analysis",
                            "reference":ncep,"model":member,"row_major_index":i,"published_K":measured,
                            "calculated_K":actual,"difference_K":actual-measured,"valid_utc":example["valid_utc"]}));
                    }
                }
            }
            let grid: Value = sciforge_hub::api::document::from_reader(fs::File::open(dir.join("grid.json"))?)?;
            if grid["shape"] != json!([8, 8]) || grid["spacing_m"] != json!([1000, 1000]) {
                return Err("weather grid geometry mismatch".into());
            }
            let tau = std::f64::consts::TAU;
            for (member, row) in rows.iter().enumerate() {
                let field: Value = sciforge_hub::api::document::from_reader(fs::File::open(
                    dir.join(row["field_resource"].as_str().ok_or("field file")?),
                )?)?;
                let values = field["values"].as_array().ok_or("temperature field")?;
                if values.len() != 64 {
                    return Err("incomplete temperature field".into());
                }
                let shift = if profile.ends_with("analysis_grid") {
                    0.
                } else {
                    tau * (2. + member as f64 * 0.2) * 3600. / 8000.
                };
                for (i, v) in values.iter().enumerate() {
                    let x = tau * (i % 8) as f64 / 8.;
                    let y = tau * (i / 8) as f64 / 8.;
                    let expected = 280. + 1.5 * ((x + y - shift).cos() + (x - y - shift).cos());
                    close(number(v)?, expected, 1e-10)?
                }
            }
            details.push(json!({"comparison":"Every temperature cell against the two traveling Fourier modes of the analytical solution","cells":64*rows.len(),"absolute_tolerance_K":1e-10}));
        }
        "physics/fluid_flow_field" => {
            let boundary: Value =
                sciforge_hub::api::document::from_reader(fs::File::open(dir.join("boundary.json"))?)?;
            let row = rows.first().ok_or("missing centreline")?;
            let umax = -number(&boundary["pressure_gradient_Pa_m"])?
                * number(&boundary["plate_separation_m"])?.powi(2)
                / (8. * number(&row["viscosity"]["value"])?);
            for (i, u) in [umax, 0., 0.].into_iter().enumerate() {
                close(number(&row["velocity"]["components"][i])?, u, 1e-12)?;
            }
            details.push(json!({"comparison":"Centreline velocity versus exact no-slip plane Poiseuille solution using the archived boundary conditions","type":"analytical"}));
        }
        "physics/circuit_network" => {
            let read = |f: &str| -> Result<Value> {
                Ok(sciforge_hub::api::document::from_reader(fs::File::open(dir.join(f))?)?)
            };
            let c = read("components.json")?;
            let wires = read("connections.json")?;
            let s = read("sources.json")?;
            if wires["R1"] != json!(["in", "out"])
                || wires["R2"] != json!(["out", "0"])
                || s["dc"]["nodes"] != json!(["in", "0"])
            {
                return Err("divider topology changed".into());
            }
            let a = number(&c["R1"]["ohm"])?;
            let b = number(&c["R2"]["ohm"])?;
            let volts = number(&s["dc"]["V"])?;
            let example=rows.iter().find(|r|r["components_resource"]=="openstax-components.json").ok_or("missing OpenStax network")?;
            let topology=read("openstax-connections.json")?;
            let components=read("openstax-components.json")?;
            if read("openstax-sources.json")?["dc"]["V"]!=12. || topology!=json!({"R1":["in","a"],"R2":["a","b"],"R3":["b","0"]}) || components!=json!({"R1":{"ohm":1.},"R2":{"ohm":6.},"R3":{"ohm":13.}}) {return Err("OpenStax circuit inputs differ".into());}
            for (field,unit,expected) in [("equivalent_resistance","ohm",20.),("current","A",0.60),("drop_R1","V",0.60),("drop_R2","V",3.6),("drop_R3","V",7.8)] {
                let result=&example["parameters"][field];
                if result["unit"]["symbol"]!=unit {return Err("incorrect circuit unit".into());}
                close(number(&result["value"])?,expected,1e-12)?;
            }
            details.push(json!({"reference":"https://openstax.org/books/physics/pages/19-2-series-circuits","comparison":"12 V applied across 1, 6 and 13 ohms in series","calculated":example["parameters"],"published":{"ohms":20,"amperes":0.60,"drops_V":[0.60,3.6,7.8]}}));
            let current = volts / (a + b);
            close(current, 0.005, 1e-12)?;
            close(current * b, 5., 1e-12)?;
            details.push(json!({"comparison":"Kirchhoff current and output voltage for the serialized unloaded divider","current_A":current,"output_V":current*b}));
        }
        "maths/probability_distribution" => {
            if rows.len() != 19 {
                return Err("incomplete probability grid".into());
            }
            for (i, row) in rows.iter().enumerate() {
                let p = number(&row["parameters"]["p"])?;
                close(p, (i + 1) as f64 / 20., 1e-15)?;
                let table: Value = sciforge_hub::api::document::from_reader(fs::File::open(
                    dir.join(row["table_resource"].as_str().ok_or("missing PMF")?),
                )?)?;
                let values = table["mass"].as_array().ok_or("missing probabilities")?;
                if values.len() != 21 || table["k"] != json!((0..=20).collect::<Vec<_>>()) {
                    return Err("incomplete binomial support".into());
                }
                let mut coefficient = 1u64;
                let mut total = 0.;
                for (k, v) in values.iter().enumerate() {
                    let mass = number(v)?;
                    close(
                        mass,
                        coefficient as f64 * p.powi(k as i32) * (1. - p).powi(20 - k as i32),
                        1e-12,
                    )?;
                    total += mass;
                    coefficient = coefficient * (20 - k as u64) / (k as u64 + 1);
                }
                close(total, 1., 1e-12)?;
            }
            details.push(json!({"comparison":"All 399 probabilities versus the exact binomial coefficient formula and normalization","absolute_tolerance":1e-12}));
        }
        "biology/biostatistical_cohort_summary" | "biology/ecological_observation" => {
            let bytes = std::fs::read(dir.with_file_name("abundance_sample").join("data.csv"))?;
            let mut csv = crate::records::Records::new(&bytes)?;
            let h = csv.header.clone();
            let index = |name: &str| {
                h.iter()
                    .position(|v| v == name)
                    .ok_or("missing quadrat column")
            };
            let (id, abundance) = (index("sample_id")?, index("abundance")?);
            let mut counts = std::collections::BTreeMap::new();
            while let Some(r) = csv.next()? {
                let a: Value = sciforge_hub::api::document::from_str(&r[abundance])?;
                counts.insert(r[id].to_string(), number(&a["value"])?);
            }
            if counts.len() != 24 {
                return Err("quadrat coverage mismatch".into());
            }
            if profile.ends_with("observation") {
                for r in rows {
                    let n = counts
                        .remove(r["event_id"].as_str().ok_or("event ID")?)
                        .ok_or("unmatched quadrat")?;
                    if r["detection"] != if n > 0. { "present" } else { "absent" } {
                        return Err("detection/count mismatch".into());
                    }
                }
                if !counts.is_empty() {
                    return Err("missing ecological detections".into());
                }
            } else {
                let n = counts.len() as f64;
                let mean = counts.values().sum::<f64>() / n;
                let sd = (counts.values().map(|x| x * x).sum::<f64>() / n - mean * mean).sqrt();
                let row = rows.first().ok_or("missing summary")?;
                close(number(&row["sample_size"])?, n, 0.)?;
                close(number(&row["estimate"]["value"])?, mean, 1e-12)?;
                close(number(&row["dispersion"]["magnitude"])?, sd, 1e-12)?;
            }
            details.push(json!({"comparison":"Cross-profile reconciliation with 24 serialized counts; internal consistency only","type":"cross-profile"}));
        }
        "meteorology/climate_normal" => {
            let bytes = std::fs::read(dir.with_file_name("surface_observation").join("data.csv"))?;
            let mut csv = crate::records::Records::new(&bytes)?;
            let i = csv
                .header
                .iter()
                .position(|f| f == "temperature")
                .ok_or("missing temperature")?;
            let (mut count, mut mean) = (0, 0.);
            while let Some(record) = csv.next()? {
                let q: Value = sciforge_hub::api::document::from_str(&record[i])?;
                count += 1;
                mean += (number(&q["value"])? - mean) / f64::from(count);
            }
            if count != 8760 {
                return Err("incomplete hourly year".into());
            }
            close(
                number(&rows.first().ok_or("missing normal")?["value"]["value"])?,
                mean,
                1e-9,
            )?;
            close(mean, 288., 1e-9)?;
            details.push(json!({"comparison":"Mean of all stored hourly values and exact mean of periodic harmonics","hours":count,"type":"model, not a 30-year observational normal"}));
        }
        "chemistry/reaction_stoichiometry" => {
            let (mut h, mut o, mut charge) = (0., 0., 0.);
            let mut species = std::collections::BTreeSet::new();
            for row in rows {
                let coeff = number(&row["signed_coefficient"])?;
                let (nh, no, z) = match row["species"].as_str() {
                    Some("H2O") => (2., 1., 0.),
                    Some("H3O+") => (3., 1., 1.),
                    Some("OH-") => (1., 1., -1.),
                    _ => return Err("unexpected water-ion species".into()),
                };
                let name = row["species"].as_str().ok_or("missing species")?;
                let expected = if name == "H2O" { -2.0 } else { 1.0 };
                if !species.insert(name) || coeff != expected || row["phase"] != "aqueous" {
                    return Err("invalid or duplicate aqueous autoionization coefficient".into());
                }
                h += coeff * nh;
                o += coeff * no;
                charge += coeff * z;
            }
            if species.len() != 3 { return Err("incomplete water autoionization reaction".into()); }
            for balance in [h, o, charge] {
                close(balance, 0., 0.)?
            }
            details.push(json!({"comparison":"Exact hydrogen, oxygen and electric charge balances across the reaction","type":"conservation law"}));
        }
        "physics/electromagnetic_field" => {
            let curves:Value=sciforge_hub::api::document::from_reader(fs::File::open(dir.join("openstax-waves.json"))?)?;
            let h=std::f64::consts::FRAC_1_SQRT_2;
            for (axis,period,amplitude,samples) in [
                ("position_m",1.5,60.,[1.,h,0.,-h,-1.,-h,0.,h,1.]),
                ("time_s",5e-7,30.,[0.,h,1.,h,0.,-h,-1.,-h,0.])] {
                let curve=&curves[axis];
                let field=curve["electric_field_V_m"].as_array().ok_or("missing electric field")?;
                let coordinate=curve["coordinate"].as_array().ok_or("missing wave coordinate")?;
                if field.len()!=9 || coordinate.len()!=9 { return Err("incomplete wave cycle".into()); }
                for (i,sample) in samples.into_iter().enumerate() {
                    close(number(&coordinate[i])?,period*i as f64/8.,0.)?;
                    close(number(&field[i])?,amplitude*sample,1e-12)?;
                }
            }
            details.push(json!({"comparison":"Nine exact phase samples on each of two published waveforms, one spatial and one temporal",
                "scope":"Analytical benchmark of Figure 24.8; electric field in V/m",
                "reference":"https://openstax.org/books/college-physics-ap-courses/pages/24-2-production-of-electromagnetic-waves"}));
        }
        "meteorology/storm_track" => {
            let doc:Value=sciforge_hub::api::document::from_reader(fs::File::open(dir.join("katrina.json"))?)?;
            let points=doc["track"].as_array().ok_or("missing Katrina analyses")?;
            let observed=[[23.8,-76.2,30.],[25.4,-76.9,40.],[26.1,-78.4,50.],[26.2,-79.6,60.],
                [25.4,-81.3,65.],[24.9,-82.6,85.],[24.4,-84.,95.],[24.5,-85.3,100.],
                [25.2,-86.7,125.],[26.3,-88.6,150.],[28.2,-89.6,125.]];
            if doc["system"]!="AL122005" || points.len()!=observed.len() {return Err("Katrina storm identity or analysis count".into());}
            for (i,(point,values)) in points.iter().zip(observed).enumerate() {
                let utc=format!("2005-08-{:02}T{:02}:00Z",24+i/2,6+12*(i%2));
                if point["utc"].as_str()!=Some(&utc) {return Err("Katrina UTC mismatch".into());}
                for (field,measured) in ["latitude_deg_north","longitude_deg_east","max_wind_kt"].into_iter().zip(values) {
                    let actual=number(&point[field])?;
                    details.push(json!({"comparison":"Six-hour midpoint reconstruction vs NHC best track","utc":utc,"field":field,
                        "published":measured,"calculated":actual,"difference":actual-measured,"reference":"https://www.nhc.noaa.gov/data/tcr/AL122005_Katrina.pdf",
                        "scope":"Table 1, retrospective track reconstruction; surrounding 12-hour fixes are inputs."}));
                }
            }
        }
        "meteorology/ocean_profile" => {
            let cast:Value=sciforge_hub::api::document::from_reader(fs::File::open(dir.join("gsw-profile.json"))?)?;
            if cast["sea_pressure_dbar"]!=json!([50.,250.]) {return Err("unexpected GSW hold-out pressures".into());}
            for (key,observations) in [("in_situ_ITS90_degC",[28.4329,10.2600]),("absolute_salinity_g_kg",[34.8915,34.8472])] {
                let results=cast[key].as_array().ok_or("missing cast variable")?;
                if results.len()!=2 {return Err("unexpected cast length".into());}
                for (i,measured) in observations.into_iter().enumerate() {
                    let actual=number(&results[i])?;
                    details.push(json!({"comparison":"Held-out vertical cast measurement vs linear reconstruction in sea pressure",
                        "series":key,"sea_pressure_dbar":cast["sea_pressure_dbar"][i],"predicted":actual,"published":measured,"difference":actual-measured,
                        "reference":"https://www.teos-10.org/pubs/gsw/html/gsw_CT_from_t.html","scope":"Temperature and absolute salinity inputs of the published cast; conservative temperature is a separate quantity."}));
                }
            }
        }
        "physics/tribology_measurement" => {
            let resource: Value = sciforge_hub::api::document::from_reader(fs::File::open(dir.join("block-on-paper.json"))?)?;
            let trials = resource["trials"].as_array().ok_or("missing held-out trials")?;
            let observed = [
                ("thin wood",1.471,1.161),("thin wood",3.004,2.161),
                ("thick wood",2.046,1.116),("thick wood",2.960,2.167),
                ("thick felt",2.510,1.041),("thick felt",4.079,4.077),
                ("thin felt",2.435,1.644),("thin felt",4.709,3.705),
            ];
            if trials.len() != observed.len() {return Err("incomplete force series".into());}
            for (i,(trial,(surface,peak,mean))) in trials.iter().zip(observed).enumerate() {
                let load = [5.635,10.535][i%2];
                if trial["surface"] != surface || number(&trial["load_N"])? != load {
                    return Err("held-out friction contact or load mismatch".into());
                }
                for (field,measured) in [("peak_static_N",peak),("mean_kinetic_N",mean)] {
                    let predicted = number(&trial[field])?;
                    details.push(json!({"comparison":"Held-out friction force versus constant coefficient inferred at 0.735 N",
                        "reference":"https://gradebuddy.com/doc/3582137/lab-report-3-friction/","source_author":"Benjamin Yin",
                        "surface":surface,"load_N":load,"field":field,"predicted_N":predicted,"measured_N":measured,
                        "difference_N":predicted-measured,"scope":"Force-sensor experimental residual. No uncertainty bound is published for these trials."}));
                }
            }
        }
        "biology/anthropometric_segments" => {
            let doc:Value=sciforge_hub::api::document::from_reader(fs::File::open(dir.join("dempster-radii.json"))?)?;
            let segments=doc["segments"].as_array().ok_or("missing Dempster segments")?;
            let observations=[
                ("hand",0.298,0.506,0.494,0.587,0.577),
                ("forearm",0.303,0.43,0.57,0.526,0.647),
                ("upper arm",0.322,0.436,0.564,0.542,0.645),
                ("forearm and hand",0.468,0.682,0.318,0.827,0.565),
                ("upper extremity",0.368,0.53,0.47,0.645,0.596),
                ("foot",0.475,0.5,0.5,0.69,0.69),
                ("leg",0.302,0.433,0.567,0.528,0.643),
                ("thigh",0.323,0.433,0.567,0.54,0.653),
                ("lower extremity",0.326,0.447,0.553,0.56,0.65),
                ("head",0.495,1.0,0.0,1.116,0.495),
                ("trunk",0.406,0.495,0.505,0.64,0.648),
                ("head arms trunk to joint",0.496,0.626,0.374,0.798,0.621),
                ("head arms trunk to mid-rib",0.903,1.142,-0.142,1.456,0.914),
            ];
            if segments.len()!=observations.len() {return Err("Dempster segment count".into());}
            for (row,(name,central,prox_dist,dist_dist,proximal,distal)) in segments.iter().zip(observations) {
                if row["segment"]!=name {return Err("Dempster segment identity mismatch".into());}
                for (axis,distance,expected) in [("proximal",prox_dist,proximal),("distal",dist_dist,distal)] {
                    let actual=number(&row[axis])?;
                    let independent=f64::hypot(central,distance);
                    crate::diagnostic::oracle("parallel axis identity",actual,independent,2e-15)?;
                    // Bound for rounding both inputs of hypot and its tabulated output.
                    let tolerance=0.0005*(1.+std::f64::consts::SQRT_2);
                    let status=if (actual-expected).abs()<=tolerance {"within rounding tolerance"} else {"outside tolerance; tabulated radii do not satisfy parallel-axis identity at printed precision"};
                    details.push(json!({"comparison":"Parallel-axis reconstruction of dimensionless radius of gyration",
                        "reference":"https://www.fmed.uba.ar/sites/default/files/2025-04/Parametros%20de%20segmentos%20corporales-%20Robertson%20et%20al%20%20_chapter%202.pdf",
                        "scope":"Dempster segment parameters, table 3.2. Only rows with tabulated endpoint radii.","segment":name,"axis":axis,
                        "central_radius":central,"axis_distance":distance,"independent_result":independent,"published":expected,"calculated":actual,"difference":actual-expected,"absolute_tolerance":tolerance,"status":status}));
                }
            }
        }
        "biology/phenology_event" => {
            let doc:Value=sciforge_hub::api::document::from_reader(fs::File::open(dir.join("tidal-basin.json"))?)?;
            let seasons=doc["seasons"].as_array().ok_or("missing Tidal Basin seasons")?;
            let dates=[("2023",18.,23.),("2024",15.,17.),("2025",23.,28.),("2026",22.,26.)];
            if seasons.len()!=dates.len() {return Err("missing held-out bloom season".into());}
            close(number(&doc["median_lag_days"])?,3.,0.)?;
            for (row,(year,start,peak)) in seasons.iter().zip(dates) {
                if row["year"]!=year || number(&row["puffy_white_march_day"])?!=start {return Err("NPS season or onset mismatch".into());}
                let prediction=number(&row["predicted_peak_march_day"])?;
                close(prediction,start+3.,0.)?;
                details.push(json!({"comparison":"Held-out Tidal Basin peak bloom date (70% of Yoshino blossoms open)",
                    "reference":"https://www.nps.gov/subjects/cherryblossom/bloom-watch.htm","year":year,
                    "forecast_march_day":prediction,"observed_march_day":peak,"error_days":prediction-peak,
                    "scope":"Median stage lag trained on 2018-2022. A phenological baseline, independent of the thermal-chamber scenario."}));
            }
        }
        "biology/movement_track" => {
            let sample: Value = sciforge_hub::api::document::from_reader(fs::File::open(dir.join("brock-steps.json"))?)?;
            let steps = sample["steps"].as_array().ok_or("missing Brock steps")?;
            let expected = [158.0285,1308.6252,1073.9320,1305.8135,103.7690];
            let dates = ["1993-07-01","1993-07-03","1993-07-06","1993-07-07","1993-07-08","1993-07-09"];
            if sample["track"] != "Brock" || steps.len() != expected.len() { return Err("Brock track identity or length changed".into()); }
            for (i,(step, distance)) in steps.iter().zip(expected).enumerate() {
                if step["start_date"] != dates[i] || step["end_date"] != dates[i+1] {
                    return Err("Brock fix times changed".into());
                }
                let actual = number(&step["distance_m"])?;
                close(actual,distance,0.00005)?;
                details.push(json!({"comparison":"Brock distance between observed fixes","reference":"https://clementcalenge.r-universe.dev/adehabitatLT/doc/adehabitatLT.pdf",
                    "start_date":dates[i],"end_date":dates[i+1],"published_m":distance,"calculated_m":actual,"difference_m":actual-distance}));
            }
        }
        "geology/elevation_grid" | "astronomy/sky_image" => {
            let read = |f: &str| -> Result<Value> {
                Ok(sciforge_hub::api::document::from_reader(fs::File::open(dir.join(f))?)?)
            };
            if profile.ends_with("sky_image") {
                let stack = read("space-math-coadd.json")?;
                let means = stack["mean_pixel_intensity"].as_array().ok_or("missing stacked pixels")?;
                if means.len()!=5 {return Err("Space Math image dimensions changed".into());}
                for (i,(pixel,expected)) in means.iter().zip([116.,115.,130.,117.,116.]).enumerate() {
                    let actual=number(pixel)?;
                    close(actual,expected,0.5)?;
                    details.push(json!({"comparison":"Mean across nine registered frames, against NASA's rounded answer",
                        "pixel":i+1,"published":expected,"calculated":actual,"difference":actual-expected,
                        "reference":"https://spacemath.gsfc.nasa.gov/SMBooks/SMBook5.pdf",
                        "scope":"Space Math V problem 63, five-pixel teaching dataset. The photographic 2MASS illustration is separate."}));
                }
                let a = read("pixels.json")?;
                let values = a["values"].as_array().ok_or("pixels")?;
                if a["shape"] != json!([33, 33]) || values.len() != 1089 {
                    return Err("PSF geometry mismatch".into());
                }
                for (i, v) in values.iter().enumerate() {
                    let x = (i % 33) as f64 - 16.;
                    let y = (i / 33) as f64 - 16.;
                    close(-8. * number(v)?.ln(), x * x + y * y, 1e-10)?;
                }
            } else {
                let a = read("grid.json")?;
                let mask = read("mask.json")?;
                let z = a["heights_m"].as_array().ok_or("heights")?;
                if z.len() != 256
                    || mask["valid"] != json!(vec![true; 256])
                    || a["shape"] != json!([16, 16])
                {
                    return Err("DEM grid mismatch".into());
                }
                let terrain = read("maunga-whau.json")?;
                let terrain_mask = read("maunga-whau-mask.json")?;
                let samples = terrain["heights_m"].as_array().ok_or("missing Maunga Whau heights")?;
                let observed = [101.,102.,103.,104.,105.,106.,107.,108.];
                if terrain["shape"] != json!([4,2]) || terrain["spacing_m"] != 20 ||
                    samples.len() != observed.len() || terrain_mask["shape"] != terrain["shape"] ||
                    terrain_mask["valid"] != json!(vec![true;8]) {
                    return Err("Maunga Whau grid shape, spacing or mask mismatch".into());
                }
                let mut residuals = Vec::new();
                for (i, (sample, published)) in samples.iter().zip(observed).enumerate() {
                    let actual = number(sample)?;
                    residuals.push(json!({"source_row":2+2*(i/2),"source_column":2+2*(i%2),
                        "interpolated_m":actual,"published_m":published,"difference_m":actual-published}));
                }
                details.push(json!({"comparison":"Eight held-out Maunga Whau map heights against interpolation of adjacent coarse nodes",
                    "reference":"https://stat.ethz.ch/R-manual/R-devel/library/datasets/html/volcano.html",
                    "values_source":"https://raw.githubusercontent.com/wch/r-source/trunk/src/library/datasets/data/volcano.R",
                    "scope":"Rows 1-9 and columns 1-5 of the 10 m source grid. Residuals measure interpolation error on the digitized surface.",
                    "samples":residuals}));
                close(number(&z[0])?, 100., 0.)?;
                for i in 1..256 {
                    let (offset, step) = if i % 16 == 0 { (16, -0.1) } else { (1, -0.2) };
                    close(number(&z[i])? - number(&z[i - offset])?, step, 1e-12)?;
                }
            }
            details.push(json!({"comparison":"All serialized cells versus prescribed Gaussian radial law or planar gradients","type":"analytical"}));
        }
        "maths/pde_boundary_value" => {
            let mut mesh =
                sciforge_hub::api::document::from_reader::<_, Value>(fs::File::open(dir.join("mesh.json"))?)?;
            let boundary: Value =
                sciforge_hub::api::document::from_reader(fs::File::open(dir.join("boundary.json"))?)?;
            if boundary["nodes"] != json!([0, 32]) || boundary["values"] != json!([0, 0]) {
                return Err("Dirichlet conditions".into());
            }
            let nodes = mesh["nodes"].take();
            let nodes = nodes.as_array().ok_or("mesh nodes")?;
            if nodes.len() != 33 {
                return Err("mesh size mismatch".into());
            }
            let row = rows.first().ok_or("missing PDE")?;
            let k = number(&row["coefficients"]["k"])?;
            let rhs = number(&row["coefficients"]["f"])?;
            let u = |x: f64| x * (1. - x);
            for i in 1..32 {
                let x = number(&nodes[i])?;
                let l = number(&nodes[i - 1])?;
                let r = number(&nodes[i + 1])?;
                close(r - x, 1. / 32., 0.)?;
                close(x - l, 1. / 32., 0.)?;
                close(-k * (u(l) - 2. * u(x) + u(r)) / (r - x).powi(2), rhs, 1e-12)?;
            }
            details.push(json!({"comparison":"Manufactured solution x(1-x); discrete Poisson residual over all 31 interior nodes and both boundary values"}));
        }
        "maths/ode_initial_value" => {
            let trajectories: Vec<Value> =
                sciforge_hub::api::document::from_reader(fs::File::open(dir.join("trajectories.json"))?)?;
            if rows.len() != 10 || rows.len() != trajectories.len() {
                return Err("ODE rate coverage".into());
            }
            let mut schemas = crate::schema::Schemas::new()?;
            let series_schema = schemas.validator("run_time_series")?;
            let mut maximum = 0f64;
            for (row, trace) in rows.iter().zip(trajectories) {
                let k = number(&row["parameters"]["k"])?;
                close(number(&trace["rate_per_s"])?, k, 0.)?;
                series_schema.validate(&trace["trajectory"]).map_err(|e| e.to_string())?;
                let t = trace["trajectory"]["times"].as_array().ok_or("times")?;
                let xs = trace["trajectory"]["values"].as_array().ok_or("states")?;
                if t.len() != 321 || xs.len() != 321 {
                    return Err("ODE trajectory truncated".into());
                }
                for (i, (t, x)) in t.iter().zip(xs).enumerate() {
                    let t = number(t)?;
                    close(t, i as f64 / 32., 0.)?;
                    maximum = maximum.max((number(x)? - (-k * t).exp()).abs());
                }
            }
            close(maximum, 0., 4e-9)?;
            details.push(json!({"comparison":"SciForge RK4 against exact exponential solution","samples":3210,"maximum_absolute_error":maximum,"absolute_tolerance":4e-9}));
        }
        "physics/equation_of_state" => {
            let table: Value = sciforge_hub::api::document::from_reader(fs::File::open(dir.join("table.json"))?)?;
            let r = table["rows"].as_array().ok_or("EOS table rows")?;
            if table["columns"] != json!(["T", "V", "p"])
                || table["units"] != json!(["K", "m3", "Pa"])
                || r.len() != 210
            {
                return Err("EOS grid or units mismatch".into());
            }
            for (i, point) in r.iter().enumerate() {
                let t = number(&point[0])?;
                let v = number(&point[1])?;
                let p = number(&point[2])?;
                close(t, (250 + 5 * (i / 10)) as f64, 0.)?;
                close(v, (i % 10 + 1) as f64 / 1000., 1e-15)?;
                close(p * v / t, 8.3144598, 4.8e-6)?;
            }
            details.push(json!({"reference":"Boost.Units CODATA 2014 molar gas constant","comparison":"All pV/T ratios for one mole, temperatures, volumes and units","points":210,"absolute_tolerance_J_mol_K":4.8e-6}));
        }
        "maths/dense_tensor" | "maths/sparse_tensor" | "maths/eigenproblem" => {
            let (name, data) = match profile {
                "maths/eigenproblem" => (
                    "matrix.json",
                    sciforge_hub::api::document::from_reader(fs::File::open(dir.join("matrix.json"))?)?,
                ),
                "maths/sparse_tensor" => (
                    "matrix.json",
                    rows.first().ok_or("missing tensor")?["tensor"].clone(),
                ),
                _ => (
                    "rhs.json",
                    rows.first().ok_or("missing tensor")?["tensor"].clone(),
                ),
            };
            if rows.len() != 1 || data != fixture(name)? {
                return Err("tensor differs from documented manufactured operator or RHS".into());
            }
            details.push(json!({"reference":format!("crates/lib/tests/data/dataset_cases/{name}"),"comparison":"all coefficients, indexing and shape of manufactured problem; internal reference"}));
        }
        "geology/earth_velocity_model" => {
            let bytes = include_bytes!("../../sciforge/crates/lib/src/geology/iasp91.tvel");
            let sources: Value = sciforge_hub::api::document::from_str(include_str!("reference_inputs/upstream.json"))?;
            if hash(bytes) != sources["iasp"]["sha256"] {
                return Err("IASP91 source digest mismatch".into());
            }
            let lines = std::str::from_utf8(bytes)?
                .lines()
                .skip(2)
                .filter(|l| !l.trim().is_empty())
                .collect::<Vec<_>>();
            if lines.len() != rows.len() {
                return Err("IASP91 row count mismatch".into());
            }
            for (i, (l, r)) in lines.iter().zip(rows).enumerate() {
                let n = l
                    .split_whitespace()
                    .map(str::parse::<f64>)
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                let [d, p, s, rho] = n[..] else {
                    return Err("invalid reference table".into());
                };
                for (value, expected) in [
                    (&r["depth_km"], d),
                    (&r["vp_km_s"], p),
                    (&r["vs_km_s"], s),
                    (&r["density"]["value"], rho),
                ] {
                    close(number(value)?, expected, 1e-12)?;
                }
                let side = if i > 0 && rows[i - 1]["depth_km"] == r["depth_km"] {
                    "below"
                } else if rows
                    .get(i + 1)
                    .is_some_and(|next| next["depth_km"] == r["depth_km"])
                {
                    "above"
                } else {
                    "interior"
                };
                if r["interface_side"] != side {
                    return Err("interface mismatch".into());
                }
            }
            details.push(json!({"reference":sources["iasp"],"comparison":"all depths, P/S velocities, densities and interface sides","rows":rows.len()}));
        }
        "meteorology/vertical_sounding" | "meteorology/wind_profile" => {
            let source = include_bytes!("../../sciforge/crates/lib/tests/data/dataset_cases/oun.txt");
            let manifest = fixture("sounding_manifest.json")?;
            if hash(source) != manifest["resources"][0]["integrity"]["sha256"] {
                return Err("sounding source digest mismatch".into());
            }
            let mut n = 0;
            let (mut p, mut z, mut t, mut td) = (vec![], vec![], vec![], vec![]);
            for l in std::str::from_utf8(source)?.lines().skip(6) {
                let columns = l
                    .as_bytes()
                    .chunks(7)
                    .map(|c| std::str::from_utf8(c).ok()?.trim().parse::<f64>().ok())
                    .collect::<Vec<_>>();
                let col = |i: usize| columns.get(i).copied().flatten();
                if profile.ends_with("vertical_sounding") {
                    let (Some(pr), Some(height), Some(temp), Some(dew)) =
                        (col(0), col(1), col(2), col(3))
                    else {
                        continue;
                    };
                    let r = rows.get(n).ok_or("missing sounding level")?;
                    for (field, val) in [
                        ("pressure_pa", 100. * pr),
                        ("height_m", height),
                        ("temperature_k", 273.15 + temp),
                        ("dewpoint_k", dew + 273.15),
                    ] {
                        close(number(&r[field])?, val, 1e-9)?;
                    }
                    p.push(number(&r["pressure_pa"])?);
                    z.push(number(&r["height_m"])?);
                    t.push(number(&r["temperature_k"])?);
                    td.push(number(&r["dewpoint_k"])?);
                } else {
                    let (Some(height), Some(dir), Some(kn)) = (col(1), col(6), col(7)) else {
                        continue;
                    };
                    let r = rows.get(n).ok_or("missing wind level")?;
                    let u = number(&r["wind"]["components"][0])?;
                    let v = number(&r["wind"]["components"][1])?;
                    close(number(&r["level"]["value"])?, height, 1e-9)?;
                    close(u.hypot(v) * 3600. / 1852., kn, 1e-9)?;
                    if kn > 0. {
                        close(
                            ((-u).atan2(-v).to_degrees() - dir + 180.).rem_euclid(360.) - 180.,
                            0.,
                            1e-8,
                        )?;
                    }
                }
                n += 1;
            }
            if n != rows.len() {
                return Err("unexpected sounding data".into());
            }
            details.push(json!({"reference":manifest["sources"],"rows":n,"comparison":"all eligible levels against fixed-width source"}));
            if !p.is_empty() {
                use sciforge_hub::prelude::{DomainType, Experiment,  ParameterValue, RunOutput};
                let energy = Experiment::new(DomainType::Meteorology,"sounding_energy")
                    .param("pressure",ParameterValue::Vector(p.clone())).param("height",ParameterValue::Vector(z))
                    .param("environment_k",ParameterValue::Vector(t.clone())).param("dewpoint_k",ParameterValue::Scalar(td[0]));
                let RunOutput::Pair(cape,cin) = crate::generate::execute(&mut std::io::sink(), &energy)? else {return Err("expected CAPE and CIN".into());};
                close(cape, 3098.671599, 0.01)?;
                close(cin, -3289.791979, 0.01)?;
                let parcel = Experiment::new(DomainType::Meteorology,"parcel_profile")
                    .param("pressure",ParameterValue::Vector(p.clone())).param("temperature",ParameterValue::Scalar(t[0]))
                    .param("dewpoint",ParameterValue::Scalar(td[0]));
                let RunOutput::Vector(ascent) = crate::generate::execute(&mut std::io::sink(), &parcel)? else {return Err("expected parcel profile".into());};
                if ascent.len()!=p.len() {return Err("incomplete parcel profile".into());}
                for (level, expected) in [
                    (92500., 292.958860),
                    (50000., 268.986672),
                    (10000., 179.190447),
                ] {
                    let i = p
                        .iter()
                        .position(|pressure| *pressure == level)
                        .ok_or("missing moist-ascent control level")?;
                    close(ascent[i], expected, 1e-4)?;
                    details.push(json!({"reference":"crates/lib/tests/dataset_cases.rs","pressure_pa":level,"parcel_temperature_K":ascent[i],"expected_K":expected,"absolute_tolerance_K":1e-4}));
                }
                details.push(json!({"reference":"crates/lib/tests/dataset_cases.rs","cape_J_kg":cape,"cin_J_kg":cin,"absolute_tolerance_J_kg":0.01}));
            }
        }
        "geology/seismic_waveform" => {
            let bytes =
                &include_bytes!("../../sciforge/crates/lib/tests/data/reference-steim2.mseed2")[..];
            if hash(bytes) != "4ad1e5cb3ed9e5e398c8610dc26b52f202d895e8b2d14d7e8503ed026b0e2ed7" {
                return Err("reference v2 digest".into());
            }
            use sciforge_hub::prelude::{DomainType,Experiment,ParameterValue,RunOutput};
            let experiment = Experiment::new(DomainType::Geology,"miniseed_v2_samples")
                .param("bytes",ParameterValue::IntVector(bytes.iter().copied().map(usize::from).collect()));
            let RunOutput::Matrix(records) = crate::generate::execute(&mut std::io::sink(), &experiment)? else {return Err("expected miniSEED v2 records".into());};
            let ref_samples = records.into_iter().flatten().collect::<Vec<_>>();
            let mut n = 0;
            for row in rows {
                for x in row["samples"].as_array().ok_or("missing trace")? {
                    close(number(x)?, *ref_samples.get(n).ok_or("extra sample")?, 0.)?;
                    n += 1;
                }
            }
            if n != 499 || ref_samples.len() != n || ref_samples.last() != Some(&-556206270.) {
                return Err("EarthScope reference signal mismatch".into());
            }
            details.push(json!({"reference":"EarthScope/libmseed f72fc18cd40681fd0428a3497da84dd08ebaf822; tools/miniseed_audit.rs","comparison":"all 499 miniSEED 3 samples against miniSEED 2 reference records"}));
        }
        "maths/linear_system" => {
            let doc = |f: &str| -> Result<Value> {
                Ok(sciforge_hub::api::document::from_reader(fs::File::open(dir.join(f))?)?)
            };
            let a = doc("matrix.json")?;
            let x = doc("solution.json")?;
            let rhs = doc("rhs.json")?;
            let mut ax = [0.; 3];
            for (idx, v) in a["coordinates"]
                .as_array()
                .ok_or("coordinates")?
                .iter()
                .zip(a["values"].as_array().ok_or("coefficients")?)
            {
                let i = idx[0]
                    .as_u64()
                    .ok_or("row")?
                    .checked_sub(1)
                    .ok_or("row base")? as usize;
                let j = idx[1]
                    .as_u64()
                    .ok_or("column")?
                    .checked_sub(1)
                    .ok_or("column base")? as usize;
                *ax.get_mut(i).ok_or("row bounds")? += number(v)? * number(&x["values"][j])?;
            }
            for (i, expected) in [2., 4., 7.].into_iter().enumerate() {
                close(number(&x["values"][i])?, (i + 1) as f64, 1e-12)?;
                close(number(&rhs["values"][i])?, expected, 1e-12)?;
                close(ax[i], expected, 1e-12)?;
            }
            details.push(json!({"reference":"crates/lib/tests/data/dataset_cases/README.md","comparison":"A*x = (2,4,7), x = (1,2,3)","absolute_tolerance":1e-12}));
        }
        "biology/biomechanics_force_plate" | "biology/biomechanics_kinematics" => {
            if rows.len() != 3 {
                return Err("incomplete biomechanics trial".into());
            }
            for (i, r) in rows.iter().enumerate() {
                close(
                    r["instant"]["epoch"].as_str().ok_or("epoch")?.parse()?,
                    i as f64,
                    1e-12,
                )?;
                if profile.ends_with("kinematics") {
                    close(
                        number(&r["position"]["components"][0])?,
                        0.5 * (i * i) as f64,
                        1e-12,
                    )?;
                } else {
                    close(number(&r["force"]["components"][0])?, 2., 1e-12)?;
                    close(number(&r["force"]["components"][2])?, 2. * 9.80665, 1e-12)?;
                }
            }
            details.push(json!({"reference":"crates/lib/tests/data/dataset_cases/README.md","comparison":"2 kg horizontal impulse analytical trial","rows":3}));
        }
        _ => {}
    }
    diagnose_comparisons(profile, &mut details)?;
    Ok(json!(details))
}
/// Match each observed discrepancy to a passing control from the same source
/// and operation. Prefer the same segment, or the nearest wavelength.
fn diagnose_comparisons(profile: &str, rows: &mut [Value]) -> Result<()> {
    for index in 0..rows.len() {
        if let (Some(delta),Some(tolerance))=(rows[index]["difference"].as_f64(),rows[index]["absolute_tolerance"].as_f64())
            && delta.abs()>tolerance && rows[index]["status"].as_str().is_none() {
            rows[index]["status"]=json!("outside tolerance");
        }
        let row = &rows[index];
        if !row["status"].as_str().is_some_and(|s| s.starts_with("outside tolerance")) {
            continue;
        }
        let (classification, conclusion, evidence) = match profile {
            "biology/anthropometric_segments" if row["central_radius"].as_f64().is_some() => (
                "inconsistent_tabulated_parameters",
                "The tabulated endpoint radius and the reconstruction disagree beyond the combined rounding bound. The historical cause is unknown.",
                json!({"central_radius_implied_by_endpoint":(number(&row["published"])?.powi(2)-number(&row["axis_distance"])?.powi(2)).sqrt(),
                    "independent_reconstruction":row["independent_result"]})),
            "chemistry/crystal_structure" if row["cell_edge_implied_by_peak_angstrom"].as_f64().is_some() => (
                "measured_peak_vs_reference_cell",
                "The measured reflection implies a different cell edge from the reference cell. The NBS table independently reports the cell edge inferred from this reflection.",
                json!({"reference_cell_angstrom":row["published_cell_edge_angstrom"],"inferred_cell_angstrom":row["cell_edge_implied_by_peak_angstrom"],
                    "nbs_111_inferred_cell_angstrom":5.643,"source":"https://nvlpubs.nist.gov/nistpubs/Legacy/circ/nbscircular539v2.pdf"})),
            "chemistry/spectrum" if row["wavelength_nm"] == 300. && row["input_10_mm"] == 0.292 && row["published"] == 0.05 => (
                "unresolved_catalogue_model_difference",
                "The thickness law reproduces the run output. The two-decimal datasheet is compatible at its printed precision; the cause of the three-decimal discrepancy is unknown.",
                json!({"independent_thickness_prediction":number(&row["input_10_mm"])?.powf(2.5),
                    "prediction_rounded_to_hundredths":(number(&row["calculated"])?*100.).round()/100.,
                    "published_at_two_decimals":0.05,"source":"https://media.schott.com/api/public/content/41e799d0bf874807a0bb8e702fbb75b5?v=54856406"})),
            _ => ("undetermined","The available controls do not establish the origin of this difference.",Value::Null),
        };
        let control = rows.iter().filter(|other| {
            row["reference"] != Value::Null && other["reference"] == row["reference"] && other["unit"] == row["unit"] &&
            (other["comparison"] == row["comparison"] || (profile=="chemistry/crystal_structure" &&
                [other,row].iter().all(|v|v["comparison"].as_str().is_some_and(|s|s.starts_with("Synthetic halite, indexed "))))) &&
            other["difference"].as_f64().zip(other["absolute_tolerance"].as_f64())
                .is_some_and(|(delta, tolerance)| delta.abs() <= tolerance)
        }).min_by_key(|other| {
            let spectral_distance = other["wavelength_nm"].as_f64().zip(row["wavelength_nm"].as_f64())
                .map_or(0., |(a,b)| (a-b).abs());
            (other["segment"] != row["segment"], spectral_distance.to_bits())
        });
        let diagnosis=json!({"classification":classification,"conclusion":conclusion,"evidence":evidence,
            "origin":match classification {"inconsistent_tabulated_parameters"=>"source",_=>"undetermined"},"passing_example":control.cloned(),"counterexample_difference":row["difference"]});
        rows[index]["diagnosis"]=diagnosis;
    }
    Ok(())
}
/// CODATA 2014 values documented by Boost.Units, physico-chemical_constants.hpp.
/// The tolerances cover differences from post-2019 SI constants; these checks
/// exercise theoretical curves, not experimental material properties.
pub fn numeric(profile: &str, row: &Value) -> Result<Option<&'static str>> {
    const R: f64 = 8.3144598;
    const SIGMA: f64 = 5.670367e-8;
    let qty = |k: &str| number(&row[k]["value"]);
    let codata = "Boost.Units CODATA 2014, si/codata/physico-chemical_constants.hpp; theoretical comparison (relative tolerance 3e-5)";
    let (actual, expected) = match profile {
        "astronomy/observatory" => {
            let pos = &row["position"]["components"];
            close(
                number(&pos[0])?.hypot(number(&pos[1])?),
                6371008.77141506,
                1e-6,
            )?;
            close(number(&pos[2])?, 0., 0.)?;
            return Ok(Some(
                "EPSG:7030 arithmetic mean of WGS 84 semiaxes; radial coordinate only, virtual sites",
            ));
        }
        "physics/elasticity_tensor" => {
            let c = row["tensor"]["data"].as_array().or_else(|| row["tensor"]["values"].as_array())
                .ok_or("stiffness coefficients")?;
            if c.len() != 36 {
                return Err("stiffness tensor size".into());
            }
            if row["material"] == "MTEX An0 Albite 2016 Voigt average" {
                if row["unit"]["symbol"] != "Pa" || row["tensor"]["shape"] != json!([6,6]) {
                    return Err("unexpected MTEX tensor units or shape".into());
                }
                for (index, value) in c.iter().enumerate() {
                    let (i, j) = (index / 6, index % 6);
                    let published = match (i < 3 && j < 3, i == j) {
                        (true, true) => 118.33,
                        (true, false) => 35.47,
                        (false, true) => 41.43,
                        (false, false) => 0.,
                    };
                    // Half the final displayed digit plus propagated rounding of K and G.
                    close(number(value)? / 1e9, published, 0.00512)?;
                }
                return Ok(Some("MTEX Developers, Isotropic Theory, C_from_KG: all 36 coefficients in GPa; https://mtex-toolbox.github.io/IsotropicTheory.html"));
            }
            for (i, val) in c.iter().enumerate() {
                let (a, b) = (i / 6, i % 6);
                let expected = if a < 3 && b < 3 {
                    40e9 + if a == b { 80e9 } else { 0. }
                } else if a == b {
                    40e9
                } else {
                    0.
                };
                close(number(val)?, expected, 1e-4)?;
            }
            return Ok(Some(
                "Isotropic Hooke constitutive relation in engineering-shear Voigt notation; all 36 coefficients",
            ));
        }
        "physics/electromagnetic_field" => {
            let x = number(&row["position"]["components"][0])?;
            let f = &row["real_field"]["components"];
            close(number(&f[0])?, 0., 0.)?;
            close(number(&f[2])?, 0., 0.)?;
            close(
                number(&f[1])?,
                (std::f64::consts::FRAC_PI_2 + std::f64::consts::TAU * x).sin(),
                1e-12,
            )?;
            return Ok(Some(
                "Transverse harmonic vacuum wave, wavelength 1 m, time zero; three components",
            ));
        }
        "biology/phenology_event" => {
            let chamber = row["site"]
                .as_str()
                .and_then(|x| x.split_whitespace().nth(2))
                .ok_or("chamber temperature")?
                .parse::<f64>()?;
            let date = chrono::NaiveDate::parse_from_str(
                row["observed_from"].as_str().ok_or("event date")?,
                "%Y-%m-%d",
            )?;
            let start = chrono::NaiveDate::from_ymd_opt(2020, 3, 31).ok_or("calendar")?;
            let d = (date - start).num_days() as f64;
            if (d - 1.) * (chamber - 5.) >= 100.
                || d * (chamber - 5.) < 100.
                || row["observed_from"] != row["observed_until"]
            {
                return Err("thermal threshold day mismatch".into());
            }
            return Ok(Some(
                "First whole model day crossing 100 K days, checked on both sides of threshold",
            ));
        }
        "geology/glacier_mass_balance" => {
            let i = row["glacier"]
                .as_str()
                .and_then(|s| s.split_whitespace().last())
                .ok_or("ablation case")?
                .parse::<u32>()?;
            close(qty("balance")? + i as f64 / 10., 1., 1e-12)?;
            return Ok(Some(
                "Conservation of prescribed water equivalent: balance plus ablation equals accumulation",
            ));
        }
        "geology/rock_composition" => {
            if row["analyte"] != "SiO2" || row["lithology"] != "monomineralic quartz"
                || row["content"]["unit"]["symbol"] != "1" {
                return Err("pure quartz oxide basis mismatch".into());
            }
            close(qty("content")?, 1., 0.)?;
            return Ok(Some("PubChem Quartz SID 481107913: SiO2 formula; ideal anhydrous endmember only"));
        }
        "astronomy/body_properties" if row["body"] != "Earth" => {
            use sciforge_hub::domain::{astronomy::{celestial::moon_data, planetary::planet_data}, common::constants::{SOLAR_MASS,SOLAR_RADIUS,SUN_ROTATION_PERIOD}};
            let name = row["body"].as_str().ok_or("missing body name")?;
            let (mass,radius,period) = if name=="Sun" {(SOLAR_MASS,SOLAR_RADIUS,Some(SUN_ROTATION_PERIOD))}
            else if let Some(p)=planet_data(name) {(p.mass,p.radius,Some(p.sidereal_day))}
            else if let Some(m)=moon_data(name) {(m.mass,m.radius,None)}
            else {return Err(format!("unknown SciForge body: {name}").into());};
            close(qty("mass")?,mass,mass*1e-14)?;
            close(qty("radius")?,radius,radius*1e-14)?;
            if let Some(t)=period { close(qty("rotation_period")?,t,t*1e-14)?; }
            return Ok(Some("Serialized properties checked against named SciForge body"));
        }
        "astronomy/body_properties" => {
            close(qty("mass")?, 5.97217e24, 0.00028e24)?;
            // The local rotation period is tabulated to a tenth of a second.
            close(qty("rotation_period")?, 0.99726968 * 86400., 0.05)?;
            close(qty("radius")?, 6371008.77141506, 1e-6)?;
            return Ok(Some(
                "EPSG:7030 WGS 84 arithmetic mean radius; JPL Planetary Physical Parameters, Earth mass and sidereal rotation period",
            ));
        }
        "astronomy/redshift_distance" => {
            let z = number(&row["redshift"])?;
            if row["object"].as_str() == Some(&format!("flat-reference-z-{z}")) {
                let table = [(0.1, 477.522094), (1., 6802.525835), (3., 26024.248901), (6., 58968.586804)];
                let (_, published) = table.into_iter().find(|(input, _)| *input == z)
                    .ok_or("unknown reference redshift")?;
                close(qty("distance")?, published, 0.0000005)?;
                return Ok(Some("Starlight Tools v2 Astropy FLRW numerical verification, zero radiation: https://starlighttools.org/science/cosmotools-modern"));
            }
            let rapidity = z.ln_1p();
            close(
                qty("distance")?,
                299792.458 / 70. * (1. + z) * rapidity.sinh(),
                1e-9,
            )?;
            return Ok(Some(
                "Analytic empty-universe distance from the hyperbolic comoving coordinate",
            ));
        }
        "astronomy/filter_response" | "chemistry/spectrum" => {
            let (centre, sigma, response) = if profile.starts_with("astronomy") {
                (550., 25., number(&row["response"])?)
            } else {
                (500., 10., qty("signal")?)
            };
            close(
                -2. * response.ln(),
                ((qty("coordinate")? - centre) / sigma).powi(2),
                1e-10,
            )?;
            return Ok(Some(
                "Inverse Gaussian response in the specified noise-free passband; analytical only",
            ));
        }
        "physics/optical_material" => {
            close(number(&row["refractive_index"])?, 1., 0.)?;
            close(number(&row["extinction_coefficient"])?, 0., 0.)?;
            return Ok(Some(
                "Definition of propagation in vacuum; excludes silicon material data",
            ));
        }
        "biology/movement_track" => {
            let v = &row["position"]["components"];
            close(number(&v[0])?.hypot(number(&v[1])?), 10., 1e-12)?;
            close(number(&v[2])?, 0., 0.)?;
            return Ok(Some(
                "Circular-track radial invariant in metres; model geometry only",
            ));
        }
        "biology/anthropometric_segments" => {
            let m = qty("mass")?;
            let l = qty("length")?;
            let t = &row["inertia_tensor"]["values"];
            for i in 0..9 {
                close(
                    number(&t[i])?,
                    if i == 4 || i == 8 {
                        m * l * l / 12.
                    } else {
                        0.
                    },
                    1e-12,
                )?;
            }
            close(
                number(&row["centre_of_mass"]["components"][0])?,
                l / 2.,
                1e-12,
            )?;
            return Ok(Some(
                "Analytical uniform slender rod: all nine central inertia components and longitudinal centre of mass",
            ));
        }
        "geology/ground_displacement" if row["station"] == "Ridgecrest RC1" => {
            if row["instant"]["epoch"] != "2020" || row["reference_epoch"]["epoch"] != "2010"
                || row["frame"]["axes"] != json!(["east","north","up"])
                || row["displacement"]["unit"]["symbol"] != "m" {
                return Err("HTDP coordinate frame, unit or epoch mismatch".into());
            }
            // Two displacements printed to 1 mm and rates printed to 0.01 mm/year.
            for (i, expected) in [-2.146,3.275,-0.369].into_iter().enumerate() {
                close(number(&row["displacement"]["components"][i])?,expected,0.00105)?;
            }
            return Ok(Some("NOAA HTDP 3.6.0 exercises 1-2: decade ENU displacement reconstructed from earthquake interval and secular rates; https://geodesy.noaa.gov/TOOLS/Htdp/HTDP-user-guide.pdf"));
        }
        "geology/ground_displacement" | "meteorology/storm_track" => {
            let t = row["instant"]["epoch"]
                .as_str()
                .ok_or("model epoch")?
                .parse::<f64>()?;
            let (v, rate) = if profile.starts_with("geology") {
                (&row["displacement"], 0.02)
            } else {
                (&row["centre"], 36000.)
            };
            for (i, expected) in [rate * t, 0., 0.].into_iter().enumerate() {
                close(number(&v["components"][i])?, expected, 1e-10)?;
            }
            return Ok(Some(
                "Integrated prescribed constant velocity; all three Cartesian components",
            ));
        }
        "meteorology/ocean_profile" => {
            close(
                -150. * ((qty("temperature")? - 277.15) / 18.).ln(),
                qty("depth")?,
                1e-8,
            )?;
            close(qty("salinity")?, 35., 0.)?;
            return Ok(Some(
                "Inverse depth of exponential thermocline and prescribed PSS-78 salinity; analytical only",
            ));
        }
        "geology/phase_pick" => {
            if row["event_id"] == "IASP91-33km" {
                let seconds = match row["station"].as_str() {
                    Some("delta-30deg") => 365.5, Some("delta-40deg") => 451.4,
                    Some("delta-50deg") => 530.9, Some("delta-60deg") => 603.2,
                    Some("delta-70deg") => 668.3, Some("delta-80deg") => 726.,
                    Some("delta-90deg") => 776.1, _ => return Err("unknown USGS distance".into()),
                };
                if row["phase"] != "P" || row["arrival"]["scale"] != "elapsed seconds" {
                    return Err("USGS reference requires elapsed P arrival time".into());
                }
                close(row["arrival"]["epoch"].as_str().ok_or("missing arrival")?.parse()?, seconds, 0.05)?;
                return Ok(Some("USGS Earthquake Travel Times, ARTIM first P at 33 km depth, 30 to 90 degrees in 10-degree steps; https://www.usgs.gov/programs/earthquake-hazards/earthquake-travel-times"));
            }
            let speed = match row["phase"].as_str() {
                Some("P") => 6.,
                Some("S") => 3.5,
                _ => return Err("unknown phase".into()),
            };
            close(
                row["arrival"]["epoch"]
                    .as_str()
                    .ok_or("missing arrival")?
                    .parse::<f64>()?
                    * speed,
                6.,
                1e-12,
            )?;
            return Ok(Some(
                "Homogeneous vertical-ray path length reconstructed from P/S arrival and velocity (km)",
            ));
        }
        "chemistry/solution_composition" if row["solution"]=="OpenStax sucrose beverage" => {
            if row["solute"]!="sucrose" || row["concentration"]["unit"]["symbol"]!="mol/L" {return Err("sucrose reference identity or unit mismatch".into());}
            close(qty("concentration")?,0.375,0.0005)?;
            return Ok(Some("OpenStax Chemistry 3.3: 0.133 mol sucrose in 355 mL, published 0.375 M"));
        }
        "chemistry/solution_composition" => {
            let mmol = row["solution"]
                .as_str()
                .and_then(|x| x.strip_prefix("NaCl-"))
                .and_then(|x| x.strip_suffix("mM"))
                .ok_or("solution standard")?
                .parse::<f64>()?;
            close(qty("concentration")? * 1000., mmol, 1e-12)?;
            return Ok(Some(
                "SI conversion of prepared model concentrations from mmol/L to mol/L",
            ));
        }
        "maths/discrete_signal" => {
            let a = row["real"].as_array().ok_or("samples")?;
            if a.len() != 256 {
                return Err("unexpected signal length".into());
            }
            let mut sum = 0.;
            let mut energy = 0.;
            for x in a {
                let x = number(x)?;
                sum += x;
                energy += x * x;
            }
            close(sum, 0., 1e-10)?;
            close(energy, 128., 1e-10)?;
            return Ok(Some(
                "Orthogonality of integer-bin sinusoids; zero DC and 128 units of energy per 256-sample signal",
            ));
        }
        "chemistry/equilibrium_constant" => (
            number(&row["value"])?,
            (5000. / (R * qty("temperature")?)).exp(),
        ),
        "chemistry/heat_capacity_curve" => (qty("heat_capacity")?, 2.5 * R),
        "chemistry/thermochemical_property" => {
            (qty("value")?, 2.5 * R * (qty("temperature")? - 298.15))
        }
        "chemistry/electrode_potential" => {
            let ph = row["conditions"]
                .as_str()
                .and_then(|s| s.split_whitespace().nth(1))
                .ok_or("missing pH")?
                .trim_end_matches(';')
                .parse::<f64>()?;
            (
                qty("potential")?,
                -std::f64::consts::LN_10 * R * qty("temperature")? * ph / 96485.33289,
            )
        }
        "physics/acoustic_measurement" => (
            qty("sound_speed")?,
            (1.4 * R * qty("temperature")? / 0.02897).sqrt(),
        ),
        "physics/material_property" => (
            qty("value")?,
            qty("pressure")? * 0.02897 / (R * qty("temperature")?),
        ),
        "physics/thermodynamic_path" => {
            let volume = number(&row["state_variables"]["volume"]["value"])?;
            let expected = R * 300. * (volume / 0.01).ln();
            close(qty("heat")?, expected, expected.abs() * 3e-5 + 1e-12)?;
            (qty("work")?, expected)
        }
        "physics/transport_coefficients" => (
            qty("value")?,
            1.38064852e-23 * qty("temperature")? / (6. * std::f64::consts::PI * 0.001 * 1e-6),
        ),
        "astronomy/spectrum" => {
            let l = qty("coordinate")? * 1e-9;
            (
                qty("flux")?,
                3.741771790e-16 / (l.powi(5) * (1.43877736e-2 / (l * 5772.)).exp_m1()),
            )
        }
        "astronomy/stellar_evolution_track" => {
            let r = (2. - qty("age")? / 1e6) * 6.957e8;
            (
                qty("luminosity")?,
                4. * std::f64::consts::PI * r * r * SIGMA * qty("temperature")?.powi(4),
            )
        }
        "meteorology/radiation_flux" => {
            let t = row["surface_orientation"]
                .as_str()
                .and_then(|s| s.split_whitespace().rev().nth(1))
                .ok_or("missing T")?
                .parse::<f64>()?;
            (number(&row["flux_w_m2"])?, SIGMA * t.powi(4))
        }
        "physics/mechanical_test" => {
            close(qty("force")? / 1e-6, 200e9 * qty("displacement")?, 1.)?;
            return Ok(Some(
                "tests/physics/solid_mechanics.rs; uniaxial Hooke law (stress tolerance 1 Pa)",
            ));
        }
        "chemistry/phase_equilibrium" => {
            let a = number(&row["component_fractions"]["A"])?;
            let b = number(&row["component_fractions"]["B"])?;
            close(a + b, 1., 1e-12)?;
            let p = match row["phase"].as_str() {
                Some("liquid") => 10000. * a + 20000. * b,
                Some("vapor") => 1. / (a / 10000. + b / 20000.),
                _ => return Err("invalid phase".into()),
            };
            close(qty("pressure")?, p, 1e-8)?;
            return Ok(Some(
                "tests/chemistry/solutions.rs; Raoult bubble- and dew-pressure identities, tolerance 1e-8 Pa",
            ));
        }
        "geology/discharge_series" => {
            let t = row["instant"]["epoch"]
                .as_str()
                .ok_or("missing hydrograph time")?
                .parse::<f64>()?;
            let h = 1. + (-((t - 24.) / 8.).powi(2)).exp();
            let area = 4. * h;
            let perimeter = 4. + 2. * h;
            let expected = area.powf(5. / 3.) / perimeter.powf(2. / 3.) * 0.001f64.sqrt() / 0.03;
            close(number(&row["discharge_m3_s"])?, expected, 1e-10)?;
            return Ok(Some(
                "tests/geology/hydrology.rs; Manning uniform flow in a rectangular section (m3/s)",
            ));
        }
        "meteorology/radar_volume" => {
            let dbz = qty("value")?;
            let reconstructed = (10f64.powf(dbz / 10.) / 200.).powf(1. / 1.6);
            close(
                reconstructed,
                10. * (-qty("range_gate")? / 20.).exp(),
                1e-10,
            )?;
            return Ok(Some(
                "tests/meteorology/precipitation.rs; inverse Marshall-Palmer conversion, model rain rate (mm/h)",
            ));
        }
        "astronomy/rotation_curve" => {
            close(qty("velocity")?.powi(2) * qty("radius")?, 430091., 1e-8)?;
            return Ok(Some(
                "tests/astronomy/orbits.rs; point-mass circular orbit identity v^2 r=GM",
            ));
        }
        "astronomy/light_curve" => {
            let t = row["instant"]["epoch"]
                .as_str()
                .ok_or("transit time")?
                .parse::<f64>()?;
            let d = t.abs() / 100.;
            let r = 0.1;
            let area = if d >= 1. + r {
                0.
            } else if d <= 1. - r {
                std::f64::consts::PI * r * r
            } else {
                let a = ((d * d + 1. - r * r) / (2. * d)).clamp(-1., 1.).acos();
                let b = ((d * d + r * r - 1.) / (2. * d * r)).clamp(-1., 1.).acos();
                a + r * r * b
                    - 0.5 * ((1. + r - d) * (d + 1. - r) * (d - 1. + r) * (d + 1. + r)).sqrt()
            };
            close(qty("measurement")?, 1. - area / std::f64::consts::PI, 2e-8)?;
            return Ok(Some(
                "Closed-form circle overlap; independent analytical reference for uniform disks, flux tolerance 2e-8",
            ));
        }
        "astronomy/transit_event" => {
            close(qty("duration")?, 2. * 1.1 / 0.01, 1e-10)?;
            close(qty("depth")?, 0.1f64.powi(2), 1e-12)?;
            return Ok(Some(
                "Central transit geometry; first/fourth contact and squared radius ratio",
            ));
        }
        "biology/population_time_series" => {
            let t = row["instant"]["epoch"]
                .as_str()
                .ok_or("population time")?
                .parse::<f64>()?;
            close(
                (number(&row["abundance"]["value"])? / 100.).ln(),
                0.02 * t,
                1e-12,
            )?;
            return Ok(Some(
                "Logarithmic solution of continuous exponential growth, fixed r=0.02 per day; model check",
            ));
        }
        "physics/quantum_spectrum" => {
            let n = number(&row["quantum_numbers"]["n"])?;
            let energy =
                -(6.62606896e-34 * 299792458. * 10973731.568527 / 1.602176487e-19) / n.powi(2);
            close(qty("energy")?, energy, energy.abs() * 1e-6)?;
            return Ok(Some(
                "Boost.Units CODATA universal, electromagnetic and atomic-nuclear constants; E_n=-h*c*R_infinity/(e*n^2), relative tolerance 1e-6",
            ));
        }
        "physics/electrical_component_curve" => {
            crate::diagnostic::oracle(profile,qty("current")? * 100., qty("voltage")?, 1e-12)?;
            return Ok(Some(
                "tests/physics/electromagnetism.rs; Ohm voltage/current consistency",
            ));
        }
        "chemistry/concentration_time_series" => {
            let half_lives = qty("time")? * 0.01 / std::f64::consts::LN_2;
            crate::diagnostic::oracle(profile,qty("concentration")?, 2f64.powf(-half_lives), 1e-12)?;
            return Ok(Some(
                "tests/chemistry/kinetics.rs; first-order half-life identity",
            ));
        }
        "chemistry/analytical_calibration" => {
            crate::diagnostic::oracle(profile,qty("signal")?, 1000. * qty("concentration")?, 1e-12)?;
            return Ok(Some(
                "tests/chemistry/analytical.rs; Beer-Lambert law, unit optical path",
            ));
        }
        "biology/enzyme_kinetics" => {
            let s = qty("substrate_concentration")?;
            crate::diagnostic::oracle(profile,qty("initial_rate")?, s / (1. + s), 1e-12)?;
            return Ok(Some(
                "tests/scientific_validation.rs; Michaelis-Menten formula normalized to Vmax=Km=1",
            ));
        }
        "geology/radiometric_measurement" => {
            let t = row["sample_id"]
                .as_str()
                .and_then(|s| s.strip_prefix("virtual-age-"))
                .and_then(|s| s.strip_suffix("yr"))
                .ok_or("model age")?
                .parse::<f64>()?;
            crate::diagnostic::oracle(profile,number(&row["value"])?, 2f64.powf(-t / 5730.), 1e-12)?;
            return Ok(Some(
                "tests/scientific_validation.rs; 5730-year half-life model",
            ));
        }
        _ => return crate::profile_checks::row(profile, row),
    };
    close(actual, expected, expected.abs() * 3e-5 + f64::MIN_POSITIVE)?;
    Ok(Some(codata))
}
