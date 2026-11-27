//! Build unpublished scientific data from content-checked public source snapshots.
use chrono::{DateTime, Days, NaiveDate};
use sciforge_hub::api::document::{Value as V, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn num(v: &V) -> Result<f64> {
    v.as_f64()
        .ok_or_else(|| "expected a numeric source field".into())
}
fn array(v: &V) -> Result<&Vec<V>> {
    v.as_array().ok_or_else(|| "expected an array".into())
}
fn digest(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn unit(symbol: &str, kind: &str) -> V {
    json!({"symbol":symbol,"quantity_kind":kind})
}
fn q(value: f64, symbol: &str, kind: &str) -> V {
    json!({"value":value,"unit":unit(symbol,kind)})
}
fn time(v: impl ToString, scale: &str) -> V {
    json!({"epoch":v.to_string(),"scale":scale})
}

struct Collection<'a> {
    repository: &'a mut crate::schema::Schemas,
    output: PathBuf,
    sources: V,
    rows: BTreeMap<String, Vec<V>>,
    published: V,
}
impl Collection<'_> {
    fn add(&mut self, profile: &str, row: V) {
        self.rows.entry(profile.into()).or_default().push(row);
    }
    fn write(&mut self, source: &str, production: &str, method: &str) -> Result<()> {
        let upstream = &self.sources[source];
        for (profile, rows) in std::mem::take(&mut self.rows) {
            let validator = self.repository.validator(&profile)?;
            for row in &rows {
                validator
                    .validate(row)
                    .map_err(|e| format!("{profile}: {e}"))?;
            }
            let stem = format!("{profile}/{source}");
            let dir = self.output.join(&stem);
            fs::create_dir_all(&dir)?;
            let bytes = crate::generate::csv_bytes(&rows)?;
            fs::write(dir.join("data.csv"), &bytes)?;
            let hash = digest(&bytes);
            let id = stem.replace('/', "-");
            let revision = match upstream["hash_json_field"].as_str() {
                Some(field) => format!(
                    "SHA-256 of JSON field {field}: {}",
                    upstream["sha256"].as_str().unwrap_or_default()
                ),
                None => upstream["sha256"]
                    .as_str()
                    .ok_or("missing source digest")?
                    .to_owned(),
            };
            let version = upstream.get("version").and_then(V::as_str).unwrap_or("1");
            let mut manifest = json!({
              "schema_version":1,"id":id,"version":version,"title":profile,"description":method,
              "nature":if production=="measured" {"observations"} else {"reference_table"},
              "production":production,"sources":[{"title":source,"uri":upstream["uri"],"revision":revision}],
              "rights":{"license":"Upstream terms pending publication review","attribution":[{"name":upstream["uri"]}],"redistribution":"conditional","conditions":"Verify upstream terms and attribution before publication."},
              "resources":[{"id":id,"path":"data.csv","profiles":[profile],"encoding":{"media_type":"text/csv","charset":"UTF-8","delimiter":","},"integrity":{"size":bytes.len(),"sha256":hash},
              "structures":[{"document":{"media_type":"text/csv","language":"und"}}]}]
            });
            if let Some(rights) = upstream.get("rights") {
                manifest["rights"] = rights.clone();
            }
            self.repository
                .validator("manifest")?
                .validate(&manifest)
                .map_err(|e| e.to_string())?;
            fs::write(
                dir.join("manifest.json"),
                sciforge_hub::api::document::to_vec_pretty(&manifest)?,
            )?;
            let entry = json!({"id":id,"version":version,"title":profile,"description":method,"file":format!("{stem}/data.csv"),"size":bytes.len(),"sha256":hash});
            let entries = self.published["datasets"]
                .as_array_mut()
                .ok_or("invalid catalogue")?;
            if let Some(existing) = entries
                .iter()
                .find(|e| e["id"] == id && e["version"] == version)
            {
                if existing != &entry {
                    return Err(format!("published {id} version {version} differs").into());
                }
            } else {
                entries.retain(|e| e["id"] != id);
                entries.push(entry);
            }
            println!("{}\t{}\t{}", profile, source, rows.len());
        }
        Ok(())
    }
}
fn build(source: &str, bytes: &[u8], out: &mut Collection) -> Result<()> {
    match source {
        "leaps" => {
            for line in std::str::from_utf8(bytes)?
                .lines()
                .filter(|l| l.starts_with(|c: char| c.is_ascii_digit()))
            {
                let mut fields = line.split_whitespace();
                let ntp = fields.next().ok_or("epoch")?.parse::<i64>()?;
                let offset = fields.next().ok_or("offset")?.parse::<f64>()?;
                let instant =
                    DateTime::from_timestamp(ntp - 2_208_988_800, 0).ok_or("invalid NTP date")?;
                out.add("astronomy/time_corrections",json!({"source_scale":"UTC","target_scale":"TAI","effective_epoch":time(instant.to_rfc3339(),"UTC"),"correction":q(offset,"s","time offset"),"mode":"step"}));
            }
            out.write(
                source,
                "compiled",
                "Tabulated TAI minus UTC, effective from the stated UTC midnight.",
            )
        }
        "rawpeng" => {
            let mut reader = crate::records::Records::new(bytes)?;
            if reader.header.len() < 13 { return Err("missing penguin columns".into()); }
            while let Some(r) = reader.next()? {
                let taxon = r[2]
                    .split_once('(')
                    .ok_or("species")?
                    .1
                    .trim_end_matches(')');
                let id = format!("{}-{}", &r[0], &r[1]);
                out.add("biology/ecological_observation",json!({"event_id":id,"site":r[4],"date":r[8],"taxon_id":taxon,"method":"Palmer LTER nesting adult sample; date is the recorded egg date","detection":"present"}));
                for (i, name, u, k) in [
                    (9, "culmen length", "mm", "length"),
                    (10, "culmen depth", "mm", "length"),
                    (11, "flipper length", "mm", "length"),
                    (12, "body mass", "g", "mass"),
                ] {
                    if &r[i] == "NA" {
                        continue;
                    }
                    out.add("biology/biodiversity_traits",json!({"taxon_id":taxon,"trait":name,"value":q(r[i].parse()?,u,k),"life_stage":r[5],"method":"Palmer LTER field morphometrics","individual_id":format!("{}:{}:{}",&r[0],taxon,&r[6])}));
                }
            }
            out.write(source,"measured","Palmer Archipelago adult penguin records, 2007–2009. Preserve source study and identifiers; omit unavailable measurements.")
        }
        "elements" => {
            let data: V = sciforge_hub::api::document::from_slice(bytes)?;
            for row in array(&data["Table"]["Row"])? {
                let cells = &row["Cell"];
                out.add("chemistry/species",json!({"species_id":format!("atom:Z={}",cells[0].as_str().ok_or("atomic number")?),"formula":cells[1],"charge":0,"external_ids":[format!("PubChem Element {}",cells[2].as_str().ok_or("name")?)]}));
            }
            out.write(
                source,
                "compiled",
                "Neutral atomic species indexed by atomic number from the PubChem periodic table.",
            )
        }
        "gri" => {
            let data: V = sciforge_hub::api::read_yaml(bytes)?;
            for species in array(&data["species"])? {
                let thermo = &species["thermo"];
                if thermo["model"] != "NASA7" {
                    return Err("unexpected thermo model".into());
                }
                let ranges = array(&thermo["temperature-ranges"])?;
                if ranges.len()!=3 {return Err("expected three NASA7 range boundaries".into());}
                for temp in [
                    298.15, 400., 500., 750., 1000., 1250., 1500., 2000., 2500., 3000.,
                ] {
                    if temp < num(&ranges[0])? || temp > num(&ranges[2])? {
                        continue;
                    }
                    let a = array(&thermo["data"][usize::from(temp > num(&ranges[1])?)])?
                        .iter()
                        .map(num)
                        .collect::<Result<Vec<_>>>()?;
                    use sciforge_hub::prelude::{DomainType, Experiment,  ParameterValue, RunOutput};
                    let experiment = Experiment::new(DomainType::Chemistry,"nasa7_cp_enthalpy")
                        .param("coefficients",ParameterValue::Vector(a))
                        .param("temperature",ParameterValue::Scalar(temp));
                    let RunOutput::Pair(cp,h) = crate::generate::execute(&mut std::io::sink(), &experiment)? else {
                        return Err("expected NASA7 heat capacity and enthalpy".into());
                    };
                    out.add("chemistry/heat_capacity_curve",json!({"species":species["name"],"phase":"ideal gas","temperature":q(temp,"K","temperature"),"heat_capacity":q(cp,"J/(mol.K)","molar isobaric heat capacity"),"basis":"molar"}));
                    out.add("chemistry/thermochemical_property",json!({"species":species["name"],"phase":"ideal gas","temperature":q(temp,"K","temperature"),"property":"standard molar enthalpy","standard_state":"GRI-Mech 3.0 ideal gas, 1 atm","value":q(h,"J/mol","molar enthalpy")}));
                }
            }
            out.write(source,"compiled","GRI-Mech 3.0 NASA7 reference functions evaluated within each species' tabulated temperature range.")
        }
        "iasp" => {
            let rows = std::str::from_utf8(bytes)?
                .lines()
                .skip(2)
                .map(|l| l.split_whitespace().map(str::parse::<f64>).collect())
                .collect::<std::result::Result<Vec<Vec<_>>, _>>()?;
            for (i, r) in rows.iter().enumerate() {
                if r.len() != 4 {
                    return Err("invalid IASP91 row".into());
                }
                let side = if i > 0 && rows[i - 1][0] == r[0] {
                    "below"
                } else if rows.get(i + 1).is_some_and(|n| n[0] == r[0]) {
                    "above"
                } else {
                    "interior"
                };
                out.add("geology/earth_velocity_model",json!({"depth_km":r[0],"vp_km_s":r[1],"vs_km_s":r[2],"density":q(r[3],"g/cm3","density"),"interface_side":side}));
            }
            out.write(
                source,
                "compiled",
                "IASP91 velocity and density model; both sides of each discontinuity retained.",
            )
        }
        "quakes" => {
            let data: V = sciforge_hub::api::document::from_slice(bytes)?;
            for f in array(&data["features"])? {
                let p = &f["properties"];
                let c = &f["geometry"]["coordinates"];
                let utc = DateTime::from_timestamp_millis(p["time"].as_i64().ok_or("origin time")?)
                    .ok_or("time out of range")?;
                out.add("geology/seismic_event",json!({"event_id":f["id"],"origin":time(utc.to_rfc3339(),"UTC"),"latitude_deg":c[1],"longitude_deg":c[0],"depth":q(num(&c[2])?,"km","hypocentral depth"),"frame":{"name":"USGS ComCat geographic","origin":"source-specific depth datum","axes":["longitude","latitude","depth"]},"magnitude":p["mag"],"magnitude_type":p["magType"]}));
            }
            out.write(source,"compiled","USGS ComCat M6+ events for the 2020 calendar-year query; depth datum follows the contributing network.")
        }
        "matrix" | "mass" => {
            let mut text = String::new();
            const LIMIT: u64 = 32 * 1024 * 1024;
            flate2::read::GzDecoder::new(bytes)
                .take(LIMIT + 1)
                .read_to_string(&mut text)?;
            if text.len() as u64 > LIMIT {
                return Err("expanded matrix exceeds local limit".into());
            }
            let mut lines = text.lines();
            if lines.next() != Some("%%MatrixMarket matrix coordinate real symmetric") {
                return Err("expected real symmetric COO".into());
            }
            let mut rows = lines.filter(|l| !l.starts_with('%'));
            let shape: Vec<usize> = rows
                .next()
                .ok_or("dimensions")?
                .split_whitespace()
                .map(str::parse)
                .collect::<std::result::Result<_, _>>()?;
            let mut coords = Vec::new();
            let mut values = Vec::new();
            if shape.len() != 3 || shape[0] != shape[1] {
                return Err("invalid symmetric matrix dimensions".into());
            }
            let cells = shape[0]
                .checked_mul(shape[1])
                .filter(|n| *n <= 1_000_000)
                .ok_or("dense matrix exceeds local limit")?;
            let mut dense = vec![0.; cells];
            for line in rows {
                let f: Vec<_> = line.split_whitespace().collect();
                if f.len() != 3 {
                    return Err("invalid matrix entry".into());
                }
                let r = f[0].parse::<usize>()?;
                let c = f[1].parse::<usize>()?;
                if !(1..=shape[0]).contains(&r) || !(1..=shape[1]).contains(&c) {
                    return Err("matrix index outside bounds".into());
                }
                let v = f[2].parse::<f64>()?;
                coords.push([r, c]);
                values.push(v);
                dense[(r - 1) * shape[1] + c - 1] = v;
                if r != c {
                    coords.push([c, r]);
                    values.push(v);
                    dense[(c - 1) * shape[1] + r - 1] = v;
                }
            }
            let u = unit(
                "as tabulated",
                "structural matrix coefficient; source does not specify a common physical unit",
            );
            out.add("maths/sparse_tensor",json!({"tensor":{"shape":&shape[..2],"coordinates":coords,"values":values,"index_base":1,"duplicate_policy":"reject","implicit_value":0.},"unit":u}));
            out.add("maths/dense_tensor",json!({"tensor":{"shape":&shape[..2],"values":dense,"order":"C"},"axes":["row","column"],"component_meaning":"structural matrix coefficient","unit":u}));
            out.write(source,"compiled","NIST Matrix Market structural engineering matrix; expand the symmetric half-storage exactly.")
        }
        "central_park" => {
            let mut reader = crate::records::Records::new(bytes)?;
            let hdr = &reader.header;
            let col = |s| hdr.iter().position(|h| h == s).ok_or("missing GHCN column");
            let (date, precip, attr) = (col("DATE")?, col("PRCP")?, col("PRCP_ATTRIBUTES")?);
            while let Some(r) = reader.next()? {
                if r[date].as_str() < "1991-01-01"
                    || r[date].as_str() >= "2021-01-01"
                    || r[precip].trim().is_empty()
                {
                    continue;
                }
                let flags = r[attr].split(',').collect::<Vec<_>>();
                if !flags.get(1).is_some_and(|f| f.is_empty()) {
                    continue;
                }
                let day = NaiveDate::parse_from_str(&r[date], "%Y-%m-%d")?;
                out.add("meteorology/precipitation_accumulation",json!({"location":"USW00094728","start":time(day,"GHCN station reporting day"),"end":time(day+Days::new(1),"GHCN station reporting day"),"amount_mm":r[precip].trim().parse::<f64>()?/10.,"trace":flags.first()==Some(&"T"),"quality":{"code":"unflagged","meaning":"no upstream GHCN quality flag"}}));
            }
            out.write(source,"measured","Central Park daily precipitation, 1991–2020. Intervals label reporting days; trace precipitation retained separately.")
        }
        "silicon" => {
            let source_data: V = sciforge_hub::api::read_yaml(bytes)?;
            let table = source_data["DATA"][0]["data"]
                .as_str()
                .ok_or("tabulated nk data")?;
            for line in table.lines().filter(|l| !l.trim().is_empty()) {
                let p = line
                    .split_whitespace()
                    .map(str::parse::<f64>)
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                if p.len() != 3 {
                    return Err("invalid optical constants".into());
                }
                out.add("physics/optical_material",json!({"material":"intrinsic crystalline silicon","wavelength":q(p[0],"um","vacuum wavelength"),"refractive_index":p[1],"extinction_coefficient":p[2],"temperature":q(300.,"K","temperature"),"sign_convention":"n + i k, exp(-i omega t); k for band-to-band absorption"}));
            }
            out.write(
                source,
                "compiled",
                "Green (2008), self-consistent intrinsic silicon optical constants at 300 K.",
            )
        }
        _ => Err(format!("unmapped source {source}").into()),
    }
}

