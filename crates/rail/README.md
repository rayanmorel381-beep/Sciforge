<p align="center">
  <img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"/>
</p>

# SciForge · sciforge-rail

[Homepage](https://rayanmorel381-beep.github.io/Sciforge/) · [Repository](https://github.com/rayanmorel381-beep/Sciforge) · [Documentation](https://docs.rs/sciforge-rail/0.0.5/)

## Overview

Reserves the railway domain within the SciForge workspace. The library entry point in 0.0.5 currently exports no public modules.

The package can be included in a workspace dependency graph. There is no railway API to invoke in this version.

## Installation

```toml
[dependencies]
sciforge-rail = "0.0.5"
```

[Versioned API documentation](https://docs.rs/sciforge-rail/0.0.5/sciforge_rail/)

## Building and testing

From the SciForge checkout, run the package tests and build its API documentation for the host platform.

```sh
host=$(rustc -vV | sed -n "s/^host: //p")
cargo test --locked -p sciforge-rail --target "$host"
cargo doc --locked -p sciforge-rail --no-deps --target "$host"
```

## Contributing and license

See the [contribution guide](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/Contributing.md), [changelog](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/ChangeLog.md) and [license for this version](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/LICENSE).

## Direct dependencies

`sciforge-hub`, `sciforge-core`.

[SciForge license](../../LICENSE)
