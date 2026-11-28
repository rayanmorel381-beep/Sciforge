<p align="center">
  <img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"/>
</p>

# SciForge · sciforge-core

[Homepage](https://rayanmorel381-beep.github.io/Sciforge/) · [Repository](https://github.com/rayanmorel381-beep/Sciforge) · [Documentation](https://docs.rs/sciforge-core/0.0.5/)

## Overview

Provides the engineering modules shared by the vehicle and component crates, including mechanics, acoustics, optics and electronics.

For the scientific domain APIs such as astronomy and geology, use `sciforge-lib`.

## Installation

```toml
[dependencies]
sciforge-core = "0.0.5"
```

[Versioned API documentation](https://docs.rs/sciforge-core/0.0.5/sciforge_core/)

## Modules

[`acoustics`](https://docs.rs/sciforge-core/0.0.5/sciforge_core/acoustics/) · [`dynamics`](https://docs.rs/sciforge-core/0.0.5/sciforge_core/dynamics/) · [`electronics`](https://docs.rs/sciforge-core/0.0.5/sciforge_core/electronics/) · [`lubrications`](https://docs.rs/sciforge-core/0.0.5/sciforge_core/lubrications/) · [`mechanics`](https://docs.rs/sciforge-core/0.0.5/sciforge_core/mechanics/) · [`moleculars`](https://docs.rs/sciforge-core/0.0.5/sciforge_core/moleculars/) · [`optics`](https://docs.rs/sciforge-core/0.0.5/sciforge_core/optics/) · [`quantum`](https://docs.rs/sciforge-core/0.0.5/sciforge_core/quantum/)

## Building and testing

From the SciForge checkout, run the package tests and build its API documentation for the host platform.

```sh
host=$(rustc -vV | sed -n "s/^host: //p")
cargo test --locked -p sciforge-core --target "$host"
cargo doc --locked -p sciforge-core --no-deps --target "$host"
```

## Contributing and license

See the [contribution guide](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/Contributing.md), [changelog](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/ChangeLog.md) and [license for this version](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/LICENSE).

## Source guide

| Module | Selected entry points |
|---|---|
| [`acoustics`](src/acoustics/mod.rs) | `absorption`, `doppler`, `propagation`, `resonance` |
| [`dynamics`](src/dynamics/mod.rs) | `electro`, `thermo` |
| [`electronics`](src/electronics/mod.rs) | `components`, `devices`, `dielectric`, `gas`, `liquid`, `magnetic`, `material`, `semiconductor` |
| [`lubrications`](src/lubrications/mod.rs) | `ehl`, `greases`, `hydrodynamic`, `interface`, `properties`, `GreaseFamily`, `Grease` |
| [`mechanics`](src/mechanics/mod.rs) | `fluid`, `solid` |
| [`moleculars`](src/moleculars/mod.rs) | `gases`, `liquids`, `solids` |
| [`optics`](src/optics/mod.rs) | `absorption`, `birefringence`, `dispersion`, `electro_optic`, `fiber`, `gas`, `interfaces`, `laser` |
| [`quantum`](src/quantum/mod.rs) | `atom`, `entanglement`, `gates`, `oscillator`, `qubit`, `spin`, `tunneling`, `well` |

## Direct dependencies

`sciforge-hub`.

[SciForge license](../../LICENSE)
