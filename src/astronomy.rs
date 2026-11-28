use crate::{Result, generate::*};
use sciforge_hub::prelude::DomainType;
use sciforge_hub::prelude::{Experiment, ParameterValue};
use sciforge_hub::api::document::json;
pub fn generate(b: &mut Batch, reports: &mut dyn std::io::Write) -> Result<()> {
    use sciforge_hub::domain::common::constants::astronomy::EARTH_RADIUS;
    let mut flux = |z| {
        crate::lineage::scalar(
            reports,
            DomainType::Astronomy,
            "flux_at_separation",
            &[("radius_ratio", 0.1), ("u1", 0.), ("u2", 0.), ("z", z)],
        )
    };
    let mut curve = vec![];
    for i in -150..=150 {
        let t = i as f64;
        curve.push(json!({"instant":time(t,"seconds from conjunction"),"band":"bolometric","measurement":q(flux(t.abs()/100.)?,"1"),"uncertainty":unc(0.,"1","no injected noise"),"exposure":q(0.,"s"),"photometric_system":"normalized model flux","time_correction":"none"}));
    }
    b.emit(
        "light_curve",
        "Uniform stellar disk; straight central chord at 0.01 stellar radii/s",
        curve,
    )?;
    let central = Experiment::new(DomainType::Astronomy, "central_chord_transit")
        .param("radius_ratio", ParameterValue::Scalar(0.1))
        .param(
            "speed_stellar_radii_per_second",
            ParameterValue::Scalar(0.01),
        )
        .param("u1", ParameterValue::Scalar(0.))
        .param("u2", ParameterValue::Scalar(0.));
    let contact=crate::lineage::Recorded::run(reports,&central)?;
    let duration=contact.field("/0")?;
    let depth=contact.field("/1")?;
    b.emit("transit_event","First-to-fourth contact for the same central chord",vec![json!({"body":"opaque model planet","host":"uniform model star","midtime":time(0,"seconds from conjunction"),"duration":q(duration,"s"),"depth":q(depth,"1"),"band":"bolometric","uncertainty":unc(0.,"s","no injected timing noise"),"origin":"predicted"})])?;
    // SDSS 2.5 m r-band response through airmass 1.3. Use alternating
    // calibration wavelengths; intervening published responses are held out.
    let anchors = [
            0.00017114, 0.0042855, 0.019305, 0.0645034, 0.141093, 0.220942, 0.290187,
            0.348623, 0.391207, 0.412617, 0.428187, 0.439497, 0.4493, 0.45532,
            0.461372, 0.467139, 0.471756, 0.476735, 0.479381, 0.479712, 0.480877,
            0.487054, 0.492918, 0.496769, 0.499174, 0.501219, 0.500797, 0.500278,
            0.500855, 0.501015, 0.499241, 0.490553, 0.460312, 0.390344, 0.279851,
            0.159349, 0.077885, 0.0325748, 0.0175312, 0.00873388, 0.00501444, 0.00176719,
        ];
    let mut responses = Vec::new();
    for (i, pair) in anchors.windows(2).enumerate() {
        let left = 5380. + 40. * i as f64;
        let x = left + 20.;
        let response = interpolated_field(reports,&[left,left+40.],pair,x)?;
        responses.push(json!({"angstrom":x,"response":response}));
    }
    b.asset("filter_response","sdss2010-r.json",json!({"band":"sdss2010-r","airmass":1.3,"samples":responses}))?;
    b.emit("filter_response","Gaussian optical passband centred at 550 nm with sigma=25 nm",(400..=700).map(|w|Ok(json!({"coordinate":q(w as f64,"nm"),"response":crate::lineage::scalar(reports,DomainType::Maths,"gaussian_field",&[("sigma",25.),("x",w as f64-550.),("y",0.),("baseline",0.),("amplitude",1.)])?,"weighting":"energy","normalization":"unit peak"}))).collect::<Result<Vec<_>>>()?)?;
    use sciforge_hub::domain::astronomy::{celestial::MOONS, planetary::PLANETS};
    let catalog = std::iter::once(("Sun", None))
        .chain(PLANETS.iter().map(|(name, _)| (*name, Some("Sun"))))
        .chain(MOONS.iter().map(|(name, parent, _)| (*name, Some(*parent))));
    let mut bodies = Vec::new();
    for (name, parent) in catalog {
        let experiment = Experiment::new(DomainType::Astronomy, "body_properties")
            .param("body", ParameterValue::Text(name.into()));
        let properties=crate::lineage::Recorded::run(reports,&experiment)?;
        let mass=properties.field("/0")?;
        let radius=properties.field("/1")?;
        let shape = match name {
            "Earth" => "WGS 84 oblate ellipsoid, arithmetic mean radius",
            "Sun" => "nominal solar sphere",
            _ => "mean-radius sphere",
        };
        let mut row = json!({"body":name,"mass":q(mass,"kg"),"radius":q(radius,"m"),"radius_type":if name=="Sun" {"nominal"} else {"mean"},"shape":shape});
        if let Some(parent) = parent {
            row["parent_body"] = json!(parent);
        }
        match properties.len() {
            Some(3)=>row["rotation_period"]=q(properties.field("/2")?,"s"),
            Some(2)=>(),
            _=>return Err(format!("invalid body properties for {name}").into())
        }
        bodies.push(row);
    }
    b.write("body_properties","compiled","Named Solar System bodies with mass and radius in SciForge; rotation periods are durations where supplied",bodies)?;
    let milne = (1..=100).map(|i| (f64::from(i) / 100., "model", 70., 0., 1., 0.));
    let reference = [0.1, 1., 3., 6.].map(|z| (z, "flat-reference", 67.4, 0.315, 0., 0.685));
    let mut distances = Vec::new();
    for (z, model, h0, matter, curvature, dark_energy) in milne.chain(reference) {
        let distance = crate::lineage::scalar(reports, DomainType::Astronomy,
            "luminosity_distance_general", &[("h0",h0),("omega_m",matter),("omega_r",0.),
                ("omega_k",curvature),("omega_de",dark_energy),("z",z)])?;
        distances.push(json!({"object":format!("{model}-z-{z}"),"redshift":z,
            "distance":q(distance,"Mpc"),"distance_type":"luminosity",
            "uncertainty":unc(0.,"Mpc","fixed model parameters")}));
    }
    b.emit("redshift_distance","Milne model and four flat Lambda-CDM distances with zero radiation",distances)?;
    b.emit("rotation_curve","Circular test particles orbiting a point mass with GM=4.30091e5 kpc (km/s)^2",(1..=80).map(|i|{let r=i as f64/2.;Ok(json!({"galaxy":"point-mass model","distance":q(10.,"Mpc"),"radius":q(r,"kpc"),"velocity":q(crate::lineage::scalar(reports,DomainType::Astronomy,"circular_velocity",&[("mu",430091.),("r",r)])?,"km/s"),"inclination":q(90.,"deg"),"uncertainty":unc(0.,"km/s","no injected noise"),"deprojected":true}))}).collect::<Result<Vec<_>>>()?)?;
    let mut orbits=(1..=32).map(|i|Ok(json!({"body":format!("circular orbit {i}"),"centre":"Sun","epoch":time(2451545,"JD TDB"),"frame":frame("ecliptic J2000","Sun",["X","Y","Z"]),"semimajor_axis":q(polynomial_field(reports,&[0.,0.25],i as f64)?,"au"),"eccentricity":0.,"inclination":q(0.,"rad"),"ascending_node":q(0.,"rad"),"periapsis_argument":q(0.,"rad"),"anomaly":q(0.,"rad"),"anomaly_type":"mean; degenerate angles fixed at zero"}))).collect::<Result<Vec<_>>>()?;
    let table:std::collections::BTreeMap<String,[[f64;6];2]>=sciforge_hub::api::document::from_str(include_str!("reference_inputs/jpl-table1.json"))?;
    for (body,[base,rate]) in table {
        for centuries in [-1.,0.,0.25] {
            let mut element=|intercept,slope|polynomial_field(reports,&[intercept,slope],centuries);
            orbits.push(json!({"body":body,"centre":"Sun","epoch":time(2451545.+36525.*centuries,"JD TDB"),
                "frame":frame("ecliptic J2000","Sun",["X","Y","Z"]),
                "semimajor_axis":q(element(base[0],rate[0])?,"au"),"eccentricity":element(base[1],rate[1])?,
                "inclination":q(element(base[2],rate[2])?,"deg"),"ascending_node":q(element(base[5],rate[5])?,"deg"),
                "periapsis_argument":q(element(base[4]-base[5],rate[4]-rate[5])?,"deg"),
                "anomaly":q(element(base[3]-base[4],rate[3]-rate[4])?,"deg"),
                "anomaly_type":"mean; unwrapped JPL Table 1 fit"}));
        }
    }
    b.emit("orbital_elements","Circular orbit family and eight JPL Table 1 planetary fits",orbits)?;
    b.emit("astrometric_catalogue","Model sources equally spaced along celestial equator, distances 10–360 pc",(1..=36).map(|i|Ok(json!({"source_id":format!("model-equator-{i}"),"ra":q(polynomial_field(reports,&[0.,10.],(i-1) as f64)?,"deg"),"dec":q(0.,"deg"),"epoch":time(2451545,"JD TDB"),"parallax":q(crate::lineage::scalar(reports,DomainType::Astronomy,"parallax_mas",&[("distance_pc",10.*i as f64)])?,"mas"),"proper_motion_ra":q(0.,"mas/yr"),"proper_motion_dec":q(0.,"mas/yr"),"ra_convention":"ICRS alpha; proper motion mu_alpha*cos(delta)","uncertainty":unc(0.,"mas","noise-free simulation") }))).collect::<Result<Vec<_>>>()?)?;
    b.emit("observatory","Ideal ground observers on the equator of a spherical Earth",(0..12).map(|i|{let a=i as f64*std::f64::consts::TAU/12.;Ok(json!({"observatory":format!("virtual-equator-{i}"),"frame":frame("Earth-fixed Cartesian","geocentre",["Greenwich","90 east","north"]),"position":vec3(cylindrical(reports,EARTH_RADIUS,a)?,"m"),"altitude":q(0.,"m"),"altitude_reference":{"datum":"sphere of arithmetic mean WGS 84 radius","positive_direction":"up"},"validity":"fixed in rotating model frame"}))}).collect::<Result<Vec<_>>>()?)?;
    b.asset(
        "sky_image",
        "pixels.json",
        array(
            &[33, 33],
            json!(
                (0..1089)
                    .map(|i| {
                        let x = (i % 33) as f64 - 16.;
                        let y = (i / 33) as f64 - 16.;
                        crate::lineage::scalar(
                            reports,
                            DomainType::Maths,
                            "gaussian_field",
                            &[
                                ("sigma", 2.),
                                ("x", x),
                                ("y", y),
                                ("baseline", 0.),
                                ("amplitude", 1.),
                            ],
                        )
                    })
                    .collect::<Result<Vec<_>>>()?
            ),
        ),
    )?;
    // NASA Space Math V, problem 63. Each row is the same pixel across nine frames.
    let frames = [
        [120., 122., 120., 123., 110., 114., 112., 110., 110.],
        [125., 115., 110., 130., 115., 110., 113., 110., 109.],
        [130., 133., 131., 128., 130., 130., 131., 129., 130.],
        [122., 125., 123., 120., 110., 105., 115., 120., 110.],
        [122., 125., 123., 109., 110., 114., 120., 105., 115.],
    ];
    let mut coadd = Vec::new();
    for pixel in frames {
        let exp=Experiment::new(DomainType::Maths,"mean").param("data",ParameterValue::Vector(pixel.to_vec()));
        coadd.push(crate::lineage::Recorded::run(reports,&exp)?.field("")?);
    }
    b.asset("sky_image","space-math-coadd.json",json!({"mean_pixel_intensity":coadd}))?;
    b.emit("sky_image","Gaussian point spread function sigma=2 pixels sampled at pixel centres",vec![json!({"image_resource":"pixels.json","width":33,"height":33,"pixel_unit":unit("1"),"exposure":q(1.,"s"),"instrument":"virtual imager, unit peak"})])?;
    b.emit("spectrum","Planck spectral radiance, uniform blackbody at 5772 K",(100..=3000).step_by(5).map(|w|{let l=w as f64*1e-9;let exitance=crate::lineage::scalar(reports, DomainType::Physics, "blackbody_spectral_exitance", &[("wavelength", l), ("temperature", 5772.)])?;Ok(json!({"coordinate":q(w as f64,"nm"),"flux":q(exitance,"W/m2/m"),"resolution":q(5.,"nm"),"quality":quality(),"spectral_medium":"vacuum","velocity_frame":"emitter rest"}))}).collect::<Result<Vec<_>>>()?)?;
    b.emit("stellar_evolution_track","Idealized constant-temperature contracting photosphere; radius decreases from 2 to 1 solar radii over one Myr",(0..=100).map(|i|{let r=(2.-i as f64/100.)*6.957e8;Ok(json!({"track_id":"prescribed-contraction","model":"prescribed radius; Stefan-Boltzmann luminosity","initial_mass":q(1.98847e30,"kg"),"composition":"fixed solar-like mixture","age":q(i as f64*10000.,"yr"),"luminosity":q(crate::lineage::scalar(reports, DomainType::Astronomy, "luminosity_from_radius_temp", &[("r", r), ("t", 4000.)])?,"W"),"temperature":q(4000.,"K"),"stage":"idealized contraction"}))}).collect::<Result<Vec<_>>>()?)?;
    let mut offsets = crate::time_reference::rows()?;
    offsets.push(json!({"source_scale":"TAI","target_scale":"TT","effective_epoch":time("1977-01-01T00:00:00","TAI"),"correction":q(32.184,"s"),"mode":"step"}));
    b.write(
        "time_corrections",
        "compiled",
        "Historical UTC to TAI step offsets and defining TT minus TAI offset",
        offsets,
    )?;

    let mut rows = vec![];
    for (body, name) in [
        ("mercury", "Mercury"),
        ("venus", "Venus"),
        ("earth_moon_barycenter", "Earth-Moon barycenter"),
        ("mars", "Mars"),
        ("jupiter", "Jupiter"),
        ("saturn", "Saturn"),
        ("uranus", "Uranus"),
        ("neptune", "Neptune"),
    ] {
        for year in 1801..=2049 {
            let jd = 2451545. + 365.25 * f64::from(year - 2000);
            let experiment = Experiment::new(DomainType::Astronomy, "ephemeris_state")
                .param("body", ParameterValue::Text(body.into()))
                .param("jd_tdb", ParameterValue::Scalar(jd))
                .param("frame", ParameterValue::Text("ecliptic_j2000".into()));
            let state=crate::lineage::Recorded::run(reports,&experiment)?;
            let position=json!({"components":state.field("/0")?,"unit":unit("au")});
            let velocity=json!({"components":state.field("/1")?,"unit":unit("au/d")});
            rows.push(json!({"body":name,"instant":time(jd,"JD TDB"),"frame":frame("Ecliptic J2000","Sun",["X","Y","Z"]),"position":position,"velocity":velocity,"validity":"1800–2050; approximate JPL fitted elements, table 1"}));
        }
    }
    b.emit(
        "ephemeris",
        "SciForge heliocentric states at 365.25-day intervals around J2000",
        rows,
    )
}
