use crate::Result;
use sciforge_hub::api::document::{Value as V, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::Path};
pub fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
pub fn unit(s: &str) -> V {
    let k = match s {
        "m" | "km" | "nm" | "au" | "pc" | "Mpc" | "kpc" => "length",
        "s" | "d" | "yr" | "h" | "min" => "time",
        "K" => "temperature",
        "Pa" => "pressure",
        "kg" => "mass",
        "N" => "force",
        "rad" | "deg" | "mas" => "angle",
        "m/s" | "km/s" => "velocity",
        "1" => "dimensionless",
        "Hz" => "frequency",
        "A" => "electric current",
        "V" => "electric potential",
        "J" | "eV" => "energy",
        "W" => "power",
        "kg/m3" | "g/cm3" => "mass density",
        "m2" | "km2" => "area",
        "m3" => "volume",
        "mol/L" | "mmol/L" => "amount concentration",
        "mmol/L/s" => "reaction rate",
        "m2/s" => "diffusivity",
        "J/mol/K" => "molar heat capacity",
        "J/mol" => "molar energy",
        "Pa s" => "dynamic viscosity",
        "au/d" => "velocity",
        "W/m2/m" => "spectral radiant exitance",
        "N.m" => "torque",
        "V/m" => "electric field",
        "1/s" => "rate",
        "mas/yr" => "angular velocity",
        "mmHg" => "pressure",
        "Np/m" => "attenuation coefficient",
        "dBZ" => "equivalent reflectivity factor",
        "m w.e." => "water equivalent thickness",
        "count/(m/s)" => "velocity sensor sensitivity",
        "individuals" | "individual equivalents" | "count" => "count",
        _ => s,
    };
    json!({"symbol":s,"quantity_kind":k})
}
pub fn q(x: impl sciforge_hub::api::document::Encode, s: &str) -> V {
    json!({"value":x,"unit":unit(s)})
}
pub fn vec3(a: impl sciforge_hub::api::document::Encode, s: &str) -> V {
    json!({"components":a,"unit":unit(s)})
}
pub fn time(t: impl ToString, scale: &str) -> V {
    json!({"epoch":t.to_string(),"scale":scale})
}
pub fn frame(name: &str, origin: &str, axes: [&str; 3]) -> V {
    json!({"name":name,"origin":origin,"axes":axes})
}
pub fn xyz() -> V {
    frame("right-handed Cartesian", "model origin", ["x", "y", "z"])
}
pub fn rotation() -> V {
    json!({"frame":xyz(),"axis_order":"xyz","handedness":"right","representation":"unit quaternion wxyz"})
}
pub fn unc(x: impl sciforge_hub::api::document::Encode, s: &str, kind: &str) -> V {
    json!({"kind":kind,"magnitude":x,"unit":unit(s)})
}
pub fn quality() -> V {
    json!({"code":"model","meaning":"idealized deterministic model output"})
}
pub fn array(shape: &[usize], values: V) -> V {
    json!({"shape":shape,"values":values,"order":"C"})
}
pub fn fixture(file: &str) -> Result<V> {
    Ok(sciforge_hub::api::document::from_slice(&fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../sciforge/crates/lib/tests/data/dataset_cases")
            .join(file),
    )?)?)
}
use sciforge_hub::prelude::{DomainType, Experiment, ParameterValue, RunOutput};

pub fn scalar(
    reports: &mut dyn std::io::Write,
    domain: DomainType,
    operation: &str,
    params: &[(&str, f64)],
) -> Result<f64> {
    let mut experiment = Experiment::new(domain, operation);
    for &(key, value) in params {
        experiment = experiment.param(key, ParameterValue::Scalar(value));
    }
    finite_scalar(reports, &experiment)
}

pub fn polynomial(reports: &mut dyn std::io::Write, coefficients: &[f64], x: f64) -> Result<f64> {
    finite_scalar(
        reports,
        &Experiment::new(DomainType::Maths, "evaluate_polynomial")
            .param("poly", ParameterValue::Polynomial(coefficients.to_vec()))
            .param("x", ParameterValue::Scalar(x)),
    )
}

