//! Replay one Hub miniSEED operation. Standard output contains little-endian f64 samples.
use sciforge_hub::engine::experience::{
    experiment::{DomainType, Experiment, ParameterValue},
    runner::{ExperimentRunner, RunOutput},
};
use std::io::{self, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [operation, path] = args.as_slice() else {
        return Err("expected operation and miniSEED file".into());
    };
    let name = operation.to_str().ok_or("invalid operation name")?;
    if !matches!(name, "miniseed_samples" | "miniseed_v2_samples") {
        return Err("expected a miniSEED sample operation".into());
    }
    let data = std::fs::read(path)?;
    let request = Experiment::new(DomainType::Geology, name).param(
        "bytes",
        ParameterValue::IntVector(data.into_iter().map(usize::from).collect()),
    );
    let RunOutput::Matrix(records) = ExperimentRunner.run(&request)? else {
        return Err("expected sample records".into());
    };
    let mut output = io::BufWriter::new(io::stdout().lock());
    for sample in records.into_iter().flatten() {
        output.write_all(&sample.to_le_bytes())?;
    }
    output.flush()?;
    Ok(())
}
