<p align="center">
  <img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"/>
</p>

# SciForge · sciforge-automotive

[Homepage](https://rayanmorel381-beep.github.io/Sciforge/) · [Repository](https://github.com/rayanmorel381-beep/Sciforge) · [Documentation](https://docs.rs/sciforge-automotive/0.0.5/)

## Overview

Organizes road vehicles into `bikes`, `cars`, `motorbikes` and `trucks`.

Use this crate for a vehicle assembly. Shared part definitions are published in `sciforge-components`.

## Installation

```toml
[dependencies]
sciforge-automotive = "0.0.5"
```

[Versioned API documentation](https://docs.rs/sciforge-automotive/0.0.5/sciforge_automotive/)

## Modules

[`bikes`](https://docs.rs/sciforge-automotive/0.0.5/sciforge_automotive/bikes/) · [`cars`](https://docs.rs/sciforge-automotive/0.0.5/sciforge_automotive/cars/) · [`motorbikes`](https://docs.rs/sciforge-automotive/0.0.5/sciforge_automotive/motorbikes/) · [`trucks`](https://docs.rs/sciforge-automotive/0.0.5/sciforge_automotive/trucks/)

## Building and testing

From the SciForge checkout, run the package tests and build its API documentation for the host platform.

```sh
host=$(rustc -vV | sed -n "s/^host: //p")
cargo test --locked -p sciforge-automotive --target "$host"
cargo doc --locked -p sciforge-automotive --no-deps --target "$host"
```

## Contributing and license

See the [contribution guide](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/Contributing.md), [changelog](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/ChangeLog.md) and [license for this version](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/LICENSE).

## Source guide

| Module | Selected entry points |
|---|---|
| [`cars`](src/cars/mod.rs) | `blocs`, `fastback`, `hypercar`, `pickup`, `sedan`, `supercar` |

## Direct dependencies

`sciforge-hub`, `sciforge-core`, `sciforge-components`.

[SciForge license](../../LICENSE)