pub fn polynomial_field(reports: &mut dyn std::io::Write, coefficients: &[f64], x: f64) -> Result<V> {
    crate::lineage::Recorded::run(
        reports,
        &Experiment::new(DomainType::Maths, "evaluate_polynomial")
            .param("poly", ParameterValue::Polynomial(coefficients.to_vec()))
            .param("x", ParameterValue::Scalar(x)),
    )?.field("")
}

pub fn cylindrical(reports: &mut dyn std::io::Write, radius: f64, angle: f64) -> Result<V> {
    let experiment = Experiment::new(DomainType::Maths, "cylindrical_to_cartesian")
        .param("rho", ParameterValue::Scalar(radius))
        .param("phi", ParameterValue::Scalar(angle))
        .param("z", ParameterValue::Scalar(0.));
    crate::lineage::Recorded::run(reports, &experiment)?.field("")
}

pub fn interpolated_field(reports: &mut dyn std::io::Write, xs: &[f64], ys: &[f64], x: f64) -> Result<V> {
    let experiment = Experiment::new(DomainType::Maths,"linear_interpolate")
        .param("xs",ParameterValue::Vector(xs.to_vec())).param("ys",ParameterValue::Vector(ys.to_vec()))
        .param("x",ParameterValue::Scalar(x));
    crate::lineage::Recorded::run(reports,&experiment)?.field("")
}

pub fn harmonic(
    reports: &mut dyn std::io::Write,
    coordinates: &[f64],
    frequency: f64,
    amplitude: f64,
    phase: f64,
    offset: f64,
) -> Result<crate::lineage::Recorded> {
    let experiment = Experiment::new(DomainType::Maths, "harmonic_samples")
        .param("coordinates", ParameterValue::Vector(coordinates.to_vec()))
        .param("frequency", ParameterValue::Scalar(frequency))
        .param("amplitude", ParameterValue::Scalar(amplitude))
        .param("phase", ParameterValue::Scalar(phase))
        .param("offset", ParameterValue::Scalar(offset));
    let output = crate::lineage::Recorded::run(reports,&experiment)?;
    if output.len()!=Some(coordinates.len()) {return Err("harmonic sample count mismatch".into());}
    Ok(output)
}

pub fn finite_scalar(reports: &mut dyn std::io::Write, experiment: &Experiment) -> Result<f64> {
    let operation = &experiment.function_name;
    match execute(reports, experiment)? {
        RunOutput::Scalar(value) if value.is_finite() => Ok(value),
        _ => Err(format!("{operation}: expected a finite RunOutput::Scalar").into()),
    }
}

pub fn execute(reports: &mut dyn std::io::Write, experiment: &Experiment) -> Result<RunOutput> {
    let (output, report) = sciforge_hub::tools::benchmark::run_reported(experiment)?;
    writeln!(reports, "{report}")?;
    Ok(output)
}

