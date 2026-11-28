//! REST / CLI interface layer.
//!
//! Provides HTTP and command-line adapters that accept user input,
//! route it through the engine, and return structured results.

/// Command-line interface adapter.
pub mod cli;
/// Data transfer objects (request/response payloads).
pub mod dto;
/// HTTP server adapter.
pub mod http;
mod json;
/// Domain-agnostic routing: parses domain + function + params, dispatches to the engine..
pub mod routes;

pub use sciforge_parser::csv::{CsvParser, write_csv};
pub use sciforge_parser::json::{document, schema};

/// Decode YAML into the document type used by the hub.
pub fn read_yaml(bytes: &[u8]) -> Result<document::Value, String> {
    sciforge_parser::yaml::document::parse(bytes)
}
