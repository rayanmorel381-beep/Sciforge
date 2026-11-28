<p align="center">
  <img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"/>
</p>

# SciForge · sciforge-heavy

[Homepage](https://rayanmorel381-beep.github.io/Sciforge/) · [Repository](https://github.com/rayanmorel381-beep/Sciforge) · [Documentation](https://docs.rs/sciforge-heavy/0.0.5/)

## Overview

Models industrial machinery for agriculture, construction, mining and port operations.

Start with the corresponding industry module to find its equipment and assemblies.

## Installation

```toml
[dependencies]
sciforge-heavy = "0.0.5"
```

[Versioned API documentation](https://docs.rs/sciforge-heavy/0.0.5/sciforge_heavy/)

## Modules

[`agriculture`](https://docs.rs/sciforge-heavy/0.0.5/sciforge_heavy/agriculture/) · [`construction`](https://docs.rs/sciforge-heavy/0.0.5/sciforge_heavy/construction/) · [`mining`](https://docs.rs/sciforge-heavy/0.0.5/sciforge_heavy/mining/) · [`port`](https://docs.rs/sciforge-heavy/0.0.5/sciforge_heavy/port/)

## Building and testing

From the SciForge checkout, run the package tests and build its API documentation for the host platform.

```sh
host=$(rustc -vV | sed -n "s/^host: //p")
cargo test --locked -p sciforge-heavy --target "$host"
cargo doc --locked -p sciforge-heavy --no-deps --target "$host"
```

## Contributing and license

See the [contribution guide](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/Contributing.md), [changelog](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/ChangeLog.md) and [license for this version](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/LICENSE).

## Source guide

| Module | Selected entry points |
|---|---|
| [`agriculture`](src/agriculture/mod.rs) | `blocs`, `harvesters`, `implements`, `sprayers`, `tractors` |
| [`construction`](src/construction/mod.rs) | `blocs`, `bulldozers`, `cranes`, `excavators`, `loaders` |
| [`mining`](src/mining/mod.rs) | `blocs`, `crushers`, `drills`, `haul_trucks`, `shovels` |
| [`port`](src/port/mod.rs) | `blocs`, `container_handlers`, `reach_stackers`, `straddle_carriers`, `terminal_tractors` |

## Direct dependencies

`sciforge-hub`, `sciforge-core`, `sciforge-components`.

[SciForge license](../../LICENSE)
