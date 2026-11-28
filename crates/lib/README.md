<p align="center">
  <img src="https://raw.githubusercontent.com/rayanmorel381-beep/Sciforge/main/Sciforge.png" alt="SciForge" width="200"/>
</p>

# SciForge · sciforge-lib

[Homepage](https://rayanmorel381-beep.github.io/Sciforge/) · [Repository](https://github.com/rayanmorel381-beep/Sciforge) · [Documentation](https://docs.rs/sciforge-lib/0.0.5/)

## Overview

Each Cargo feature exposes the corresponding domain under `sciforge_lib`. The examples in this crate run offline, print their inputs or results, and check them against the references below.

## Run one domain

From the SciForge checkout, on Linux x86-64:

```sh
cargo +stable run --locked -p sciforge-lib --no-default-features --features geology --example geology --target x86_64-unknown-linux-gnu
```

Choose a domain with `--features` and a program from either table with `--example`. On another platform use the host triple shown by `rustc -vV`. Specifying the host overrides the repository's multi-target build configuration for this executable.

## Public paths in 0.0.5

Use the domain paths in the table for these workflows. The compatibility check covers the public Rust API, including existing re-exports. A change of path or function signature to the documented API should preserve the previous entry point. The examples also compile and run with default features disabled, so a domain's documented workflow remains usable with its own feature.

`constants` is always available. The default `full` feature enables all seven domains. `physics` enables `maths`. Both `geology` and `meteorology` expose `sciforge_lib::spatial::{Grid, Sample}` for planar coordinates. Biomechanics lives at `sciforge_lib::biology::biomechanics`, including `gait`, `muscle_mechanics` and `skeletal`.

| Feature and example | Import path under `sciforge_lib` | Inputs, model and checked result |
|---|---|---|
| `astronomy` | `astronomy::transit::{Orbit, Transit}` | Dark spherical planet, spherical star, quadratic limb darkening. The example uses days, radians, a semi-major axis of 8 stellar radii and a planet-to-star radius ratio of 0.15. Normalized flux at day 0.083 is 0.9972136763 with absolute tolerance 2 × 10⁻⁸. |
| `biology` | `biology::enzyme::kinetics::{michaelis_menten, michaelis_menten_competitive}` | Steady-state initial rate with one substrate and a competitive inhibitor. Concentrations and both kinetic constants use mmol/L. At substrate = Km = 2 mmol/L and Vmax = 12 µmol/(L min), the control rate is 6. With inhibitor concentration equal to Ki, apparent Km doubles and the rate is 4. Absolute tolerance 10⁻¹² µmol/(L min). |
| `chemistry` | `chemistry::kinetics::reactor::{Mechanism, Reaction, Species, State}` | Closed, homogeneous, adiabatic batch at constant volume. A → B → C has first-order rates 1 and 2 s⁻¹, initial A = 1 mol/m³, initial temperature 300 K and species heat capacities 20 J/(mol K). At 1 s the reference is 403.169696 K. The implicit step of 0.0002 s gives 403.16407 K, within 0.01 K. |
| `geology` | `geology::kriging::{OrdinaryKriging, Shape, Variogram}` | Three hydraulic heads in metres, planar coordinates in km, isotropic spherical variogram with range 4 km, partial sill 2 m² and nugget 0.2 m². At (1, 0.75) km, the estimate is 7.645584999903429 m and the variance is 1.2467284535066208 m². Absolute tolerance 10⁻¹² in each output unit. |
| `maths` | `maths::signal::periodograms::welch_psd` | Uniform sampling at 64 Hz of a 7 Hz sinusoid with 1 V amplitude and a 3 V offset. Welch uses 64-sample periodic Hann windows, 32-sample overlap and per-window mean removal. Peak at 7 Hz, integrated one-sided density 0.5 V² with absolute tolerance 10⁻¹⁰ V². |
| `meteorology` | `meteorology::analysis::{interpolate, Weight}` | Single-pass Cressman interpolation of temperatures on a plane, coordinates and radius in km. At distances 0 and 1 km with a 2 km radius, the weights are 1 and 0.6. Readings of 10 and 20 °C yield 13.75 °C within 10⁻¹² °C. A cell outside the radius of both stations returns `None`. |
| `physics` | `physics::electrodynamics::fdtd::{Current, YeeGrid}` | Two-dimensional TMz Yee grid, vacuum, 1 m spacing, first-order Mur boundaries, Courant factor 0.5. A one-step impressed current sets the central field to 1 V/m. After the second update the adjacent node is 0.25 V/m within 10⁻¹² V/m. The one-cell monitor measures 0.00041475292625 W/m within 10⁻¹⁴ W/m. |

## Additional examples by domain

Each checks an analytical result with absolute tolerance 10⁻¹² in the output unit.

| Cargo example | Reference case |
|---|---|
| `astronomy_tides` | Lunar and solar amplitudes of 0.6 and 0.2 m give ideal spring and neap amplitudes of 0.8 and 0.4 m. |
| `biology_learning` | With a learning rate of 0.5, three reinforced trials close seven eighths of the initial association gap. |
| `chemistry_film` | Steady diffusion across a 0.1 mm film gives a molar flux of 0.00002 mol/(m² s). |
| `geology_plate_motion` | A plate displaced 150 km over 5 million years averages 30 mm/year. |
| `maths_quadrature` | Composite Simpson quadrature integrates x² from 0 to 3 to give 9. |
| `meteorology_wind_stress` | With fixed air density and drag coefficient, doubling wind speed from 10 to 20 m/s raises stress from 0.18 to 0.72 Pa. |
| `physics_convection` | A 2 m² surface with a heat transfer coefficient of 10 W/(m² K) releases 200 W at 10 K above ambient and absorbs 200 W at 10 K below ambient. |

## Further worked examples

These examples check the stated model with relative tolerance 10⁻⁸.

| Cargo example | Application |
|---|---|
| `astronomy_parallax` | A nearby star has an annual parallax of 50 milliarcseconds. |
| `astronomy_photometry` | Infer distance from apparent magnitude 10 and absolute magnitude 5 assuming negligible extinction. |
| `astronomy_rotation` | Find the surface speed at latitude 60 degrees on a rotating sphere of radius 2000 km. |
| `astronomy_redshift` | Estimate the low-speed Doppler redshift of a star receding at 299.792458 km/s. |
| `astronomy_tidal_bulge` | Estimate the surface displacement for a tidal acceleration of one micrometre per second squared and displacement Love number 0.5. |
| `biology_canopy` | Estimate transmitted light under a uniform canopy with optical depth ln(2). |
| `biology_diversity` | Compute Shannon diversity for a census of four equally abundant species. |
| `biology_heterozygosity` | Find the probability that two independently sampled alleles differ at a two-allele locus. |
| `biology_retention` | Evaluate exponential memory retention after one half-life with a three-day time constant. |
| `biology_molecular_motion` | Sum the kinetic energies of two particles with masses 2 and 1 and speeds 3 and 4 in consistent model units. |
| `chemistry_buffer` | Estimate buffer pH for a tenfold molar excess of conjugate base. |
| `chemistry_absorbance` | Predict absorbance in a 1 cm cuvette with molar absorptivity 2000 L/(mol cm) and concentration 0.25 mmol/L. |
| `chemistry_porous_diffusion` | Correct bulk diffusivity for a porous medium with porosity 0.4 and tortuosity factor 2. |
| `chemistry_acid_dilution` | Calculate the pH increase after tenfold dilution of an ideal strong monoprotic acid. |
| `chemistry_diffusion_time` | Estimate the time for a one-dimensional rms diffusion distance of 1 mm. |
| `geology_groundwater` | Compute signed Darcy flux for a hydraulic head decreasing along the flow axis. |
| `geology_crustal_root` | Estimate the compensating crustal root below a 1 km mountain in Airy isostasy. |
| `geology_borehole` | Extrapolate a surface temperature of 12 degrees down a 2 km borehole at 30 K/km. |
| `geology_chamber_pressure` | Estimate the pressure rise when added magma occupies one ten-thousandth of the chamber volume. |
| `geology_streamflow` | Estimate uniform channel velocity with hydraulic radius 1 m and slope 0.0025. |
| `maths_coin_toss` | Find the probability of exactly two heads in four independent fair tosses. |
| `maths_robust_center` | Estimate the centre of five observations including one large outlier. |
| `maths_exponential_integral` | Evaluate the second moment of a unit-rate exponential distribution using weighted quadrature. |
| `maths_polynomial_fit` | Recover the slope of a straight line from three observations. |
| `maths_smoothed_signal` | Track a step input for two samples with smoothing weight one half. |
| `meteorology_humidity` | Estimate relative humidity from actual and saturation vapour pressures measured in hPa. |
| `meteorology_coriolis` | Compute the Coriolis parameter at 30 degrees north. |
| `meteorology_sunlight` | Find direct irradiance after passage through an optical depth of ln(2). |
| `meteorology_rain_index` | Update yesterday's wetness index after 5 mm of rain with daily retention 0.8. |
| `meteorology_ekman` | Estimate vertical ocean velocity from wind stress curl at constant density and Coriolis parameter. |
| `physics_resistor` | Find the current through a 300 ohm resistor supplied with 9 V. |
| `physics_acoustic_doppler` | Predict the tone heard by a stationary listener as a 440 Hz source approaches at 30 m/s. |
| `physics_optical_filter` | Compute light transmitted by an absorbing slab one attenuation half-length thick. |
| `physics_insulation` | Combine two plane insulating layers in series using area-normalized thermal resistance. |
| `physics_photon` | Calculate the energy of a photon of frequency 500 THz. |

## Multi-step workflows

| Cargo example | Application |
|---|---|
| `astronomy_star_flux` | Dilution of radiation from a spherical blackbody. |
| `biology_walking_stride` | From preferred walking speed to stride length. |
| `chemistry_gas_mixture` | Partial pressures after isothermal compression. |
| `geology_soil_conservation` | Annual field-scale soil loss with two cover scenarios. |
| `maths_tensor_sensors` | Transpose a time-by-sensor tensor and retrieve a sensor trace. |
| `meteorology_wind_ocean` | From surface wind to vertically integrated Ekman transport. |
| `physics_fiber_coupling` | Acceptance cone of a step-index optical fibre in two media. |

## Reproduce the independent references

- **Astronomy.** In batman, set mid-transit time to zero, period 4 days, radius ratio 0.15, scaled semi-major axis 8, inclination 88°, eccentricity 0, periastron argument 90° and quadratic coefficients (0.4, 0.2). Evaluate at days 0, 0.075, 0.083 and 0.090. This circular geometry makes mid-transit coincide with the orbital epoch used by the Rust example. [batman transit models](https://lkreidberg.github.io/batman/docs/html/tutorial.html)
- **Chemistry.** A Cantera 3.2 homogeneous ideal-gas reactor with three equal-molar-mass species gives 403.169696 K. At 300 K the species reference **internal** energies are 4000, 2000 and 0 J/mol. For an ideal-gas reference specified in enthalpy, use h = u + RT and Cp = Cv + R. The analytic first-order solution also gives A = exp(−t) and B = exp(−t) − exp(−2t) in mol/m³ for this initial condition. [Cantera reactor models](https://cantera.org/stable/reference/reactors/index.html)
- **Geology.** Use PyKrige ordinary kriging with coordinates (0,0), (3,0), (1,2), heads 10, 4, 7, and the spherical variogram parameters in the table. Pass the partial sill as `psill`. [PyKrige ordinary kriging](https://geostat-framework.readthedocs.io/projects/pykrige/en/stable/examples/00_ordinary.html)
- **Mathematics.** For the 192 samples in the example, SciPy Welch with `fs=64`, `window="hann"`, `nperseg=64`, `noverlap=32`, constant detrending and density scaling gives its peak at 7 Hz. Sum the density bins and multiply by their 1 Hz spacing to recover the sinusoid's mean square. [SciPy Welch](https://docs.scipy.org/doc/scipy/reference/generated/scipy.signal.welch.html)

Biology and meteorology use the closed-form values shown in the table. For the physics case the discrete Yee update gives adjacent Ez = (c Δt/Δx)² V/m. The monitor averages Ez in space and time and multiplies by −Hy and its 1 m width. These tolerances describe the supplied examples; model error for other physical inputs requires a separate estimate.

## Installation

```toml
[dependencies]
sciforge-lib = "0.0.5"
```

## Modules

[`astronomy`](https://docs.rs/sciforge-lib/0.0.5/sciforge_lib/astronomy/) · [`biology`](https://docs.rs/sciforge-lib/0.0.5/sciforge_lib/biology/) · [`chemistry`](https://docs.rs/sciforge-lib/0.0.5/sciforge_lib/chemistry/) · [`geology`](https://docs.rs/sciforge-lib/0.0.5/sciforge_lib/geology/) · [`maths`](https://docs.rs/sciforge-lib/0.0.5/sciforge_lib/maths/) · [`meteorology`](https://docs.rs/sciforge-lib/0.0.5/sciforge_lib/meteorology/) · [`physics`](https://docs.rs/sciforge-lib/0.0.5/sciforge_lib/physics/) · [`constants`](https://docs.rs/sciforge-lib/0.0.5/sciforge_lib/constants/)

## Cargo features

| Feature | Enables |
|---|---|
| `default` | `full` |
| `full` | `astronomy`, `biology`, `chemistry`, `geology`, `maths`, `meteorology`, `physics` |
| `astronomy` | No additional features |
| `biology` | No additional features |
| `chemistry` | No additional features |
| `geology` | No additional features |
| `maths` | No additional features |
| `meteorology` | No additional features |
| `physics` | `maths` |

## Building and testing

From the SciForge checkout, run the package tests and build its API documentation for the host platform.

```sh
host=$(rustc -vV | sed -n "s/^host: //p")
cargo test --locked -p sciforge-lib --target "$host"
cargo doc --locked -p sciforge-lib --no-deps --target "$host"
```

## Contributing and license

See the [contribution guide](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/Contributing.md), [changelog](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/ChangeLog.md) and [license for this version](https://github.com/rayanmorel381-beep/Sciforge/blob/v0.0.5/LICENSE).

## Source guide

| Module | Selected entry points |
|---|---|
| [`astronomy`](src/astronomy/mod.rs) | `celestial`, `cosmology`, `ephemeris`, `galactic`, `impacts`, `orbits`, `planetary`, `rotation` |
| [`biology`](src/biology/mod.rs) | `aging`, `bioelectricity`, `bioenergetics`, `biogeography`, `bioinformatics`, `biomechanics`, `biophysics`, `biostatistics` |
| [`chemistry`](src/chemistry/mod.rs) | `acid_base`, `analytical`, `colloids`, `computational`, `crystallography`, `electrochemistry`, `environmental`, `equilibrium` |
| [`geology`](src/geology/mod.rs) | `dating`, `drainage`, `erosion`, `fdsn`, `geomorphology`, `glaciology`, `hydrology`, `kriging` |
| [`maths`](src/maths/mod.rs) | `complex`, `fft`, `graph`, `integration`, `interpolation`, `linalg`, `non_euclidean`, `ode` |
| [`meteorology`](src/meteorology/mod.rs) | `analysis`, `atmosphere`, `clouds`, `dynamics`, `observations`, `ocean`, `precipitation`, `radar` |
| [`physics`](src/physics/mod.rs) | `acoustics`, `electrodynamics`, `electronics`, `fluid_mechanics`, `lubrication`, `nuclear`, `optics`, `quantum` |
| [`constants`](src/constants/mod.rs) | `astronomy`, `biology`, `chemistry`, `geology`, `maths`, `meteorology`, `physics` |

[SciForge license](../../LICENSE)
