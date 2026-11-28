<p align="center">
  <img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"/>
</p>

# SciForge · sciforge-components

[Homepage](https://rayanmorel381-beep.github.io/Sciforge/) · [Repository](https://github.com/rayanmorel381-beep/Sciforge) · [Documentation](https://docs.rs/sciforge-components/0.0.5/)

## Overview

Defines the parts used by the vehicle crates, including brakes, cooling, drivetrains, electrical systems and frames.

Import component definitions directly when you need a part independently of a complete vehicle.

## Installation

```toml
[dependencies]
sciforge-components = "0.0.5"
```

[Versioned API documentation](https://docs.rs/sciforge-components/0.0.5/sciforge_components/)

## Modules

[`body`](https://docs.rs/sciforge-components/0.0.5/sciforge_components/body/) · [`brakes`](https://docs.rs/sciforge-components/0.0.5/sciforge_components/brakes/) · [`cooling`](https://docs.rs/sciforge-components/0.0.5/sciforge_components/cooling/) · [`drivetrain`](https://docs.rs/sciforge-components/0.0.5/sciforge_components/drivetrain/) · [`electrical`](https://docs.rs/sciforge-components/0.0.5/sciforge_components/electrical/) · [`exhaust`](https://docs.rs/sciforge-components/0.0.5/sciforge_components/exhaust/) · [`frames`](https://docs.rs/sciforge-components/0.0.5/sciforge_components/frames/) · [`fuel`](https://docs.rs/sciforge-components/0.0.5/sciforge_components/fuel/) · [`hvac`](https://docs.rs/sciforge-components/0.0.5/sciforge_components/hvac/) · [`lights`](https://docs.rs/sciforge-components/0.0.5/sciforge_components/lights/) · [`powertrain`](https://docs.rs/sciforge-components/0.0.5/sciforge_components/powertrain/) · [`safety`](https://docs.rs/sciforge-components/0.0.5/sciforge_components/safety/) · [`seats`](https://docs.rs/sciforge-components/0.0.5/sciforge_components/seats/) · [`sounds`](https://docs.rs/sciforge-components/0.0.5/sciforge_components/sounds/) · [`steering`](https://docs.rs/sciforge-components/0.0.5/sciforge_components/steering/) · [`suspensions`](https://docs.rs/sciforge-components/0.0.5/sciforge_components/suspensions/) · [`towing`](https://docs.rs/sciforge-components/0.0.5/sciforge_components/towing/) · [`wheels`](https://docs.rs/sciforge-components/0.0.5/sciforge_components/wheels/)

## Building and testing

From the SciForge checkout, run the package tests and build its API documentation for the host platform.

```sh
host=$(rustc -vV | sed -n "s/^host: //p")
cargo test --locked -p sciforge-components --target "$host"
cargo doc --locked -p sciforge-components --no-deps --target "$host"
```

## Contributing and license

See the [contribution guide](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/Contributing.md), [changelog](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/ChangeLog.md) and [license for this version](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/LICENSE).

## Source guide

| Module | Selected entry points |
|---|---|
| [`body`](src/body/mod.rs) | `aerodynamics`, `glazing`, `panels` |
| [`brakes`](src/brakes/mod.rs) | `disc`, `drum_brake`, `systems` |
| [`cooling`](src/cooling/mod.rs) | `intercooler`, `oil_cooler`, `radiator` |
| [`drivetrain`](src/drivetrain/mod.rs) | `bottom_bracket`, `cassette`, `chain`, `crankset`, `derailleur`, `pedal` |
| [`electrical`](src/electrical/mod.rs) | `alternator`, `battery`, `ecu`, `fuse_box`, `starter` |
| [`exhaust`](src/exhaust/mod.rs) | `catalyst`, `dpf`, `muffler` |
| [`frames`](src/frames/mod.rs) | `chassis`, `monocoque`, `motorcycle`, `Frame` |
| [`fuel`](src/fuel/mod.rs) | `pump`, `tank` |
| [`hvac`](src/hvac/mod.rs) | `compressor`, `heater`, `ventilation` |
| [`lights`](src/lights/mod.rs) | `indoor`, `outdoor` |
| [`powertrain`](src/powertrain/mod.rs) | `engines`, `propulsion`, `transmissions` |
| [`safety`](src/safety/mod.rs) | `airbag`, `crumple_zone`, `seatbelt` |
| [`seats`](src/seats/mod.rs) | `bench`, `comfort`, `sport` |
| [`sounds`](src/sounds/mod.rs) | `acoustics`, `runtime`, `LayoutKind`, `VoiceLoudness` |
| [`steering`](src/steering/mod.rs) | `column`, `rack`, `wheel` |
| [`suspensions`](src/suspensions/mod.rs) | `components`, `dependent`, `independent`, `motorcycle`, `Suspension` |
| [`towing`](src/towing/mod.rs) | `ball_hitch`, `fifth_wheel`, `pintle` |
| [`wheels`](src/wheels/mod.rs) | `rims`, `tires`, `valves` |

## Direct dependencies

`sciforge-hub`, `sciforge-core`.

[SciForge license](../../LICENSE)
