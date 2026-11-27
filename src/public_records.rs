//! Published observations distributed as separate catalogue entries from model outputs.
use crate::{
    Result,
    generate::{Batch, csv_bytes, hash},
};
use sciforge_hub::api::document::{self, Value, json};
use std::{fs, path::Path};
use sciforge_hub::prelude::{DomainType, Experiment, ParameterValue, RunOutput};

pub struct Collection {
    pub profile: String,
    pub directory: String,
    pub description: String,
    pub sources: Value,
    pub rows: Vec<Value>,
    replay_asset: Option<String>,
    input_weights: Value,
    assets: std::collections::BTreeMap<String, Value>,
}
pub fn collections() -> Result<Vec<Collection>> {
    let all: Vec<Value> = document::from_str(include_str!("../references/public-records.json"))?;
    let contract:Value=document::from_str(include_str!("../references/coverage.json"))?;
    let mut result = Vec::new();
    for spec in all {
        let field = |key: &str| spec[key].as_str().ok_or("missing public collection field");
        let profile = field("profile")?.to_owned();
        let directory = format!("{profile}/{}", field("slug")?);
        let filename=format!("{}-results.json",field("slug")?);
        let replay_asset=(contract[&profile]["public_comparison"]["replay_asset"].as_str()==Some(filename.as_str())).then_some(filename);
        result.push(Collection {
            replay_asset,
            profile,
            directory,
            description: field("description")?.into(),
            sources: json!([spec["source"]]),
            assets: spec["assets"].as_object().cloned().unwrap_or_default(),
            input_weights: spec["input_weights"].clone(),
            rows: spec["rows"].as_array().ok_or("public rows")?.clone(),
        });
    }
    Ok(result)
}
fn numbers(value: &Value) -> Result<Vec<f64>> {
    value
        .as_array()
        .ok_or("expected numeric array")?
        .iter()
        .map(|x| {
            x.as_f64()
                .ok_or_else(|| "invalid numeric array element".into())
        })
        .collect()
}
impl Collection {
    pub fn scope(&self) -> &'static str {
        match self.directory.as_str() {
            "geology/glacier_mass_balance/hellstugubreen-2023" => "Table 8-1 seasonal accounting checked for all 15 elevation bands and the whole glacier; the source derives summer balance from annual and winter balances.",
            "astronomy/body_properties/jpl-satellites" => {
                "Density recomputed from GM and mean radius. Charon disagrees with the JPL density column; independent LPSC result agrees. See charon-density-review.json."
            }
            "chemistry/heat_capacity_curve/janaf-helium" => {
                "Monatomic ideal gas heat capacity compared at every positive JANAF table temperature."
            }
            "meteorology/climate_normal/new-haven" => {
                "Two climatological means recomputed from the sixty annual observations."
            }
            "physics/material_property/pdas-standard-air" => {
                "Ideal-gas densities replayed at PDAS pressure and temperature, with rounding bounds."
            }
            "maths/linear_system/numpy-solve" => {
                "Linear system solved and compared with the published vector."
            }
            "maths/discrete_signal/numpy-impulse" => {
                "Discrete Fourier transform compared with the published complex coefficients."
            }
            "maths/weighted_graph/scipy-dijkstra" => {
                "Shortest path distances compared with the published distances."
            }
            "maths/ode_initial_value/harmonic-oscillator" => {
                "Numerical trajectory compared with the analytical oscillator solution."
            }
            "maths/interpolation_problem/numpy-interp" => {
                "Interpolant compared at five published query points."
            }
            "maths/quadrature_problem/scipy-cubic" => {
                "Tabulated rule and SciForge Simpson integral compared with the published definite integral."
            }
            "maths/eigenproblem/scipy-eigh" => {
                "Two smallest computed eigenvalues compared with published values."
            }
            "maths/pde_boundary_value/poisson-square" => {
                "Finite difference solution checked at the interior mesh node against the published analytical solution."
            }
            "maths/dense_tensor/hadamard" => {
                "All entries compared with the Sylvester construction."
            }
            "biology/biostatistical_cohort_summary/plant-growth" => {
                "Group means and sample standard deviations recomputed from the thirty observations."
            }
            "maths/optimization_problem/branin" => {
                "Numerically located each of the three reference minima from displaced starting points."
            }
            "maths/sparse_tensor/scipy-adjacency" => {
                "Reconstructed dense adjacency matrix compared elementwise with the published input."
            }
            "maths/manifold_coordinates/spherical" => {
                "All nine metric components compared with numerical derivatives of SciForge Cartesian coordinates at three points."
            }
            "maths/probability_distribution/uniform-die" => {
                "Support, masses and normalization compared with the analytical PMF."
            }
            "biology/physiological_series/beaver-1" | "biology/physiological_series/beaver-2" => {
                "Observed telemetry and sample times checked, including the documented missing sample; physiological predictions not evaluated."
            }
            "maths/statistical_sample/nist-numacc1" => {
                "Three NIST-certified exact results: mean, sample SD and lag-one autocorrelation."
            }
            _ => "Source transcription verified; no independent prediction checked.",
        }
    }
    pub fn observation_replay(&self, rows: &[Value]) -> Result<Option<Value>> {
        crate::observation_replay::run(&self.directory, rows, &self.assets)
    }
    pub fn file(&self) -> String {
        format!("{}/data.csv", self.directory)
    }
    pub fn write(&self, batch: &mut Batch) -> Result<()> {
        let bytes = csv_bytes(&self.rows)?;
        let digest = hash(&bytes);
        let id = self.directory.replace('/', "-");
        let dir = batch.root.join(&self.directory);
        fs::create_dir_all(&dir)?;
        fs::write(dir.join("data.csv"), &bytes)?;
        let resource = json!({"id":"data.csv","path":"data.csv","encoding":{"media_type":"text/csv"},"integrity":{"sha256":digest,"size":bytes.len()},"structures":[{"document":{"media_type":"text/csv","language":"und"}}],"profiles":[self.profile]});
        let mut resources = vec![resource];
        for (name, value) in &self.assets {
            if Path::new(name).file_name().and_then(|s| s.to_str()) != Some(name)
                || !name.ends_with(".json")
                || name == "manifest.json"
            {
                return Err(format!("invalid reference asset name: {name}").into());
            }
            let bytes = document::to_vec_pretty(value)?;
            fs::write(dir.join(name), &bytes)?;
            resources.push(json!({"id":name,"path":name,"encoding":{"media_type":"application/json"},"integrity":{"sha256":hash(&bytes),"size":bytes.len()},"structures":[{"document":{"media_type":"application/json","language":"und"}}],"profiles":[self.profile]}));
        }
        let manifest = json!({"schema_version":1,"id":id,"version":"1","title":self.description,"description":self.description,"nature":"reference_table","production":"compiled","sources":self.sources,"rights":{"license":"See cited source","redistribution":"conditional","conditions":"Review source terms before publication","attribution":[{"name":self.sources[0]["title"]}]},"resources":resources});
        fs::write(
            dir.join("manifest.json"),
            document::to_vec_pretty(&manifest)?,
        )?;
        batch.index.push(json!({"id":id,"version":"1","title":self.description,"description":self.description,"file":self.file(),"size":bytes.len(),"sha256":digest}));
        Ok(())
    }
    pub fn verify(&self, manifest: &Value, dir: &Path, rows: &[Value]) -> Result<(Vec<Value>,Option<Value>)> {
        if manifest["sources"] != self.sources
            || manifest["production"] != "compiled"
            || manifest["id"] != self.directory.replace('/', "-")
            || rows != self.rows
            || !dir.ends_with(&self.directory)
        {
            return Err(format!(
                "{}: public records differ from dataset/references/public-records.json",
                self.directory
            )
            .into());
        }
        for (name, expected) in &self.assets {
            let actual: Value = document::from_reader(fs::File::open(dir.join(name))?)?;
            if actual != *expected {
                return Err(format!("{}: asset {name} changed", self.directory).into());
            }
        }
        let stored:Option<Value>=self.replay_asset.as_ref().map(|name| -> Result<Value> {
            let parent=dir.parent().ok_or("missing profile directory")?;
            Ok(document::from_reader(fs::File::open(parent.join(name))?)?)
        }).transpose()?;
        let mut index=0;
        if let Some(record)=&stored && (record["reference_collection"]!=self.file() || record["source"]!=self.sources[0]) {
            return Err(format!("{}: incorrect replay source",self.directory).into());
        }
        let evidence=self.compare(rows,&mut |experiment|{
            let actual=crate::generate::execute(&mut std::io::sink(),experiment)?;
            if let Some(record)=&stored {
                let expected:Value=document::from_str(&actual.to_json())?;
                let output=&record["outputs"][index];
                if output["operation"]!=experiment.function_name || output["value"]!=expected {
                    return Err(format!("{}: stored result {index} differs for {}",self.directory,experiment.function_name).into());
                }
                index+=1;
            }
            Ok(actual)
        })?;
        if let Some(record)=&stored && record["outputs"].as_array().map(Vec::len)!=Some(index) {
            return Err(format!("{}: incorrect replay count",self.directory).into());
        }
        Ok((evidence,self.observation_replay(rows)?))
    }

    pub fn generate_comparison(&self, batch:&Batch,reports:&mut dyn std::io::Write)->Result<()> {
        let Some((domain,profile))=self.profile.split_once('/') else{return Err("invalid public profile".into());};
        if domain!=batch.domain {return Ok(());}
        let Some(filename)=&self.replay_asset else{return Ok(());};
        let mut outputs=Vec::new();
        self.compare(&self.rows,&mut |experiment|{
            let result=crate::generate::execute(reports,experiment)?;
            let field=crate::lineage::Recorded::from_result(experiment,&result)?.field("")?;
            outputs.push(json!({"operation":experiment.function_name,"value":field}));
            Ok(result)
        })?;
        if outputs.is_empty(){return Err(format!("{}: no public inputs replayed",self.directory).into());}
        batch.asset(profile,filename,json!({"source":self.sources[0],"reference_collection":self.file(),"scope":self.scope(),"outputs":outputs}))
    }

    fn compare(&self, rows:&[Value], execute:&mut dyn FnMut(&Experiment)->Result<RunOutput>)->Result<Vec<Value>> {
        let maths = |operation| Experiment::new(DomainType::Maths, operation);
        let statistic = |execute:&mut dyn FnMut(&Experiment)->Result<RunOutput>, operation, values: &[f64]| -> Result<f64> {
            match execute(&maths(operation).param("data",ParameterValue::Vector(values.to_vec())))? {
                RunOutput::Scalar(value) => Ok(value),
                _ => Err("expected statistic".into()),
            }
        };
        let mut demonstrations = Vec::new();
        match self.directory.as_str() {
            "geology/glacier_mass_balance/hellstugubreen-2023" => {
                let table=&self.assets["seasonal.json"];
                let mut balance=|winter:f64,summer:f64,published:f64|->Result<()> {
                    let experiment=Experiment::new(DomainType::Geology,"surface_mass_balance")
                        .param("accumulation",ParameterValue::Scalar(winter))
                        .param("ablation",ParameterValue::Scalar(-summer));
                    let RunOutput::Scalar(actual)=execute(&experiment)? else{return Err("expected glacier balance".into());};
                    crate::diagnostic::verify_value(actual,published,0.015)?;
                    Ok(())
                };
                let bands=table["bands"].as_array().ok_or("missing elevation bands")?;
                if bands.len()!=15 || rows.len()!=1{return Err("incomplete NVE reference".into());}
                let mut upper=2229.;
                for band in bands {
                    let numbers=numbers(band)?;
                    let [low,high,winter,summer,published]=numbers.as_slice() else{return Err("invalid NVE band".into());};
                    if *high!=upper || low>=high {return Err("NVE elevation range mismatch".into());}
                    balance(*winter,*summer,*published)?;
                    upper=*low;
                }
                if upper!=1482. {return Err("missing lower NVE elevation band".into());}
                let total=&table["whole_glacier"];
                balance(total["winter_m_we"].as_f64().ok_or("winter")?,total["summer_m_we"].as_f64().ok_or("summer")?,rows[0]["balance"]["value"].as_f64().ok_or("annual")?)?;
            }
            "astronomy/body_properties/jpl-satellites" => {
                let table = self.assets["density.json"]
                    .as_object()
                    .ok_or("missing satellite bulk densities")?;
                for row in rows {
                    let name = row["body"].as_str().ok_or("missing moon name")?;
                    if row["gravitational_parameter"] == Value::Null {
                        if table.contains_key(name) || row["gm_status"] == Value::Null {
                            return Err("inconsistent JPL missing density".into());
                        }
                        continue;
                    }
                    let pair = table.get(name).ok_or("missing JPL density")?;
                    let reference = numbers(pair)?;
                    if reference.len() != 2 {
                        return Err("expected JPL density and uncertainty".into());
                    }
                    let gm = row["gravitational_parameter"]["value"]
                        .as_f64()
                        .ok_or("missing GM")?;
                    let r = row["radius"]["value"].as_f64().ok_or("missing radius")?;
                    let density = crate::generate::scalar(&mut std::io::sink(),DomainType::Astronomy,"spherical_bulk_density",&[
                        ("mass_kg",gm*1e9/sciforge_hub::domain::common::constants::G),("radius_m",r*1000.),
                    ])? / 1000.;
                    if row["radius"]["unit"]["symbol"] != "km"
                        || row["gravitational_parameter"]["unit"]["symbol"] != "km3/s2"
                    {
                        return Err(
                            format!("{name}: satellite replay requires km and km3/s2").into()
                        );
                    }
                    if name == "Charon" && sciforge_hub::tools::validation::verify_value(density, reference[0], reference[1]).is_err() {
                        demonstrations.push(crate::source_discrepancy::charon(
                            gm,
                            r,
                            density,
                            &reference,
                            &self.assets["charon-density-review.json"],
                            rows,
                            table,
                        )?);
                    } else {
                        crate::diagnostic::named("JPL satellite density",density,reference[0],reference[1])?;
                    }
                }
            }
            "maths/optimization_problem/branin" => {
                for pair in self.assets["minima.json"]
                    .as_array()
                    .ok_or("missing Branin minima")?
                {
                    let target = numbers(pair)?;
                    if target.len() != 2 {
                        return Err("invalid minimum coordinates".into());
                    }
                    let start = [target[0] + 0.8, target[1] - 0.7];
                    let RunOutput::Vector(found) = execute(&maths("nelder_mead_branin")
                        .param("start",ParameterValue::Vector(start.to_vec())).param("step",ParameterValue::Scalar(0.3))
                        .param("max_iter",ParameterValue::Integer(1000)).param("tol",ParameterValue::Scalar(1e-14)))? else { return Err("expected Branin minimizer".into()); };
                    if found.len()!=2 { return Err("expected two minimizer coordinates".into()); }
                    for (actual, expected) in found.iter().zip(target) {
                        crate::diagnostic::verify_value(*actual, expected, 1e-6)?;
                    }
                }
            }
            "maths/manifold_coordinates/spherical" => {
                // MathWorld uses theta for azimuth; SciForge uses theta for polar angle.
                let mut cartesian = |point: [f64;3]| -> Result<[f64;3]> {
                    let experiment = maths("spherical_to_cartesian")
                        .param("r",ParameterValue::Scalar(point[0])).param("theta",ParameterValue::Scalar(point[2]))
                        .param("phi",ParameterValue::Scalar(point[1]));
                    let RunOutput::Triple(x,y,z) = execute(&experiment)? else { return Err("expected Cartesian coordinates".into()); };
                    Ok([x,y,z])
                };
                let h = 1e-5;
                for (r, az, polar) in [(1., 0.3, 0.7_f64), (2., 1., 1.2), (5., 2.5, 2.)] {
                    let derivatives = (0..3)
                        .map(|axis| {
                            let mut lo = [r, az, polar];
                            let mut hi = lo;
                            lo[axis] -= h;
                            hi[axis] += h;
                            let a = cartesian(hi)?;
                            let b = cartesian(lo)?;
                            Ok::<[f64;3],Box<dyn std::error::Error>>(std::array::from_fn(|i| (a[i]-b[i])*(0.5/h)))
                        })
                        .collect::<Result<Vec<_>>>()?;
                    let diagonal = [1., r * r * polar.sin().powi(2), r * r];
                    for i in 0..3 {
                        for j in 0..3 {
                            crate::diagnostic::verify_value(
                                derivatives[i].iter().zip(derivatives[j]).map(|(a,b)|a*b).sum(),
                                if i == j { diagonal[i] } else { 0. },
                                1e-8,
                            )?;
                        }
                    }
                }
            }
            "maths/sparse_tensor/scipy-adjacency" => {
                let tensor = &rows[0]["tensor"];
                let mut dense = [[0.; 4]; 4];
                for (coordinate, weight) in tensor["coordinates"]
                    .as_array()
                    .ok_or("coordinates")?
                    .iter()
                    .zip(numbers(&tensor["values"])?)
                {
                    let i = coordinate[0]
                        .as_u64()
                        .filter(|&x| x < 4)
                        .ok_or("row index")? as usize;
                    let j = coordinate[1]
                        .as_u64()
                        .filter(|&x| x < 4)
                        .ok_or("column index")? as usize;
                    dense[i][j] = weight;
                }
                if dense
                    != [
                        [0., 1., 2., 0.],
                        [0., 0., 0., 1.],
                        [0., 0., 0., 3.],
                        [0.; 4],
                    ]
                {
                    return Err("SciPy adjacency mismatch".into());
                }
            }
            "maths/probability_distribution/uniform-die" => {
                let table = &self.assets["mass.json"];
                let (k, mass) = (numbers(&table["k"])?, numbers(&table["mass"])?);
                if k != [1., 2., 3., 4., 5., 6.] || mass.len() != 6 {
                    return Err("uniform distribution support mismatch".into());
                }
                for value in &mass {
                    crate::diagnostic::verify_value(*value, 1. / 6., 1e-15)?;
                }
                crate::diagnostic::verify_value(mass.iter().sum(), 1., 1e-15)?;
            }
            "biology/physiological_series/beaver-1" | "biology/physiological_series/beaver-2" => {
                let first = self.directory.ends_with("-1");
                if rows.len() != if first { 114 } else { 100 } {
                    return Err("incomplete telemetry".into());
                }
                let mut previous = None;
                let mut gaps = 0;
                for r in rows {
                    let (day, time) = r["instant"]["epoch"]
                        .as_str()
                        .ok_or("timestamp")?
                        .split_once(' ')
                        .ok_or("study time")?;
                    let hhmm = time.parse::<i32>()?;
                    let minute = day.parse::<i32>()? * 1440 + hhmm / 100 * 60 + hhmm % 100;
                    if let Some(prev) = previous {
                        match minute - prev {
                            10 => {}
                            20 if first && time == "2230" => gaps += 1,
                            _ => return Err("unexpected telemetry time gap".into()),
                        }
                    }
                    previous = Some(minute);
                }
                if gaps != usize::from(first) {
                    return Err("documented missing 22:20 sample differs".into());
                }
            }
            "meteorology/climate_normal/new-haven" => {
                let annual = self.assets["annual.json"]
                    .as_array()
                    .ok_or("missing annual temperatures")?;
                if annual.len() != 60 || rows.len() != 2 {
                    return Err("New Haven coverage mismatch".into());
                }
                for (period, years) in annual.chunks_exact(30).enumerate() {
                    let mut temps = Vec::new();
                    for (offset, record) in years.iter().enumerate() {
                        if record[0].as_u64() != Some((1912 + period * 30 + offset) as u64) {
                            return Err("annual time axis mismatch".into());
                        }
                        temps.push(record[1].as_f64().ok_or("missing annual temperature")?);
                    }
                    let RunOutput::Scalar(mean) = execute(&maths("mean").param("data",ParameterValue::Vector(temps)))? else {
                        return Err("expected a mean temperature".into());
                    };
                    crate::diagnostic::verify_value(
                        mean,
                        rows[period]["value"]["value"]
                            .as_f64()
                            .ok_or("missing climate mean")?,
                        1e-12,
                    )?;
                }
            }
            "maths/ode_initial_value/harmonic-oscillator" => {
                let row = &rows[0];
                let state = numbers(&row["initial_state"])?;
                let omega = row["parameters"]["omega"]
                    .as_f64()
                    .ok_or("oscillator frequency")?;
                let end = row["final_time"]["value"].as_f64().ok_or("final time")?;
                let RunOutput::Matrix(trajectory) = execute(&maths("rk4_harmonic_oscillator")
                    .param("initial",ParameterValue::Vector(state)).param("omega",ParameterValue::Scalar(omega))
                    .param("duration",ParameterValue::Scalar(end)).param("steps",ParameterValue::Integer(512)))? else {
                    return Err("expected oscillator trajectory".into());
                };
                for sample in trajectory {
                    let [t, position, velocity] = sample.as_slice() else { return Err("invalid oscillator state".into()); };
                    let y = [*position,*velocity];
                    crate::diagnostic::verify_value(y[0], (omega * t).cos(), 2e-9)?;
                    crate::diagnostic::verify_value(y[1], -omega * (omega * t).sin(), 2e-9)?;
                }
            }
            "maths/discrete_signal/numpy-impulse" => {
                let RunOutput::Matrix(spectrum) = execute(&maths("spectral_dft")
                    .param("signal",ParameterValue::Vector(numbers(&rows[0]["real"])?)))? else {
                    return Err("expected DFT real and imaginary components".into());
                };
                let [re,im] = spectrum.as_slice() else { return Err("incomplete DFT spectrum".into()); };
                for (field, actual) in [("real", re), ("imag", im)] {
                    let positive = numbers(&self.assets["spectrum.json"][field])?;
                    let full = numbers(&self.assets["full-spectrum.json"][field])?;
                    let n = rows[0]["real"].as_array().ok_or("missing signal")?.len();
                    if n == 0 || positive.len() != n/2+1 || full.len() != n || actual.len() != n {
                        return Err(format!("incomplete DFT {field} series").into());
                    }
                    for (value, expected) in actual.iter().zip(full).chain(actual.iter().zip(positive)) {
                        crate::diagnostic::verify_value(*value, expected, 1e-12)?;
                    }
                }
            }
            "maths/eigenproblem/scipy-eigh" => {
                let entries = numbers(&self.assets["matrix.json"]["values"])?;
                let matrix = entries
                    .chunks_exact(5)
                    .map(|r| r.to_vec())
                    .collect::<Vec<_>>();
                let RunOutput::Vector(mut eigen) = execute(&maths("qr_algorithm")
                    .param("a",ParameterValue::Matrix(matrix))
                    .param("max_iter",ParameterValue::Integer(2000))
                    .param("tol",ParameterValue::Scalar(1e-13)))? else { return Err("expected eigenvalues".into()); };
                if eigen.len() != 5 { return Err("incomplete eigenspectrum".into()); }
                eigen.sort_by(f64::total_cmp);
                for (actual, expected) in eigen
                    .iter()
                    .zip(numbers(&self.assets["eigenvalues-below-ten.json"])?)
                {
                    crate::diagnostic::verify_value(*actual, expected, 5e-8)?;
                }
            }
            "maths/weighted_graph/scipy-dijkstra" => {
                let mut adjacency = vec![Vec::new(); 4];
                for edge in rows[0]["graph"]["edges"]
                    .as_array()
                    .ok_or("missing edges")?
                {
                    let a = edge["source"].as_str().ok_or("source")?.parse::<usize>()?;
                    let b = edge["target"].as_str().ok_or("target")?.parse::<usize>()?;
                    let w = edge["weight"].as_f64().ok_or("edge weight")?;
                    adjacency
                        .get_mut(a)
                        .ok_or("node out of range")?
                        .extend([b as f64,w]);
                    adjacency
                        .get_mut(b)
                        .ok_or("node out of range")?
                        .extend([a as f64,w]);
                }
                let RunOutput::Vector(distances) = execute(&maths("dijkstra")
                    .param("adj", ParameterValue::Matrix(adjacency))
                    .param("start",ParameterValue::Integer(0)))? else { return Err("expected graph distances".into()); };
                if distances != numbers(&self.assets["distances.json"])?
                {
                    return Err("SciPy graph distance mismatch".into());
                }
            }
            "maths/pde_boundary_value/poisson-square" => {
                let boundary = &self.assets["boundary.json"];
                let mut grid = vec![vec![0.; 3]; 3];
                for (index, value) in boundary["nodes"]
                    .as_array()
                    .ok_or("missing nodes")?
                    .iter()
                    .zip(numbers(&boundary["values"])?)
                {
                    let i = index
                        .as_u64()
                        .filter(|&i| i < 9)
                        .ok_or("bad boundary index")? as usize;
                    grid[i / 3][i % 3] = value;
                }
                let rhs = -rows[0]["coefficients"]["f"]
                    .as_f64()
                    .ok_or("missing Poisson source")?;
                let RunOutput::Matrix(u) = execute(&maths("poisson_jacobi")
                    .param("u",ParameterValue::Matrix(grid))
                    .param("f_rhs",ParameterValue::Matrix(vec![vec![rhs;3];3]))
                    .param("dx",ParameterValue::Scalar(0.5))
                    .param("dy",ParameterValue::Scalar(0.5))
                    .param("max_iter",ParameterValue::Integer(10))
                    .param("tol",ParameterValue::Scalar(1e-12)))? else { return Err("expected potential grid".into()); };
                crate::diagnostic::verify_value(
                    u[1][1],
                    self.assets["reference.json"]["centre"]
                        .as_f64()
                        .ok_or("centre")?,
                    1e-12,
                )?;
            }
            "maths/statistical_sample/nist-numacc1" => {
                let values = numbers(&self.assets["sample.json"]["y"])?;
                let centre = statistic(execute,"mean",&values)?;
                let centred = values.iter().map(|v| v - centre).collect::<Vec<_>>();
                let RunOutput::Vector(ac) = execute(&maths("sig_autocorrelation")
                    .param("signal",ParameterValue::Vector(centred)))? else { return Err("expected autocorrelation vector".into()); };
                for (key, actual) in [
                    ("mean", centre),
                    ("sample_sd", statistic(execute,"sample_std_dev",&values)?),
                    ("lag1", ac[1] / ac[0]),
                ] {
                    let expected = self.assets["certified.json"][key]
                        .as_f64()
                        .ok_or("missing NIST certified result")?;
                    crate::diagnostic::verify_value(actual, expected, 0.)?;
                }
            }
            "maths/linear_system/numpy-solve" => {
                let matrix = numbers(&self.assets["matrix.json"]["values"])?;
                let rhs = numbers(&self.assets["rhs.json"]["values"])?;
                let expected = numbers(&self.assets["solution.json"]["values"])?;
                if matrix.len() != 4 || rhs.len() != 2 || expected.len() != 2 {
                    return Err("invalid NumPy system".into());
                }
                let a = matrix
                    .chunks_exact(2)
                    .map(|row| row.to_vec())
                    .collect::<Vec<_>>();
                let RunOutput::Vector(x) = execute(&maths("lu_solve")
                    .param("a",ParameterValue::Matrix(a))
                    .param("b",ParameterValue::Vector(rhs)))? else { return Err("expected solution vector".into()); };
                if x.len() != expected.len() { return Err("incomplete solution".into()); }
                for (actual, expected) in x.into_iter().zip(expected) {
                    crate::diagnostic::verify_value(actual, expected, 1e-12)?;
                }
            }
            "maths/interpolation_problem/numpy-interp" => {
                let xs = numbers(&self.assets["nodes.json"])?;
                let ys = numbers(&self.assets["values.json"])?;
                let queries = numbers(&self.assets["queries.json"])?;
                let expected = numbers(&self.assets["expected.json"])?;
                if xs.len() != 3 || ys.len() != 3 || expected.len() != 5 || queries.len() != 5 {
                    return Err("invalid NumPy interpolation inputs".into());
                }
                for (query, expected) in queries.into_iter().zip(expected) {
                    let RunOutput::Scalar(actual) = execute(&maths("linear_interpolate")
                        .param("xs", ParameterValue::Vector(xs.clone()))
                        .param("ys", ParameterValue::Vector(ys.clone()))
                        .param("x", ParameterValue::Scalar(query)))? else { return Err("expected interpolated value".into()); };
                    crate::diagnostic::verify_value(actual, expected, 1e-12)?;
                }
            }
            "maths/quadrature_problem/scipy-cubic" => {
                let rule = &self.assets["rule.json"];
                let nodes = numbers(&rule["nodes"])?;
                let weights = numbers(&rule["weights"])?;
                if nodes.len() != 3
                    || weights.len() != 3
                    || self.assets["integrand.json"]["expression"] != "x^3"
                {
                    return Err("invalid cubic quadrature inputs".into());
                }
                let expected = self.assets["expected.json"]
                    .as_f64()
                    .ok_or("expected integral")?;
                let sum = nodes.iter().zip(weights).map(|(x, w)| w * x.powi(3)).sum();
                let RunOutput::Scalar(integral) = execute(&maths("simpson_polynomial")
                    .param("poly",ParameterValue::Polynomial(vec![0.,0.,0.,1.])).param("lower",ParameterValue::Scalar(nodes[0]))
                    .param("upper",ParameterValue::Scalar(nodes[2])).param("intervals",ParameterValue::Integer(2)))? else { return Err("expected integral".into()); };
                for actual in [sum, integral] {
                    crate::diagnostic::verify_value(actual, expected, 1e-12)?;
                }
            }
            "biology/biostatistical_cohort_summary/plant-growth" => {
                for group in ["ctrl", "trt1", "trt2"] {
                    let weights = self.input_weights[group]
                        .as_array()
                        .ok_or("missing plant weights")?
                        .iter()
                        .map(|v| v.as_f64().ok_or("invalid plant weight"))
                        .collect::<std::result::Result<Vec<_>, _>>()?;
                    let row = rows
                        .iter()
                        .find(|r| r["group"] == group)
                        .ok_or("missing treatment")?;
                    if weights.len() != 10 || row["sample_size"] != 10 || row["denominator"] != 10 {
                        return Err(
                            format!("PlantGrowth: incorrect sample size for {group}").into()
                        );
                    }
                    for (actual, reference) in [
                        (statistic(execute,"mean",&weights)?, &row["estimate"]["value"]),
                        (
                            statistic(execute,"sample_std_dev",&weights)?,
                            &row["dispersion"]["magnitude"],
                        ),
                    ] {
                        crate::diagnostic::verify_value(
                            actual,
                            reference.as_f64().ok_or("invalid summary")?,
                            1e-12,
                        )?;
                    }
                }
            }
            "maths/dense_tensor/hadamard" => {
                if rows.len() != 2 {
                    return Err("missing published Hadamard matrix".into());
                }
                for (row, n) in rows.iter().zip([2_usize, 4]) {
                    let matrix = &row["tensor"];
                    let values = matrix["values"].as_array().ok_or("missing matrix")?;
                    if matrix["shape"] != json!([n, n]) || values.len() != n * n {
                        return Err(format!("incorrect shape for Hadamard({n})").into());
                    }
                    for (k, value) in values.iter().enumerate() {
                        let parity = ((k / n) & (k % n)).count_ones() % 2;
                        let expected = if parity == 0 { 1.0 } else { -1.0 };
                        if value.as_f64() != Some(expected) {
                            return Err(format!(
                                "Hadamard({n}) entry {k} differs from Sylvester construction"
                            )
                            .into());
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(demonstrations)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_changed_diameter_in_public_collection() {
        let case = collections()
            .unwrap()
            .into_iter()
            .find(|c| c.directory.ends_with("rosette-four-weeks"))
            .unwrap();
        let mut rows = case.rows.clone();
        let manifest = json!({"sources":case.sources,"production":"compiled","id":case.directory.replace('/',"-")});
        assert!(
            case.verify(&manifest, Path::new(&case.directory), &rows)
                .is_ok()
        );
        rows[0]["value"]["value"] = json!(999.0);
        assert!(
            case.verify(&manifest, Path::new(&case.directory), &rows)
                .is_err()
        );
    }
}
