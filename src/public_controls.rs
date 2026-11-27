//! Public protocol and reference checks on serialized model rows.
//! Empirical differences between different sites are reported separately.
use crate::Result;
use sciforge_hub::api::document::{Value, json};

pub const PALMER_SOURCE: &str = "https://allisonhorst.github.io/palmerpenguins/articles/intro.html";
pub const PALMER_ISLANDS: [(&str, [f64; 3]); 3] = [
    ("Biscoe", [44., 0., 124.]),
    ("Dream", [56., 68., 0.]),
    ("Torgersen", [52., 0., 0.]),
];

pub const PITTSFIELD_SOURCE: &str = "https://www.weather.gov/media/aly/Climate/LCD/PSF/2023/psflcdjun23.pdf";
// Daily WTR in hundredths of an inch. None denotes an explicitly printed
// trace in this complete CF6 table. There are no missing daily readings.
pub const PITTSFIELD_JUNE_2023: [Option<u8>; 30] = [
    Some(0),Some(40),Some(1),Some(0),Some(0),Some(25),None,None,None,Some(0),
    None,None,Some(22),Some(108),Some(6),Some(28),Some(20),Some(2),Some(0),Some(0),
    Some(0),Some(0),Some(13),Some(129),Some(103),Some(76),Some(48),Some(9),Some(0),Some(0),
];
// SCHOTT N-BK7, internal transmittance for 10 mm and 25 mm samples.
pub const BK7_SOURCE: &str = "https://us.shop.schott.com/advanced-optics/en/Optical-Glass/SCHOTT-N-BK7/c/glass-SCHOTT%20N-BK7%C2%AE";
pub const BK7_TRANSMISSION: &[(f64,f64,f64)] = &[
    (2500.,0.665,0.360),(2325.,0.793,0.560),(1970.,0.933,0.840),
    (1530.,0.992,0.980),(1060.,0.999,0.997),(700.,0.998,0.996),
    (660.,0.998,0.994),(620.,0.998,0.994),(580.,0.998,0.995),
    (546.,0.998,0.996),(500.,0.998,0.994),(460.,0.997,0.993),
    (436.,0.997,0.992),(420.,0.997,0.993),(405.,0.997,0.993),
    (400.,0.997,0.992),(390.,0.996,0.989),(380.,0.993,0.983),
    (370.,0.991,0.977),(365.,0.988,0.971),(350.,0.967,0.920),
    (334.,0.905,0.780),(320.,0.770,0.520),(310.,0.574,0.250),
    (300.,0.292,0.050),
];

