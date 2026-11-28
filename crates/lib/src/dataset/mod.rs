//! Comparison and journal for scientific results checked against dataset references.
#[cfg(feature = "dataset")]
mod http;
#[cfg(feature = "dataset")]
mod integrity;
#[cfg(feature = "dataset")]
pub use http::{ResourceProvider, install_resource_provider, open_resource, read_resource};
#[cfg(feature = "dataset")]
pub use integrity::sha256_hex;

use std::io::{self, Write};

pub fn verify_value(actual: f64, expected: f64, tolerance: f64) -> io::Result<()> {
    if actual.is_finite() && expected.is_finite() && tolerance.is_finite()
        && tolerance >= 0.0 && (actual - expected).abs() <= tolerance {
        return Ok(());
    }
    Err(io::Error::new(io::ErrorKind::InvalidData,
        format!("dataset reference mismatch: actual={actual} expected={expected} tolerance={tolerance}")))
}

pub fn log_profile(mut output: impl Write, profile: &str, rows: usize, status: &str) -> io::Result<()> {
    writeln!(output, "profile={profile:?} rows={rows} reference_status={status:?}")
}
