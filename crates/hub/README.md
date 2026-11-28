<p align="center">
  <img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"/>
</p>

# SciForge · sciforge-hub

[Homepage](https://rayanmorel381-beep.github.io/Sciforge/) · [Repository](https://github.com/rayanmorel381-beep/Sciforge) · [Documentation](https://docs.rs/sciforge-hub/0.0.5/)

## Overview

Routes named scientific experiments to the selected SciForge domains and returns typed results.

Enable the Cargo feature for each domain you use. The default feature set is empty. For example, `maths` enables the mathematics dispatcher and `full` enables all domain and cross-domain routes.

## Installation

```toml
[dependencies]
sciforge-hub = { version = "0.0.5", features = ["maths"] }
```

[Versioned API documentation](https://docs.rs/sciforge-hub/0.0.5/sciforge_hub/)

## Modules

[`api`](https://docs.rs/sciforge-hub/0.0.5/sciforge_hub/api/) · [`domain`](https://docs.rs/sciforge-hub/0.0.5/sciforge_hub/domain/) · [`engine`](https://docs.rs/sciforge-hub/0.0.5/sciforge_hub/engine/) · [`prelude`](https://docs.rs/sciforge-hub/0.0.5/sciforge_hub/prelude/) · [`tools`](https://docs.rs/sciforge-hub/0.0.5/sciforge_hub/tools/)

## Cargo features

| Feature | Enables |
|---|---|
| `default` | No additional features |
| `full` | `astronomy`, `biology`, `chemistry`, `geology`, `maths`, `meteorology`, `physics`, `astrobiology`, `astrochemistry`, `astrophysics`, `atmospheric_chemistry`, `atmospheric_physics`, `biochemistry`, `biomathematics`, `biophysics`, `geochemistry`, `geophysics`, `mathematical_physics`, `planetary_geology` |
| `astronomy` | `sciforge-lib/astronomy` |
| `biology` | `sciforge-lib/biology` |
| `chemistry` | `sciforge-lib/chemistry` |
| `geology` | `sciforge-lib/geology` |
| `maths` | `sciforge-lib/maths` |
| `meteorology` | `sciforge-lib/meteorology` |
| `physics` | `sciforge-lib/physics`, `maths` |
| `astrobiology` | `cross_domain`, `astronomy`, `biology` |
| `astrochemistry` | `cross_domain`, `astronomy`, `chemistry` |
| `astrophysics` | `cross_domain`, `astronomy`, `physics` |
| `atmospheric_chemistry` | `cross_domain`, `meteorology`, `chemistry` |
| `atmospheric_physics` | `cross_domain`, `meteorology`, `physics` |
| `biochemistry` | `cross_domain`, `biology`, `chemistry` |
| `biomathematics` | `cross_domain`, `biology`, `maths` |
| `biophysics` | `cross_domain`, `biology`, `physics` |
| `geochemistry` | `cross_domain`, `geology`, `chemistry` |
| `geophysics` | `cross_domain`, `geology`, `physics` |
| `mathematical_physics` | `cross_domain`, `maths`, `physics` |
| `planetary_geology` | `cross_domain`, `astronomy`, `geology` |
| `cross_domain` | No additional features |

## Building and testing

From the SciForge checkout, run the package tests and build its API documentation for the host platform.

```sh
host=$(rustc -vV | sed -n "s/^host: //p")
cargo test --locked -p sciforge-hub --target "$host"
cargo doc --locked -p sciforge-hub --no-deps --target "$host"
```

## Contributing and license

See the [contribution guide](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/Contributing.md), [changelog](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/ChangeLog.md) and [license for this version](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/LICENSE).

## Source guide

| Module | Selected entry points |
|---|---|
| [`api`](src/api/mod.rs) | `cli`, `dto`, `http`, `routes` |
| [`domain`](src/domain/mod.rs) | `astronomy`, `biology`, `chemistry`, `common`, `cross_domain`, `geology`, `maths`, `meteorology` |
| [`engine`](src/engine/mod.rs) | `campaign`, `dispatch`, `experience`, `pipeline`, `query`, `simulation`, `worker` |
| [`prelude`](src/prelude.rs) | `physics_scalar` |
| [`tools`](src/tools/mod.rs) | `arena`, `benchmark`, `config`, `deterministic`, `logger`, `metrics`, `profiler`, `utils` |

## Direct dependencies

`sciforge-lib`, `sciforge-parser`, `sciforge-benchmark`.

[SciForge license](../../LICENSE)
