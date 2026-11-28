<p align="center">
  <img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"/>
</p>

# SciForge · sciforge-aeronaval

[Homepage](https://rayanmorel381-beep.github.io/Sciforge/) · [Repository](https://github.com/rayanmorel381-beep/Sciforge) · [Documentation](https://docs.rs/sciforge-aeronaval/0.0.5/)

## Overview

Models aircraft, spacecraft and watercraft in the `air`, `space` and `water` modules.

Use the module for the operating environment before selecting a vehicle family.

## Installation

```toml
[dependencies]
sciforge-aeronaval = "0.0.5"
```

[Versioned API documentation](https://docs.rs/sciforge-aeronaval/0.0.5/sciforge_aeronaval/)

## Modules

[`air`](https://docs.rs/sciforge-aeronaval/0.0.5/sciforge_aeronaval/air/) · [`space`](https://docs.rs/sciforge-aeronaval/0.0.5/sciforge_aeronaval/space/) · [`water`](https://docs.rs/sciforge-aeronaval/0.0.5/sciforge_aeronaval/water/)

## Building and testing

From the SciForge checkout, run the package tests and build its API documentation for the host platform.

```sh
host=$(rustc -vV | sed -n "s/^host: //p")
cargo test --locked -p sciforge-aeronaval --target "$host"
cargo doc --locked -p sciforge-aeronaval --no-deps --target "$host"
```

## Contributing and license

See the [contribution guide](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/Contributing.md), [changelog](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/ChangeLog.md) and [license for this version](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/LICENSE).

## Source guide

| Module | Selected entry points |
|---|---|
| [`air`](src/air/mod.rs) | `blocs`, `drones`, `planes` |
| [`space`](src/space/mod.rs) | `launchers`, `probes`, `rockets`, `stations` |
| [`water`](src/water/mod.rs) | `boats`, `gliders`, `jetskis` |

## Direct dependencies

`sciforge-hub`, `sciforge-core`, `sciforge-components`.

[SciForge license](../../LICENSE)