pub fn import(schemas: &mut crate::schema::Schemas, snapshots: &Path, output: &Path) -> Result<()> {
    let sources: V = sciforge_hub::api::document::from_reader(fs::File::open(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("references/upstream.json"),
    )?)?;
    let mut collection = Collection {
        repository: schemas,
        output: output.to_owned(),
        rows: BTreeMap::new(),
        sources: sources.clone(),
        published: json!({"schema_version":1,"datasets":[]}),
    };
    for (source, metadata) in sources.as_object().ok_or("invalid registry")? {
        if !source
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Err("invalid source name".into());
        }
        let file = fs::File::open(snapshots.join(source))?;
        if file.metadata()?.len() > 32 * 1024 * 1024 {
            return Err("snapshot exceeds 32 MiB offline limit".into());
        }
        let mut bytes = Vec::new();
        file.take(32 * 1024 * 1024 + 1).read_to_end(&mut bytes)?;
        let actual = if let Some(field) = metadata["hash_json_field"].as_str() {
            digest(sciforge_hub::api::document::raw_member(&bytes, field)?)
        } else {
            digest(&bytes)
        };
        if metadata["sha256"] != actual {
            return Err(format!("snapshot mismatch: {source}").into());
        }
        build(source, &bytes, &mut collection)?;
    }
    fs::write(
        output.join("catalogue.json"),
        sciforge_hub::api::document::to_vec_pretty(&collection.published)?,
    )?;
    Ok(())
}
