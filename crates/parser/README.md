<p align="center">
  <img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"/>
</p>

# SciForge · sciforge-parser

[Homepage](https://rayanmorel381-beep.github.io/Sciforge/) · [Repository](https://github.com/rayanmorel381-beep/Sciforge) · [Documentation](https://docs.rs/sciforge-parser/0.0.5/)

## Overview

Parses CSV, HTML, JSON, Markdown, TOML and YAML without external crates.

For example, `sciforge_parser::json::parse_json(br#"{"samples":3}"#)` validates a JSON document and returns the parsed top-level value.

## Installation

```toml
[dependencies]
sciforge-parser = "0.0.5"
```

[Versioned API documentation](https://docs.rs/sciforge-parser/0.0.5/sciforge_parser/)

## Modules

[`csv`](https://docs.rs/sciforge-parser/0.0.5/sciforge_parser/csv/) · [`html`](https://docs.rs/sciforge-parser/0.0.5/sciforge_parser/html/) · [`json`](https://docs.rs/sciforge-parser/0.0.5/sciforge_parser/json/) · [`markdown`](https://docs.rs/sciforge-parser/0.0.5/sciforge_parser/markdown/) · [`toml`](https://docs.rs/sciforge-parser/0.0.5/sciforge_parser/toml/) · [`yaml`](https://docs.rs/sciforge-parser/0.0.5/sciforge_parser/yaml/)

## Building and testing

From the SciForge checkout, run the package tests and build its API documentation for the host platform.

```sh
host=$(rustc -vV | sed -n "s/^host: //p")
cargo test --locked -p sciforge-parser --target "$host"
cargo doc --locked -p sciforge-parser --no-deps --target "$host"
```

## Contributing and license

See the [contribution guide](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/Contributing.md), [changelog](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/ChangeLog.md) and [license for this version](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/LICENSE).

## Source guide

| Module | Selected entry points |
|---|---|
| [`csv`](src/csv/mod.rs) | `parser`, `writer` |
| [`html`](src/html/mod.rs) | `writer` |
| [`json`](src/json/mod.rs) | `writer` |
| [`markdown`](src/markdown/mod.rs) | `writer` |
| [`toml`](src/toml/mod.rs) | `writer` |
| [`yaml`](src/yaml/mod.rs) | `writer` |

[SciForge license](../../LICENSE)