pub struct Batch<'a> {
    pub root: &'a Path,
    pub domain: &'static str,
    pub index: Vec<V>,
}
impl Batch<'_> {
    pub fn asset(&self, profile: &str, file: &str, mut contents: V) -> Result<()> {
        let mut bindings = std::collections::BTreeMap::new();
        crate::lineage::detach(&mut contents, "", &mut bindings)?;
        if !bindings.is_empty() {
            let dir = self.root.join("asset-lineage").join(self.domain).join(profile);
            fs::create_dir_all(&dir)?;
            fs::write(dir.join(file), sciforge_hub::api::document::to_vec(&V::Object(bindings))?)?;
        }
        let path = self.root.join(self.domain).join(profile);
        fs::create_dir_all(&path)?;
        fs::write(
            path.join(file),
            sciforge_hub::api::document::to_vec(&contents)?,
        )?;
        Ok(())
    }
    pub fn emit(&mut self, profile: &str, method: &str, rows: Vec<V>) -> Result<()> {
        self.write(profile, "simulated", method, rows)
    }
    pub fn write(&mut self, profile: &str, mode: &str, method: &str, mut rows: Vec<V>) -> Result<()> {
        if rows.is_empty() {
            return Err(format!("empty profile {profile}").into());
        }
        let id = format!("{}/{profile}", self.domain);
        let dir = self.root.join(&id);
        fs::create_dir_all(&dir)?;
        let path = dir.join("data.csv");

        crate::lineage::save(self.root,&id,&mut rows)?;
        let bytes = csv_bytes(&rows)?;
        fs::write(&path, &bytes)?;
        let digest = hash(&bytes);
        let mut resources = Vec::new();
        for file in fs::read_dir(&dir)? {
            let p = file?.path();
            let name = p
                .file_name()
                .ok_or("filename")?
                .to_str()
                .ok_or("filename UTF-8")?;
            let b = fs::read(&p)?;
            let media = if name.ends_with(".csv") {
                "text/csv"
            } else {
                "application/json"
            };
            resources.push(json!({"id":name,"path":name,"encoding":{"media_type":media},"integrity":{"sha256":hash(&b),"size":b.len()},"structures":[{"document":{"media_type":media,"language":"und"}}],"profiles":[id]}));
        }
        resources.sort_by_key(|v| v["path"].as_str().unwrap_or("").to_string());
        let mut manifest = json!({"schema_version":1,"id":id.replace('/',"-"),"version":"1","title":id,"description":method,"nature":if mode=="simulated"{"scientific_product"}else if mode=="measured"{"observations"}else{"reference_table"},"production":mode,"sources":crate::sources::manifest_sources(&id)?,"rights":{"license":"SciForge Dataset: MIT with mandatory traceability condition (LICENSE section 5); see individual notices for third-party material","redistribution":"conditional","conditions":"Retain the license reference for every use or modification, including partial or internal use; review third-party notices","attribution":[{"name":"SciForge and source maintainers"}]},"resources":resources});
        if mode == "derived" {
            manifest["derivation"] =
                json!({"inputs":[],"steps":[{"method":method,"version":"1","parameters":{}}]});
        }
        if mode == "simulated" {
            manifest["simulation_run"] = json!({"model":method,"version":env!("CARGO_PKG_VERSION"),"parameters":{"implementation":format!("dataset/src/{}.rs",self.domain)},"inputs":[]});
        }
        fs::write(
            dir.join("manifest.json"),
            sciforge_hub::api::document::to_vec_pretty(&manifest)?,
        )?;
        self.index.push(json!({"id":manifest["id"],"version":"1","title":id,"description":method,"file":format!("{id}/data.csv"),"size":bytes.len(),"sha256":digest}));
        Ok(())
    }
}
pub fn all(root: &Path) -> Result<()> {
    all_with_reports(root, &mut std::io::sink())
}

pub fn all_with_reports(root: &Path, reports: &mut dyn std::io::Write) -> Result<()> {
    let mut b = Batch {
        root,
        domain: "astronomy",
        index: vec![],
    };
    let public_cases=crate::public_records::collections()?;
    macro_rules! run {
        ($domain:ident) => {{
            b.domain = stringify!($domain);
            for case in &public_cases {case.generate_comparison(&b,reports)?;}
            crate::public_controls::generate_worked_cases(&b,reports)?;
            crate::$domain::generate(&mut b, reports)?;
        }};
    }
    run!(astronomy);
    run!(biology);
    run!(chemistry);
    run!(geology);
    run!(maths);
    run!(meteorology);
    run!(physics);
    for case in public_cases {
        case.write(&mut b)?;
    }
    fs::write(
        root.join("catalogue.json"),
        sciforge_hub::api::document::to_vec_pretty(
            &json!({"schema_version":1,"datasets":b.index}),
        )?,
    )?;
    Ok(())
}

pub fn csv_bytes(rows: &[V]) -> Result<Vec<u8>> {
    let mut cols = BTreeSet::new();
    for row in rows {
        cols.extend(
            row.as_object()
                .ok_or("record must be object")?
                .keys()
                .cloned(),
        )
    }
    let header = cols.iter().map(String::as_str).collect::<Vec<_>>();
    let fields = rows
        .iter()
        .map(|row| {
            cols.iter()
                .map(|key| match &row[key] {
                    V::String(s) => s.clone(),
                    V::Null => String::new(),
                    other => other.to_string(),
                })
                .collect()
        })
        .collect::<Vec<_>>();
    let mut bytes = sciforge_hub::api::write_csv(&header, &fields).into_bytes();
    bytes.push(b'\n');
    Ok(bytes)
}
