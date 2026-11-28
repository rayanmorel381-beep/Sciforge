<p align="center">
  <img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"/>
</p>

# SciForge · sciforge-benchmark

[Homepage](https://rayanmorel381-beep.github.io/Sciforge/) · [Repository](https://github.com/rayanmorel381-beep/Sciforge) · [Documentation](https://docs.rs/sciforge-benchmark/0.0.5/)

## Overview

Measures scientific workloads and encodes, decodes and exports benchmark metrics.

Use `engine` to collect metrics, `encode` and `decode` for binary records, and `export` or `report` to present results.

## Installation

```toml
[dependencies]
sciforge-benchmark = "0.0.5"
```

[Versioned API documentation](https://docs.rs/sciforge-benchmark/0.0.5/sciforge_benchmark/)

## Modules

[`decode`](https://docs.rs/sciforge-benchmark/0.0.5/sciforge_benchmark/decode/) · [`encode`](https://docs.rs/sciforge-benchmark/0.0.5/sciforge_benchmark/encode/) · [`engine`](https://docs.rs/sciforge-benchmark/0.0.5/sciforge_benchmark/engine/) · [`export`](https://docs.rs/sciforge-benchmark/0.0.5/sciforge_benchmark/export/) · [`report`](https://docs.rs/sciforge-benchmark/0.0.5/sciforge_benchmark/report/) · [`simulation`](https://docs.rs/sciforge-benchmark/0.0.5/sciforge_benchmark/simulation/)

## Building and testing

From the SciForge checkout, run the package tests and build its API documentation for the host platform.

```sh
host=$(rustc -vV | sed -n "s/^host: //p")
cargo test --locked -p sciforge-benchmark --target "$host"
cargo doc --locked -p sciforge-benchmark --no-deps --target "$host"
```

## Contributing and license

See the [contribution guide](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/Contributing.md), [changelog](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/ChangeLog.md) and [license for this version](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/LICENSE).

## Source guide

| Module | Selected entry points |
|---|---|
| [`decode`](src/decode/mod.rs) | `decode` |
| [`encode`](src/encode/mod.rs) | `encoded_size`, `encode` |
| [`export`](src/export/mod.rs) | `PTABLE_CATS`, `GroupStats`, `compute_group_stats`, `capitalize_first`, `Entry`, `ExportSummary`, `export` |
| [`report`](src/report/mod.rs) | `BenchmarkReport`, `generate`, `sanitize_filename` |
| [`simulation`](src/simulation/mod.rs) | `run`, `run_headless` |

## Direct dependencies

`sciforge-parser`.

[SciForge license](../../LICENSE)
