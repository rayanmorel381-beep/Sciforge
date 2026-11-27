use crate::{Result, generate::*};
use sciforge_hub::prelude::{DomainType, Experiment, ParameterValue};
use sciforge_hub::api::document::json;
pub fn generate(b: &mut Batch, reports: &mut dyn std::io::Write) -> Result<()> {
    b.emit("discharge_series","Steady uniform rectangular channel 4 m wide; hourly depth hydrograph, slope 0.001 and Manning n=0.03",(0..=48).map(|i|{let h=scalar(reports,DomainType::Maths,"gaussian_field",&[("sigma",8./std::f64::consts::SQRT_2),("x",i as f64-24.),("y",0.),("baseline",1.),("amplitude",1.)])?;let q=crate::lineage::scalar(reports,DomainType::Geology,"rectangular_channel_discharge",&[("width",4.),("depth",h),("slope",0.001),("roughness",0.03)])?;Ok(json!({"station":"virtual rectangular channel","instant":time(i,"elapsed hours"),"discharge_m3_s":q,"quality":quality(),"method":"Manning uniform flow","aggregation":"instantaneous"}))}).collect::<Result<Vec<_>>>()?)?;
    b.emit("drainage_network","Two headwaters meeting at a single outlet",[("A",vec![],vec!["C"],1.),("B",vec![],vec!["C"],2.),("C",vec!["A","B"],vec![],3.)].into_iter().map(|(id,up,down,area)|json!({"reach_id":id,"upstream":up,"downstream":down,"length":q(1.,"km"),"slope":0.001,"drainage_area":q(area,"km2"),"basin_id":"virtual Y basin"})).collect())?;
    b.asset("elevation_grid","grid.json",json!({"shape":[16,16],"spacing_m":10,"heights_m":(0..256).map(|i|polynomial_field(reports,&[100.-0.1*(i/16) as f64,-0.2],(i%16) as f64)).collect::<Result<Vec<_>>>()?}))?;
    b.asset(
        "elevation_grid",
        "mask.json",
        json!({"shape":[16,16],"valid":vec![true;256]}),
    )?;
    // Odd-indexed rows and columns (one-based) of R datasets::volcano[1:9,1:5].
    // Heights at the eight intervening cell centres are reserved for verification.
    let nodes = [[100.,101.,101.], [102.,103.,103.], [104.,105.,105.],
                 [105.,106.,107.], [107.,108.,109.]];
    let mut heights = Vec::new();
    for pair in nodes.windows(2) {
        for j in 0..2 {
            heights.push(crate::lineage::scalar(reports,DomainType::Maths,"bilinear_interpolate",
                &[("x",10.),("y",10.),("x1",0.),("x2",20.),("y1",0.),("y2",20.),
                  ("q11",pair[0][j]),("q12",pair[1][j]),("q21",pair[0][j+1]),("q22",pair[1][j+1])])?);
        }
    }
    b.asset("elevation_grid","maunga-whau.json",json!({"shape":[4,2],"spacing_m":20,"heights_m":heights}))?;
    b.asset("elevation_grid","maunga-whau-mask.json",json!({"shape":[4,2],"valid":vec![true;8]}))?;
    b.emit("elevation_grid","Planar surface and Maunga Whau terrain interpolation",vec![json!({"grid_resource":"grid.json","mask_resource":"mask.json","resolution":q(10.,"m"),"horizontal":xyz(),"vertical":{"datum":"model zero","positive_direction":"up"},"elevation_unit":unit("m")}),
        json!({"grid_resource":"maunga-whau.json","mask_resource":"maunga-whau-mask.json","resolution":q(20.,"m"),
            "horizontal":frame("Maunga Whau source matrix","R volcano row 2 column 2 at first predicted cell",["column index","row index","height"]),
            "vertical":{"datum":"digitized topographic map; vertical datum unspecified","positive_direction":"up"},"elevation_unit":unit("m")})])?;
    b.emit("glacier_mass_balance","Prescribed annual accumulation 1 m water equivalent; ablation sensitivity sweep",(0..=20).map(|i|Ok(json!({"glacier":format!("virtual glacier ablation case {i}"),"period":"model year 1","area":q(1.,"km2"),"balance":q(crate::lineage::scalar(reports,DomainType::Geology,"surface_mass_balance",&[("accumulation",1.),("ablation",i as f64/10.)])?,"m w.e."),"uncertainty":unc(0.,"m w.e.","deterministic forcing")}))).collect::<Result<Vec<_>>>()?)?;
    let mut motion = (0..=50).map(|i|Ok(json!({"station":"virtual crustal marker","instant":time(i,"elapsed years"),"displacement":vec3(json!([polynomial_field(reports,&[0.,0.02],i as f64)?,0.,0.]),"m"),"frame":xyz(),"reference_epoch":time(0,"elapsed years"),"uncertainty":unc(0.,"m","no injected noise")}))).collect::<Result<Vec<_>>>()?;
    // HTDP 3.6.0 Exercises 1 and 2. The two-day displacement already
    // contains secular motion over those days. Add only the remaining time.
    let years = 10. - 2. / 365.;
    let mut enu = Vec::new();
    for (two_day_m, velocity_m_yr) in [(-2.088,-0.00584),(3.170,0.01055),(-0.357,-0.00126)] {
        enu.push(polynomial_field(reports,&[two_day_m,velocity_m_yr],years)?);
    }
    motion.push(json!({"station":"Ridgecrest RC1","instant":time(2020,"decimal year"),
        "reference_epoch":time(2010,"decimal year"),"displacement":vec3(enu,"m"),
        "frame":frame("NAD83(2011/CORS96/2007)","35 43 36 N, 117 34 31 W, ellipsoid height 0 m",["east","north","up"]),
        "uncertainty":unc(0.00105,"m","comparison allowance for rounded HTDP inputs and output")}));
    b.emit("ground_displacement","Constant velocity and NOAA HTDP Ridgecrest decade displacement",motion)?;

    b.emit("instrument_response","Ideal flat velocity-to-counts gain",vec![json!({"channel":"MODEL.VEL","stages":["flat gain; no filter"],"sensitivity":q(1e6,"count/(m/s)"),"input_unit":unit("m/s"),"output_unit":unit("count"),"validity":"ideal digital model below Nyquist"})])?;
    let mut ages: Vec<i32> = (0..=50_000).step_by(1000).collect();
    ages.extend([5730, 11460, 17190, 22920]);
    ages.sort_unstable();
    b.emit("radiometric_measurement","Closed-system carbon-14 fraction remaining; 5730 year half-life",ages.into_iter().map(|age|Ok(json!({"sample_id":format!("virtual-age-{age}yr"),"isotope_ratio":"14C abundance relative to initial","value":crate::lineage::scalar(reports, DomainType::Geology, "radioactive_decay", &[("n0", 1.), ("lambda", std::f64::consts::LN_2/5730.), ("t", f64::from(age))])?,"uncertainty":unc(0.,"1","fixed half-life"),"correction":"closed system; no background","constants_reference":"assumed physical half-life 5730 yr"})) ).collect::<Result<Vec<_>>>()?)?;
    b.emit("rock_composition","Pure quartz endmember expressed as oxide mass fraction",vec![json!({"sample_id":"ideal-quartz","lithology":"monomineralic quartz","analyte":"SiO2","content":q(1.,"1"),"method":"stoichiometric endmember","detection_limit":q(0.,"1"),"normalization":"anhydrous oxide mass fraction"})])?;
    b.emit("stratigraphic_column","Prescribed horizontal sedimentary layers with depth increasing downward",["sandstone","shale","limestone"].into_iter().enumerate().map(|(i,l)|Ok(json!({"site":"virtual basin","top":q(polynomial_field(reports,&[0.,10.],i as f64)?,"m"),"bottom":q(polynomial_field(reports,&[10.,10.],i as f64)?,"m"),"layer_index":i+1,"lithology":l,"interpretation":"prescribed homogeneous layer"}))).collect::<Result<Vec<_>>>()?)?;
    b.emit("seismic_event","Synthetic shallow seismic point source for the vertical-ray travel time model",vec![json!({"event_id":"virtual-source","origin":time(0,"elapsed seconds"),"latitude_deg":0.,"longitude_deg":0.,"depth":q(6.,"km"),"frame":frame("geographic","spherical Earth",["longitude","latitude","depth"]),"magnitude":2.,"magnitude_type":"prescribed Mw"})])?;
    b.emit("seismic_station","Surface receiver at epicentre of virtual source",vec![json!({"network":"MODEL","station":"ORIGIN","channel":"BHZ","dip_deg":-90.0,"position":vec3([0.,0.,0.],"m"),"orientation":rotation(),"elevation":q(0.,"m"),"valid_from":"model time 0 s","valid_until":"model time 60 s"})])?;
    let mut picks = [("P",6.),("S",3.5)].into_iter().map(|(p,v)|Ok(json!({"event_id":"virtual-source","station":"ORIGIN","phase":p,"arrival":json!({"epoch":crate::lineage::formatted(crate::lineage::scalar(reports,DomainType::Geology,"travel_time",&[("distance",6.),("velocity",v)])?,json!({"kind":"number_as_text"}))?,"scale":"elapsed seconds"}),"uncertainty":unc(0.,"s","analytic arrival"),"method":"depth divided by phase velocity"}))).collect::<Result<Vec<_>>>()?;
    for degrees in (30..=90).step_by(10) {
        let experiment = Experiment::new(DomainType::Geology, "turning_arrivals")
            .param("wave", ParameterValue::Text("P".into()))
            .param("source_depth_km", ParameterValue::Scalar(33.))
            .param("distance_deg", ParameterValue::Scalar(f64::from(degrees)));
        let rays = crate::lineage::Recorded::run(reports, &experiment)?;
        let epoch = crate::lineage::formatted(rays.field("/0/0")?, json!({"kind":"number_as_text"}))?;
        picks.push(json!({"event_id":"IASP91-33km","station":format!("delta-{degrees}deg"),
            "phase":"P","arrival":{"epoch":epoch,"scale":"elapsed seconds"},
            "uncertainty":unc(0.05,"s","half of the USGS tabulation interval"),
            "method":"first turning P phase in IASP91; surface receiver"}));
    }
    b.emit("phase_pick","Homogeneous vertical paths and IASP91 first P arrivals at 33 km depth",picks)?;

    let bytes = include_bytes!("../../sciforge/crates/lib/tests/data/reference-steim2.mseed3");
    let experiment = Experiment::new(DomainType::Geology, "miniseed_records").param(
        "bytes",
        ParameterValue::IntVector(bytes.iter().copied().map(usize::from).collect()),
    );
    let records = crate::lineage::Recorded::run(reports, &experiment)?;
    let mut traces = Vec::new();
    for (index,r) in records.output().as_array().ok_or("expected miniSEED records")?.iter().enumerate() {
        let integer = |key: &str| r[key].as_u64().ok_or("invalid miniSEED integer");
        let parts = r["source_id"]
            .as_str()
            .ok_or("missing FDSN source ID")?
            .strip_prefix("FDSN:")
            .ok_or("missing FDSN source ID")?
            .split('_')
            .collect::<Vec<_>>();
        let [net, sta, loc, band, src, sub] = parts[..] else {
            return Err("invalid FDSN source ID".into());
        };
        let date = chrono::NaiveDate::from_yo_opt(
            integer("year")?.try_into()?,
            integer("ordinal_day")?.try_into()?,
        )
        .ok_or("invalid ordinal day")?;
        let instant = format!(
            "{date}T{:02}:{:02}:{:02}.{:09}Z",
            integer("hour")?,
            integer("minute")?,
            integer("second")?,
            integer("nanosecond")?
        );
        traces.push(json!({"station":format!("{net}.{sta}.{loc}"),"channel":format!("{band}{src}{sub}"),"start":time(instant,"UTC"),"sampling_rate":q(records.field(&format!("/{index}/sample_rate_hz"))?,"Hz"),"samples":records.field(&format!("/{index}/samples"))?,"gaps":[],"correction_state":"raw digital counts per record; EarthScope reference test signal"}));
    }
    b.write(
        "seismic_waveform",
        "compiled",
        "EarthScope libmseed reference records decoded by SciForge",
        traces,
    )?;
    let file = include_str!("../../sciforge/crates/lib/src/geology/iasp91.tvel");
    let levels = file
        .lines()
        .skip(2)
        .filter(|s| !s.trim().is_empty())
        .map(|l| {
            l.split_whitespace()
                .map(str::parse::<f64>)
                .collect::<std::result::Result<Vec<_>, _>>()
        })
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut rows = vec![];
    for (i, l) in levels.iter().enumerate() {
        let &[depth, p, s, rho] = l.as_slice() else {
            return Err("invalid IASP91 row".into());
        };
        let side = if i > 0 && levels[i - 1][0] == depth {
            "below"
        } else if levels.get(i + 1).is_some_and(|v| v[0] == depth) {
            "above"
        } else {
            "interior"
        };
        rows.push(json!({"depth_km":depth,"vp_km_s":p,"vs_km_s":s,"density":q(rho,"g/cm3"),"interface_side":side}));
    }
    b.write(
        "earth_velocity_model",
        "compiled",
        "IASP91 radial velocity and density table including both sides of discontinuities",
        rows,
    )
}