fn quantity(row: &Value, key: &str, unit: &str) -> Result<f64> {
    let q = &row[key];
    if q["unit"]["symbol"] != unit {
        return Err(format!("{key}: expected {unit}, got {}", q["unit"]["symbol"]).into());
    }
    q["value"]
        .as_f64()
        .ok_or_else(|| format!("{key}: missing numeric value").into())
}
pub fn check(profile: &str, rows: &[Value]) -> Result<Option<Value>> {
    let (scope, source, values) = match profile {
        "geology/radiometric_measurement" => {
            let mut series = Vec::new();
            for (age, expected) in [(5730, 0.5), (11460, 0.25), (17190, 0.125), (22920, 0.0625)] {
                let id = format!("virtual-age-{age}yr");
                let mut matching = rows.iter().filter(|row| row["sample_id"].as_str() == Some(id.as_str()));
                let row = matching.next().ok_or_else(|| format!("{profile}: missing {id}"))?;
                let actual = row["value"].as_f64().ok_or("missing carbon-14 fraction")?;
                if matching.next().is_some() || !actual.is_finite() || (actual - expected).abs() > 1e-14 {
                    return Err(format!("dataset/src/geology.rs: {id}: expected {expected}, generated {actual}").into());
                }
                series.push(json!({"age_years":age,"expected_fraction":expected,"actual_fraction":actual,"difference":actual-expected}));
            }
            ("Published analytical C-14 decay table, four explicit ages, fixed 5730-year half-life; no specimen measurements",
             "https://www.phys.hawaii.edu/~teb/PFFP_radioactivity_reading.pdf",
             json!({"series":series,"absolute_tolerance":1e-14}))
        }
        "physics/acoustic_measurement" | "physics/material_property" => {
            let speeds = [315.8,319.0,322.1,325.2,328.3,331.3,334.3,337.3,340.3,343.2,346.1,349.0,351.9];
            let densities = [1.422,1.394,1.367,1.341,1.316,1.292,1.269,1.247,1.225,1.204,1.184,1.164,1.146];
            let (field, unit, references, last_digit) = if profile.ends_with("material_property") {
                ("value", "kg/m3", densities, 0.001)
            } else {
                ("sound_speed", "m/s", speeds, 0.1)
            };
            let mut series = Vec::new();
            for (celsius, expected) in (-25..=35).step_by(5).zip(references) {
                let kelvin = f64::from(celsius) + 273.15;
                let mut matched = rows.iter().filter(|r| r["temperature"]["value"].as_f64().is_some_and(|t| (t-kelvin).abs()<1e-10));
                let row = matched.next().ok_or_else(|| format!("{profile}: missing {kelvin} K"))?;
                if matched.next().is_some() || quantity(row,"pressure","Pa")? != 101325. || (quantity(row,"temperature","K")?-kelvin).abs()>1e-10 {
                    return Err(format!("{profile}: ambiguous row or wrong conditions at {kelvin} K").into());
                }
                let actual = quantity(row,field,unit)?;
                let delta = actual - expected;
                if !delta.is_finite() || delta.abs() > last_digit {
                    return Err(format!("dataset/src/physics.rs: {profile} at {kelvin} K: {actual} versus {expected} {unit}, difference {delta}").into());
                }
                series.push(json!({"temperature_C":celsius,"expected":expected,"actual":actual,"difference":delta}));
            }
            ("All 13 entries of Table 1.1 at standard atmospheric pressure; comparison allowance one unit of the last printed digit",
             "https://public.websites.umich.edu/~mejn/tsom/chapters/chapter1.pdf",
             json!({"unit":unit,"tolerance":last_digit,"pressure_Pa":101325,"series":series}))
        }
        "chemistry/heat_capacity_curve" | "chemistry/thermochemical_property" => {
            // Every JANAF He-001 temperature within the generated 275–375 K interval.
            let cp = profile.ends_with("heat_capacity_curve");
            let (field, unit, tolerance) = if cp {
                ("heat_capacity", "J/mol/K", 0.0005)
            } else {
                ("value", "J/mol", 0.5)
            };
            let mut checks = Vec::new();
            for (temperature, enthalpy_j_mol) in [(298.15_f64, 0.), (300., 38.), (350., 1078.)] {
                let mut matching = rows.iter().filter(|row| {
                    row["species"] == "He" && row["phase"] == "ideal gas"
                        && row["temperature"]["value"].as_f64().is_some_and(|t| (t - temperature).abs() < 1e-10)
                });
                let row = matching.next().ok_or_else(|| format!("{profile}: missing He at {temperature} K"))?;
                if matching.next().is_some() || (quantity(row, "temperature", "K")? - temperature).abs() >= 1e-10 {
                    return Err(format!("{profile}: ambiguous temperature at {temperature} K").into());
                }
                let actual = quantity(row, field, unit)?;
                let expected = if cp { 20.786 } else { enthalpy_j_mol };
                if !actual.is_finite() || (actual - expected).abs() > tolerance {
                    return Err(format!("dataset/src/chemistry.rs: {profile}, He at {temperature} K: generated {actual}, JANAF {expected} ± {tolerance} {unit}").into());
                }
                checks.push(json!({"temperature_K":temperature,"expected":expected,"generated":actual,"residual":actual-expected}));
            }
            (
                "NIST-JANAF He-001, standard ideal gas at 0.1 MPa; every tabulated temperature in the generated interval; tolerance is half the last published digit",
                "https://janaf.nist.gov/tables/He-001.html",
                json!({"unit":unit,"absolute_tolerance":tolerance,"rows":checks}),
            )
        }
        "biology/abundance_sample" => {
            let (mut plants, mut area) = (0., 0.);
            for row in rows {
                let n = quantity(row, "abundance", "individuals")?;
                let a = quantity(row, "surveyed_extent", "m2")?;
                if a != 1. || n < 0. || n.fract() != 0. {
                    return Err(
                        format!("1 m² census: invalid area {a} or individual count {n}").into(),
                    );
                }
                plants += n;
                area += a;
            }
            (
                "WDNR one-square-metre enumeration protocol; pooled density, not a field census",
                "https://wiatri.net/inventory/rareplants/volunteer/docs/populationSizeEstimation.pdf",
                json!({"plants":plants,"area_m2":area,"density_m2":plants/area}),
            )
        }
        "biology/biodiversity_traits" => {
            let mut diameters = Vec::new();
            for row in rows {
                if row["taxon_id"] != "NCBITaxon:3702" || row["trait"] != "virtual rosette diameter"
                {
                    return Err("rosette diameter: taxon or trait mismatch".into());
                }
                let mm = quantity(row, "value", "m")? * 1000.;
                if mm <= 0. {
                    return Err(format!("invalid rosette diameter {mm} mm").into());
                }
                diameters.push(mm);
            }
            (
                "Arabidopsis identification and diameter in millimetres; growth trajectory and bolting stage unverified",
                "https://arabidopsisunpak.org/wp-content/uploads/2016/07/unPAK-CURE-Phenotype-Measurement-Protocols.pdf",
                json!({"diameters_mm":diameters,"taxon_source":"https://www.ncbi.nlm.nih.gov/Taxonomy/Browser/wwwtax.cgi?id=3702"}),
            )
        }
        "biology/physiological_series" => {
            // Full beats only: the last sample starts the next beat.
            let mut beats = Vec::new();
            for window in rows.chunks_exact(100) {
                let mut high = f64::NEG_INFINITY;
                let mut low = f64::INFINITY;
                for row in window {
                    let p = quantity(row, "value", "mmHg")?;
                    high = high.max(p);
                    low = low.min(p);
                }
                let pulse = high - low;
                if high > 300. || low < 20. || pulse < 20. {
                    return Err(format!("PhysioNet amplitude flags: systolic={high}, diastolic={low}, pulse={pulse} mmHg").into());
                }
                beats.push(json!({"systolic":high,"diastolic":low,"pulse":pulse}));
            }
            if beats.is_empty() {
                return Err("no complete model beat".into());
            }
            (
                "PhysioNet Table 3.2 systolic, diastolic and pulse-pressure rejection criteria per model beat; not clinical validation",
                "https://physionet.org/files/cardiac-output/1.0.0/doc/CO-from-ABP.pdf",
                json!({"beats_mmHg":beats}),
            )
        }
        "geology/drainage_network" => {
            let mut areas = std::collections::BTreeMap::new();
            for row in rows {
                let id = row["reach_id"].as_str().ok_or("reach ID")?;
                if areas
                    .insert(id, quantity(row, "drainage_area", "km2")?)
                    .is_some()
                {
                    return Err("duplicate reach".into());
                }
            }
            for row in rows {
                let upstream = row["upstream"].as_array().ok_or("upstream links")?;
                let mut total = 0.;
                for u in upstream {
                    total += areas
                        .get(u.as_str().ok_or("reach")?)
                        .ok_or("unknown upstream reach")?;
                }
                let area = quantity(row, "drainage_area", "km2")?;
                if area < total || (!upstream.is_empty() && (area - total).abs() > 1e-12) {
                    return Err(format!("junction {}: cumulative area {area}, upstream sum {total} km² (zero local contribution in this model)",row["reach_id"]).into());
                }
            }
            (
                "USGS cumulative upstream area; junction with no intervening drainage in this Y network",
                "https://pubs.usgs.gov/publication/sir20255031/full",
                json!({"reaches":areas.len()}),
            )
        }
        "geology/instrument_response" => {
            let r = rows.first().ok_or("missing response")?;
            let gain = quantity(r, "sensitivity", "count/(m/s)")?;
            if r["input_unit"]["symbol"] != "m/s"
                || r["output_unit"]["symbol"] != "count"
                || gain <= 0.
            {
                return Err("velocity-channel input, output or sensitivity inconsistent".into());
            }
            (
                "FDSN velocity-to-count stage units; model gain has no instrument calibration",
                "https://docs.fdsn.org/projects/stationxml/en/latest/reference.html",
                json!({"gain_count_per_m_s":gain}),
            )
        }
        "geology/stratigraphic_column" => {
            let mut bottom = 0.;
            for row in rows {
                let top = quantity(row, "top", "m")?;
                let base = quantity(row, "bottom", "m")?;
                if top != bottom || base <= top {
                    return Err(format!("depth interval {top}..{base} m after {bottom} m").into());
                }
                bottom = base;
            }
            (
                "Depth below surface and contiguous positive intervals in the modeled complete column; lithology matches and differences at Bond Creek are reported separately",
                "https://pubs.usgs.gov/of/1992/0122/report.pdf",
                json!({"total_thickness_m":bottom}),
            )
        }
        "geology/seismic_station" => {
            let r = rows.first().ok_or("missing station")?;
            let dip = r["dip_deg"].as_f64().ok_or("missing channel dip")?;
            if r["channel"] != "BHZ" || (dip + 90.).abs() > 5. {
                return Err(
                    format!("BHZ positive-up vertical channel: unexpected dip {dip} deg").into(),
                );
            }
            (
                "FDSN Z upward component, within five degrees of vertical; location remains virtual",
                "https://docs.fdsn.org/projects/source-identifiers/en/v1.0/channel-codes.html",
                json!({"dip_deg":dip}),
            )
        }
        "meteorology/station_metadata" => {
            let r = rows.first().ok_or("missing station")?;
            let h = quantity(r, "measurement_height", "m")?;
            if !r["sensors"]
                .as_array()
                .is_some_and(|a| a.iter().any(|v| v == &"horizontal wind"))
                || h != 2.
            {
                return Err(format!(
                    "supplemental wind measurement at {h} m; Mesonet reference 2 m"
                )
                .into());
            }
            (
                "Height of supplemental wind measurement only; primary wind and air temperature heights differ",
                "https://www.mesonet.org/files/materials/mesonet.pdf",
                json!({"model_m":h,"reference_m":2.0}),
            )
        }
        _ => return Ok(None),
    };
    Ok(Some(
        json!({"type":"scoped public control","comparison":scope,"source":source,"values":values}),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_horizontal_bhz_and_wrong_gain_units() {
        assert!(
            check(
                "geology/seismic_station",
                &[json!({"channel":"BHZ","dip_deg":0.0})]
            )
            .is_err()
        );
        assert!(
            check(
                "geology/instrument_response",
                &[json!({"sensitivity":{"value":1.0,"unit":{"symbol":"V"}}})]
            )
            .is_err()
        );
    }
}

/// Published exercises with sufficient numeric inputs to reproduce a distinct case.
pub struct WorkedCase {
    pub profile: &'static str,
    pub description: &'static str,
    pub source: &'static str,
    domain: sciforge_hub::prelude::DomainType,
    operation: &'static str,
    parameters: &'static [(&'static str, f64)],
    unit: &'static str,
    expected: f64,
    tolerance: f64,
}
use sciforge_hub::prelude::DomainType;
// Handbook of Mineralogy, Halite, cell data and powder pattern (angstroms).
// The face-centred cubic reflection indices are inferred from the allowed
// squared lengths 3, 4, 8, 12, 16, 20 and 24. The table supplies the spacings.
const fn halite_peak(description: &'static str, parameters: &'static [(&'static str, f64)], expected: f64) -> WorkedCase {
    WorkedCase {
        profile: "chemistry/crystal_structure",
        description,
        source: "https://www.handbookofmineralogy.org/pdfs/halite.pdf",
        domain: DomainType::Chemistry,
        operation: "interplanar_spacing_cubic",
        parameters,
        unit: "angstrom",
        expected,
        // Maximum absolute comparison error allowed: one unit of the
        // three-decimal powder table, including lattice/sample variation.
        tolerance: 0.001,
    }
}
// The catalogue rounds wavelengths to 0.1 nm and indices to five decimals.
// The tolerance includes the wavelength rounding at the shortest line.
macro_rules! bk7_line {
    ($wavelength_um:literal, $index:literal) => {
        WorkedCase {
            profile: "physics/optical_material",
            description: concat!("N-BK7 refractive index at ", stringify!($wavelength_um), " micrometres"),
            source: "https://us.shop.schott.com/advanced-optics/en/Optical-Glass/SCHOTT-N-BK7/c/glass-SCHOTT%20N-BK7%C2%AE",
            domain: DomainType::Physics,
            operation: "sellmeier",
            parameters: &[("b1", 1.03961212), ("c1_um2", 0.00600069867),
                ("b2", 0.231792344), ("c2_um2", 0.0200179144),
                ("b3", 1.01046945), ("c3_um2", 103.560653),
                ("wavelength_um", $wavelength_um)],
            expected: $index,
            unit: "1",
            tolerance: 0.000025,
        }
    };
}
// Caplow's fully developed channel: inlet mean speed 0.15 m/s, half-gap
// 0.005 m. Reference profile u/U = 1.5*(1-(y/L)^2).
macro_rules! caplow_profile {
    ($label:literal, $y:expr, $expected:expr, $tolerance:expr) => {
        WorkedCase {
            profile: "physics/fluid_flow_field", description: $label,
            source: "https://columbia.edu/cu/gsapp/BT/RESEARCH/Arch-atmos/plates.html",
            domain: DomainType::Physics, operation: "plane_poiseuille_velocity",
            parameters: &[("y",$y),("gap",0.01),("pressure_gradient",-0.324),("viscosity",0.000018)],
            unit: "m/s", expected: $expected, tolerance: $tolerance,
        }
    };
}
macro_rules! hipparcos_distance {
    ($star:literal, $parallax:literal, $distance:literal, $rounding:literal) => {
        WorkedCase {
            profile: "astronomy/astrometric_catalogue",
            description: concat!("Hipparcos parallax distance of ",$star),
            source: "https://cosmos.phy.tufts.edu/~danilo/AST31/Material/Tables.pdf",
            domain: DomainType::Astronomy, operation: "parallax_distance",
            parameters: &[("parallax_arcsec",$parallax)], unit: "pc",
            expected: $distance,
            // Half a printed distance unit plus the maximum effect of rounding
            // the tabulated parallax to five decimal places.
            tolerance: $rounding + 0.000005 / ($parallax * ($parallax - 0.000005)),
        }
    };
}
static WORKED_CASES: &[WorkedCase] = &[
    hipparcos_distance!("Sirius", 0.37921, 2.64, 0.005),
    hipparcos_distance!("Canopus", 0.01043, 95.88, 0.005),
    hipparcos_distance!("Arcturus", 0.08885, 11.26, 0.005),
    hipparcos_distance!("Rigel Kentaurus", 0.74212, 1.35, 0.005),
    hipparcos_distance!("Vega", 0.12893, 7.76, 0.005),
    hipparcos_distance!("Capella", 0.07729, 12.94, 0.005),
    hipparcos_distance!("Rigel", 0.00422, 237.0, 0.5),
    hipparcos_distance!("Procyon", 0.28593, 3.5, 0.005),
    hipparcos_distance!("Betelgeuse", 0.00763, 131.0, 0.5),
    hipparcos_distance!("Achernar", 0.02268, 44.09, 0.005),
    hipparcos_distance!("Hadar", 0.00621, 161.0, 0.5),
    hipparcos_distance!("Altair", 0.19444, 5.14, 0.005),
    hipparcos_distance!("Acrux", 0.01017, 98.33, 0.005),
    hipparcos_distance!("Aldebaran", 0.05009, 19.96, 0.005),
    hipparcos_distance!("Spica", 0.01244, 80.39, 0.005),
    hipparcos_distance!("Antares", 0.00540, 185.0, 0.5),
    hipparcos_distance!("Pollux", 0.09674, 10.34, 0.005),
    hipparcos_distance!("Fomalhaut", 0.13008, 7.69, 0.005),
    hipparcos_distance!("Deneb", 0.00101, 990.0, 0.5),
    hipparcos_distance!("Mimosa", 0.00925, 108.0, 0.5),
    caplow_profile!("Lower wall (no slip)", -0.005, 0., 1e-12),
    caplow_profile!("Lower half-gap, analytical solution", -0.0025, 0.16875, 1e-12),
    caplow_profile!("Centre, analytical solution", 0., 0.225, 1e-12),
    caplow_profile!("Upper half-gap, analytical solution", 0.0025, 0.16875, 1e-12),
    caplow_profile!("Upper wall (no slip)", 0.005, 0., 1e-12),
    caplow_profile!("Centre, PHOENICS simulation, 20 transverse cells; two percent criterion", 0., 0.224, 0.00448),
    WorkedCase {
        profile: "meteorology/ocean_profile",
        description: "EOS-80 surface density, 0 C IPTS-68 and salinity 0 PSS-78, 0 dbar gauge",
        source: "https://pyoceans.github.io/python-seawater/eos80.html#seawater.eos80.dens0",
        domain: DomainType::Meteorology, operation: "seawater_density",
        parameters: &[("t", 0.), ("s", 0.)], unit: "kg/m3", expected: 999.842594, tolerance: 5e-9,
    },
    WorkedCase {
        profile: "meteorology/ocean_profile",
        description: "EOS-80 surface density, 30 C IPTS-68 and salinity 0 PSS-78, 0 dbar gauge",
        source: "https://pyoceans.github.io/python-seawater/eos80.html#seawater.eos80.dens0",
        domain: DomainType::Meteorology, operation: "seawater_density",
        parameters: &[("t", 30.), ("s", 0.)], unit: "kg/m3", expected: 995.65113374, tolerance: 5e-9,
    },
    WorkedCase {
        profile: "meteorology/ocean_profile",
        description: "EOS-80 surface density, 0 C IPTS-68 and salinity 35 PSS-78, 0 dbar gauge",
        source: "https://pyoceans.github.io/python-seawater/eos80.html#seawater.eos80.dens0",
        domain: DomainType::Meteorology, operation: "seawater_density",
        parameters: &[("t", 0.), ("s", 35.)], unit: "kg/m3", expected: 1028.10633141, tolerance: 5e-9,
    },
    WorkedCase {
        profile: "meteorology/ocean_profile",
        description: "EOS-80 surface density, 30 C IPTS-68 and salinity 35 PSS-78, 0 dbar gauge",
        source: "https://pyoceans.github.io/python-seawater/eos80.html#seawater.eos80.dens0",
        domain: DomainType::Meteorology, operation: "seawater_density",
        parameters: &[("t", 30.), ("s", 35.)], unit: "kg/m3", expected: 1021.72863949, tolerance: 5e-9,
    },
    bk7_line!(2.3254, 1.48921),
    bk7_line!(1.9701, 1.49495),
    bk7_line!(1.5296, 1.50091),
    bk7_line!(1.0600, 1.50669),
    bk7_line!(1.0140, 1.50731),
    bk7_line!(0.8521, 1.50980),
    bk7_line!(0.7065, 1.51289),
    bk7_line!(0.6563, 1.51432),
    bk7_line!(0.6438, 1.51472),
    bk7_line!(0.6328, 1.51509),
    bk7_line!(0.5893, 1.51673),
    bk7_line!(0.5876, 1.51680),
    bk7_line!(0.5461, 1.51872),
    bk7_line!(0.4861, 1.52238),
    bk7_line!(0.4800, 1.52283),
    bk7_line!(0.4358, 1.52668),
    bk7_line!(0.4047, 1.53024),
    bk7_line!(0.3650, 1.53627),
    bk7_line!(0.3341, 1.54272),
    bk7_line!(0.3126, 1.54862),
    WorkedCase {
        profile: "astronomy/redshift_distance",
        description: "Flat Lambda-CDM luminosity distance at z=1 without radiation",
        source: "https://bdyne.us/tools/flat-lcdm-cosmological-distances/",
        domain: DomainType::Astronomy,
        operation: "luminosity_distance_general",
        parameters: &[("h0",70.),("omega_m",0.3),("omega_r",0.),("omega_k",0.),("omega_de",0.7),("z",1.)],
        unit: "Mpc",
        expected: 6607.657612,
        tolerance: 0.0000005,
    },
    halite_peak("Synthetic halite, indexed (200) reflection", &[("a", 5.6404), ("h", 2.), ("k", 0.), ("l", 0.)], 2.821),
    halite_peak("Synthetic halite, indexed (220) reflection", &[("a", 5.6404), ("h", 2.), ("k", 2.), ("l", 0.)], 1.994),
    halite_peak("Synthetic halite, indexed (222) reflection", &[("a", 5.6404), ("h", 2.), ("k", 2.), ("l", 2.)], 1.628),
    halite_peak("Synthetic halite, indexed (111) reflection", &[("a", 5.6404), ("h", 1.), ("k", 1.), ("l", 1.)], 3.258),
    halite_peak("Synthetic halite, indexed (420) reflection", &[("a", 5.6404), ("h", 4.), ("k", 2.), ("l", 0.)], 1.261),
    halite_peak("Synthetic halite, indexed (422) reflection", &[("a", 5.6404), ("h", 4.), ("k", 2.), ("l", 2.)], 1.1515),
    halite_peak("Synthetic halite, indexed (400) reflection", &[("a", 5.6404), ("h", 4.), ("k", 0.), ("l", 0.)], 1.41),

    WorkedCase {profile:"physics/tribology_measurement",description:"100 kg crate, horizontal floor, kinetic coefficient 0.30; printed force to two significant digits",source:"https://openstax.org/books/university-physics-volume-1/pages/6-2-friction",domain:DomainType::Physics,operation:"coulomb_friction_force",parameters:&[("normal",980.),("coefficient",0.30)],unit:"N",expected:290.,tolerance:5.},
    WorkedCase {profile:"biology/phenology_event",description:"Daily thermal accumulation at mean 75 F and base 50 F; not a calendar event",source:"https://mrcc.purdue.edu/resources/growing-degree-day-description",domain:DomainType::Biology,operation:"thermal_time",parameters:&[("daily_mean_temp",75.),("base_temp",50.)],unit:"degree F day",expected:25.,tolerance:0.},
    WorkedCase {profile:"astronomy/astrometric_catalogue",description:"Proxima Centauri distance inferred from the historical Ohio State parallax, arcsec to parsecs",source:"https://www.astronomy.ohio-state.edu/ryden.1/ast292_1.html",domain:DomainType::Astronomy,operation:"parallax_distance",parameters:&[("parallax_arcsec",0.7723)],unit:"pc",expected:1.295,tolerance:0.0005},
    WorkedCase {profile:"geology/phase_pick",description:"USGS volcano-location exercise, third receiver, homogeneous 3 km path at 6 km/s",source:"https://volcanoes.usgs.gov/about/edu/predict/text_only.php",domain:DomainType::Geology,operation:"travel_time",parameters:&[("distance",3.),("velocity",6.)],unit:"s",expected:0.5,tolerance:0.},
    WorkedCase {profile:"astronomy/astrometric_catalogue",description:"Louisville Proxima Centauri example: published 768.5 mas, distance rounded to 1.30 pc",source:"https://prancer.physics.louisville.edu/modules/observable_astronomy/index.html",domain:DomainType::Astronomy,operation:"parallax_distance",parameters:&[("parallax_arcsec",0.7685)],unit:"pc",expected:1.30,tolerance:0.005},
    WorkedCase {profile:"physics/tribology_measurement",description:"100 kg crate, horizontal floor, limiting static friction at coefficient 0.45; force to two significant digits",source:"https://openstax.org/books/university-physics-volume-1/pages/6-2-friction",domain:DomainType::Physics,operation:"coulomb_friction_force",parameters:&[("normal",980.),("coefficient",0.45)],unit:"N",expected:440.,tolerance:5.},
];
pub fn worked_cases(profile:&str)->impl Iterator<Item=&'static WorkedCase>+'_{
    WORKED_CASES.iter().filter(move |case| case.profile==profile)
}
impl WorkedCase {
    fn inputs(&self)->Value {
        let mut inputs=json!({});
        for &(name,value) in self.parameters { inputs[name]=json!(value); }
        inputs
    }
}
pub fn generate_worked_cases(batch:&crate::generate::Batch, reports:&mut dyn std::io::Write)->Result<()> {
    let mut groups=std::collections::BTreeMap::<&str,Vec<Value>>::new();
    for case in WORKED_CASES {
        let (domain,profile)=case.profile.split_once('/').ok_or("invalid worked case profile")?;
        if domain!=batch.domain { continue; }
        let value=crate::lineage::scalar(reports,case.domain.clone(),case.operation,case.parameters)?;
        groups.entry(profile).or_default().push(json!({"source":case.source,"case":case.description,"operation":case.operation,"inputs":case.inputs(),"result":value,"unit":case.unit}));
    }
    for (profile,rows) in groups {
        batch.asset(profile,"public-replay.json",Value::Array(rows))?;
    }
    Ok(())
}

fn num_input(inputs: &Value, key: &str) -> Result<f64> {
    inputs[key].as_f64().ok_or_else(|| format!("missing reference input {key}").into())
}

pub fn verify_worked_cases(profile:&str,dir:&std::path::Path)->Result<Vec<Value>> {
    let cases:Vec<_>=worked_cases(profile).collect();
    if cases.is_empty() {return Ok(Vec::new());}
    let document:Value=sciforge_hub::api::document::from_reader(std::fs::File::open(dir.join("public-replay.json"))?)?;
    let rows=match &document {
        Value::Array(rows)=>rows.as_slice(),
        Value::Object(_) => std::slice::from_ref(&document),
        _=>return Err(format!("{profile}: invalid public replay document").into())
    };
    if rows.len()!=cases.len(){return Err(format!("{profile}: expected {} public cases, found {}",cases.len(),rows.len()).into());}
    let mut results=Vec::new();
    for (row,case) in rows.iter().zip(cases) {
        if row["case"]!=case.description || row["inputs"]!=case.inputs() || row["operation"]!=case.operation || row["source"]!=case.source || row["unit"]!=case.unit {
            return Err(format!("{profile}: public case {} differs in identity, inputs or units",case.description).into());
        }
        let actual=row["result"].as_f64().ok_or("missing public replay result")?;
        if case.profile == "chemistry/crystal_structure" && case.description == "Synthetic halite, indexed (111) reflection" {
            // Independently constrain the result by the cubic metric. Preserve
            // the experimental discrepancy without relaxing the comparison.
            let inputs = case.inputs();
            let edge = num_input(&inputs, "a")?;
            let squared_length = ["h", "k", "l"].into_iter()
                .map(|key| num_input(&inputs, key).map(|x| x*x)).collect::<Result<Vec<_>>>()?
                .into_iter().sum::<f64>();
            // d is positive; squaring the replay would conceal a sign regression.
            crate::diagnostic::oracle("cubic metric",actual * squared_length.sqrt(), edge, 1e-12)
                .map_err(|err| format!("SciForge cubic-spacing replay, inputs {inputs:?}: {err}; inspect crates/lib/src/chemistry/crystallography/diffraction.rs and the hub parameter binding"))?;
            if (actual-case.expected).abs() > case.tolerance {
                results.push(json!({"comparison":case.description,"reference":case.source,"inputs":inputs,"unit":case.unit,"published":case.expected,"calculated":actual,"difference":actual-case.expected,"absolute_tolerance":case.tolerance,"status":"outside tolerance","cell_edge_implied_by_peak_angstrom":case.expected*squared_length.sqrt(),"published_cell_edge_angstrom":edge,"interpretation":"Reported powder peak differs from the ideal spacing implied by the published cell edge. The NBS experimental table reports a separate cell edge inferred from the (111) peak."}));
                continue;
            }
        }
        crate::diagnostic::named(&format!("{} {} {}",case.operation,case.source,case.unit),actual,case.expected,case.tolerance)?;
        results.push(json!({"comparison":case.description,"reference":case.source,"inputs":case.inputs(),"unit":case.unit,"published":case.expected,"calculated":actual,"difference":actual-case.expected,"absolute_tolerance":case.tolerance}));
    }
    Ok(results)
}
