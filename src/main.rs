mod diagnostic;
mod lineage;
mod astronomy;
mod biology;
mod chemistry;
mod command;
mod coverage;
mod ephemeris_reference;
mod generate;
mod geology;
mod headers;
mod import;
mod maths;
mod meteorology;
mod physics;
mod profile_checks;
mod public_controls;
mod public_records;
mod observation_replay;
mod records;
mod reference;
mod schema;
mod source_discrepancy;
mod sources;
mod time_reference;
mod verify;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn main() -> Result<()> {
    command::run(&std::env::args_os().skip(1).collect::<Vec<_>>())
}
