use crate::{Result, generate::*};
use sciforge_hub::prelude::{DomainType, Experiment, ParameterValue};
use sciforge_hub::api::document::json;
pub fn generate(b: &mut Batch, reports: &mut dyn std::io::Write) -> Result<()> {
    // UCAR MET workshop: the observed and predicted threshold fields have
    // equal area coverage despite their different spatial arrangement.
    for (profile, mask) in [
        ("weather_analysis_grid",[[0.,0.,0.,0.,0.],[1.,0.,1.,0.,0.],[0.,0.,0.,1.,0.],[0.,1.,1.,0.,1.],[0.,0.,0.,0.,0.]]),
        ("forecast_grid",[[1.,0.,0.,0.,0.],[0.,0.,0.,1.,0.],[1.,0.,1.,0.,0.],[0.,0.,0.,1.,0.],[0.,0.,1.,0.,0.]])
    ] {
        let field: Vec<_> = mask.into_iter().flatten().collect();
        let exp=Experiment::new(DomainType::Maths,"mean").param("data",ParameterValue::Vector(field.clone()));
        let fraction=crate::lineage::Recorded::run(reports,&exp)?.field("")?;
        b.asset(profile,"ucar-neighborhood.json",json!({"event_mask":field,"fraction":fraction}))?;
    }
    // Temperature ensemble used by the Australian Bureau of Meteorology's scores tutorial.
    let members=[1.2,2.,2.7,2.9,3.,3.,3.1,3.2,3.8,5.];
    let mut scores=Vec::new();
    for (scale,observation) in [(1.,4.5),(2.,8.),(3.,12.)] {
        let inputs=members.iter().map(|x| x*scale).collect::<Vec<_>>();
        let exp=Experiment::new(DomainType::Meteorology,"ensemble_crps")
            .param("members",ParameterValue::Vector(inputs)).param("observation",ParameterValue::Scalar(observation));
        scores.push(crate::lineage::Recorded::run(reports,&exp)?.field("")?);
    }
    b.asset("ensemble_forecast","scores-crps.json",json!({"empirical_and_fair":scores}))?;
    // NCEP-NCAR reanalysis at sigma 0.995, 2013-01-01 UTC. Row-major
    // coordinates: 75,72.5,70 north by 200,202.5,205 east. No 12Z inputs.
    let at00 = [241.2,242.5,243.5,243.8,244.5,244.7,250.,249.8,248.89];
    let at06 = [242.1,242.7,243.1,243.6,244.1,244.2,253.2,252.89,252.1];
    let metadata = || json!({"variable":"air temperature","unit":"K","level":"sigma 0.995",
        "latitude_deg_north":[75.,72.5,70.],"longitude_deg_east":[200.,202.5,205.]});
    let mut analysis=metadata();
    for (utc,field) in [("00Z",at00),("06Z",at06)] {
        let mut values=Vec::new();
        for i in [1,3,4,5,7] {
            let lon=200.+2.5*(i%3) as f64;
            let lat=75.-2.5*(i/3) as f64;
            values.push(crate::lineage::scalar(reports,DomainType::Maths,"bilinear_interpolate",&[
                ("x",lon),("y",lat),("x1",200.),("x2",205.),("y1",70.),("y2",75.),
                ("q11",field[6]),("q12",field[0]),("q21",field[8]),("q22",field[2])])?);
        }
        analysis[utc]=json!(values);
    }
    analysis["date"]=json!("2013-01-01");
    b.asset("weather_analysis_grid","ncep-sigma995.json",analysis)?;
    let mut trends=Vec::new();
    let mut persistence=Vec::new();
    for (prior,latest) in at00.into_iter().zip(at06) {
        let trajectory=Experiment::new(DomainType::Maths,"lagrange_interpolate")
            .param("points",ParameterValue::Matrix(vec![vec![0.,prior],vec![6.,latest]]))
            .param("x",ParameterValue::Scalar(12.));
        trends.push(crate::lineage::Recorded::run(reports,&trajectory)?.field("")?);
        persistence.push(polynomial_field(reports,&[latest],6.)?);
    }
    let mut forecast=metadata();
    forecast["initialized_utc"]=json!("2013-01-01T06:00Z");
    forecast["valid_utc"]=json!("2013-01-01T12:00Z");
    forecast["linear_trend_K"]=json!(trends);
    b.asset("forecast_grid","ncep-sigma995.json",forecast.clone())?;
    forecast["persistence_K"]=json!(persistence);
    b.asset("ensemble_forecast","ncep-sigma995.json",forecast)?;
    let up = json!({"datum":"virtual mean sea level","positive_direction":"up"});
    let grid =
        json!({"shape":[8,8],"spacing_m":[1000,1000],"axes":["north","east"],"origin_m":[0,0]});
    for (profile, hours) in [
        ("weather_analysis_grid", 0),
        ("forecast_grid", 1),
        ("ensemble_forecast", 1),
    ] {
        b.asset(profile, "grid.json", grid.clone())?;
        let members = if profile == "ensemble_forecast" { 5 } else { 1 };
        let mut records = vec![];
        for member in 0..members {
            let name = format!("temperature-{member}.json");
            let u = 2. + member as f64 * 0.2;
            let values = (0..64)
                .map(|i| {
                    crate::lineage::scalar(
                        reports,
                        DomainType::Meteorology,
                        "advected_temperature_wave",
                        &[
                            ("x", (i % 8) as f64 * 1000.),
                            ("y", (i / 8) as f64 * 1000.),
                            ("time", hours as f64 * 3600.),
                            ("wind", u),
                            ("wavelength", 8000.),
                            ("mean", 280.),
                            ("amplitude", 3.),
                        ],
                    )
                })
                .collect::<Result<Vec<_>>>()?;
            b.asset(profile, &name, array(&[8, 8], json!(values)))?;
            let row = match profile {
                "weather_analysis_grid" => {
                    json!({"grid_resource":"grid.json","projection":xyz(),"vertical":up,"valid_time":time(0,"elapsed hours"),"variable":"temperature","field_resource":name,"unit":unit("K")})
                }
                "forecast_grid" => {
                    json!({"grid_resource":"grid.json","variable":"temperature","field_resource":name,"unit":unit("K"),"initialized":time(0,"elapsed hours"),"lead_time":q(1.,"h"),"valid_time":time(1,"elapsed hours")})
                }
                _ => {
                    json!({"model":format!("periodic temperature advection, u={u} m/s; field in K"),"cycle":time(0,"elapsed hours"),"member_id":member.to_string(),"lead_time":q(1.,"h"),"grid_resource":"grid.json","field_resource":name})
                }
            };
            records.push(row);
        }
        b.emit(
            profile,
            "Exact periodic 2D temperature advection sampled on an 8 by 8 horizontal grid",
            records,
        )?;
    }
    b.emit("station_metadata","Fixed virtual instrument site for the idealized diurnal station series",vec![json!({"station":"virtual-diurnal","position":vec3([0.,0.,0.],"m"),"frame":xyz(),"altitude":q(0.,"m"),"sensors":["temperature","pressure","relative humidity","horizontal wind"],"measurement_height":q(2.,"m"),"validity":"model days 0–10949"})])?;
    let cycle = Experiment::new(DomainType::Meteorology, "hourly_temperature_cycle")
        .param("hours", ParameterValue::Integer(8760))
        .param("mean", ParameterValue::Scalar(288.))
        .param("annual_amplitude", ParameterValue::Scalar(8.))
        .param("daily_amplitude", ParameterValue::Scalar(4.))
        .param("peak_hour", ParameterValue::Scalar(14.))
        .param("days_per_year", ParameterValue::Scalar(365.));
    let cycle = crate::lineage::Recorded::run(reports,&cycle)?;
    if cycle.len()!=Some(8760) {return Err("incomplete annual cycle".into());}
    let temperatures = cycle.output().as_array().ok_or("expected annual series")?.iter().map(|t|t.as_f64().ok_or("invalid temperature")).collect::<std::result::Result<Vec<_>,_>>()?;
    b.emit("surface_observation","Idealized hourly air temperature, constant pressure, humidity and wind at 2 m",(0..temperatures.len()).map(|i|Ok(json!({"station":"virtual-diurnal","instant":time(i,"elapsed hours"),"temperature":q(cycle.field(&format!("/{i}"))?,"K"),"pressure":q(101325.,"Pa"),"humidity":q(0.6,"1"),"wind":vec3([2.,0.,0.],"m/s"),"quality_by_variable":{"temperature":quality(),"pressure":quality(),"humidity":quality(),"wind":quality()}}))).collect::<Result<Vec<_>>>()?)?;
    let average = crate::lineage::Recorded::run(
        reports,
        &Experiment::new(DomainType::Maths, "mean")
            .param("data", ParameterValue::Vector(temperatures)),
    )?.field("")?;
    b.emit("climate_normal","Annual mean of the periodic virtual station over 30 identical 365-day model years",vec![json!({"location":"virtual-diurnal","variable":"temperature","reference_period":"model years 1–30, 365 days per year","statistic":"arithmetic mean of hourly values","season":"annual","minimum_coverage":1.,"value":q(average,"K")})])?;
    let daily = crate::public_controls::PITTSFIELD_JUNE_2023;
    let depths = daily.iter().map(|day| f64::from(day.unwrap_or(0)) / 100.).collect();
    let total = Experiment::new(DomainType::Meteorology, "accumulated_precipitation")
        .param("depths", ParameterValue::Vector(depths));
    let total = crate::lineage::Recorded::run(reports, &total)?.field("")?;
    b.asset("precipitation_accumulation", "pittsfield-2023-06.json", json!({
        "station":"PSF","period":"2023-06","source":crate::public_controls::PITTSFIELD_SOURCE,
        "daily_hundredths_inch":daily.to_vec(),"null_meaning":"trace","monthly_inches":total
    }))?;
    b.emit("precipitation_accumulation","Hourly integrals of triangular rain rate: 0 at hour 9, 6 mm/h at noon, 0 at hour 15",(0..24).map(|i|Ok(json!({"location":"virtual-diurnal","start":time(i,"elapsed hours"),"end":time(i+1,"elapsed hours"),"amount_mm":crate::lineage::scalar(reports,DomainType::Meteorology,"triangular_rain_depth",&[("start",i as f64),("end",(i+1) as f64),("peak_hour",12.),("half_width",3.),("peak_rate",6.)])?,"trace":false,"quality":quality()}))).collect::<Result<Vec<_>>>()?)?;
    b.emit("cloud_observation","Prescribed two-layer model cloud field",[(1,0.5,900.),(2,0.25,3200.)].into_iter().map(|(l,c,h)|json!({"layer":l,"coverage":c,"base":q(h,"m"),"vertical":up,"method":"prescribed idealized cloud fraction"}) ).collect())?;
    // TEOS-10 GSW 3.05 example cast. Retain four levels as interpolation
    // inputs and reserve the two interior observations at 50 and 250 dbar.
    let pressure = vec![10.,125.,600.,1000.];
    let mut profile = json!({});
    for (key,values) in [("in_situ_ITS90_degC",vec![28.7856,22.8103,6.8863,4.4036]),
                         ("absolute_salinity_g_kg",vec![34.7118,35.0256,34.7366,34.7324])] {
        let mut predictions = Vec::new();
        for p in [50.,250.] {
            predictions.push(interpolated_field(reports,&pressure,&values,p)?);
        }
        profile[key]=json!(predictions);
    }
    profile["sea_pressure_dbar"]=json!([50.,250.]);
    b.asset("ocean_profile","gsw-profile.json",profile)?;
    b.emit("ocean_profile","Idealized thermocline over fixed practical salinity",(0..=1000).step_by(5).map(|z|Ok(json!({"platform":"virtual water column","depth":q(z as f64,"m"),"temperature":q(crate::lineage::scalar(reports,DomainType::Meteorology,"thermocline_temperature",&[("depth",z as f64),("scale_depth",150.),("deep",277.15),("surface_excess",18.)])?,"K"),"salinity":q(35.,"1"),"temperature_scale":"ITS-90 model temperature","salinity_scale":"PSS-78 practical salinity"}))).collect::<Result<Vec<_>>>()?)?;
    b.emit("radiation_flux","Blackbody longwave upward emission for a horizontal surface",(250..=330).map(|t|Ok(json!({"flux_w_m2":crate::lineage::scalar(reports, DomainType::Meteorology, "stefan_boltzmann_flux", &[("t", t as f64)])?,"spectral_band":"thermal broadband","positive_direction":"up","surface_orientation":format!("horizontal; blackbody temperature {t} K"),"averaging_interval":q(1.,"s")})) ).collect::<Result<Vec<_>>>()?)?;
    // Katrina best track, 24-29 August 2005. Anchor each 0000/1200 UTC
    // analysis and evaluate the withheld 0600/1800 UTC analyses.
    let synoptic = [
        [23.4,-75.7,30.],[24.5,-76.5,35.],[26.,-77.7,45.],[26.2,-79.,55.],
        [25.9,-80.3,70.],[25.1,-82.,75.],[24.6,-83.3,90.],[24.4,-84.7,100.],
        [24.8,-85.9,100.],[25.7,-87.7,145.],[27.2,-89.2,140.],[29.5,-89.6,110.],
    ];
    let mut track = Vec::new();
    for (i,pair) in synoptic.windows(2).enumerate() {
        let mut point = json!({"utc":format!("2005-08-{:02}T{:02}:00Z",24+i/2,6+12*(i%2))});
        for (component,key) in ["latitude_deg_north","longitude_deg_east","max_wind_kt"].into_iter().enumerate() {
            point[key]=interpolated_field(reports,&[0.,12.],&[pair[0][component],pair[1][component]],6.)?;
        }
        track.push(point);
    }
    b.asset("storm_track","katrina.json",json!({"system":"AL122005","track":track}))?;
    b.emit("storm_track","Virtual storm travelling east at 10 m/s with fixed peak winds",(0..=48).map(|i|Ok(json!({"system_id":"model-eastward","instant":time(i,"elapsed hours"),"centre":vec3(json!([polynomial_field(reports,&[0.,36000.],i as f64)?,0.,0.]),"m"),"frame":xyz(),"method":"prescribed translation","intensity":q(25.,"m/s"),"uncertainty":unc(0.,"m","noise-free trajectory")}))).collect::<Result<Vec<_>>>()?)?;
    let mut gates = Vec::new();
    for radius in 1..=32 {
        let rate = scalar(
            reports,
            DomainType::Chemistry,
            "concentration_first_order",
            &[("c0", 10.), ("k", 0.05), ("t", f64::from(radius))],
        )?;
        gates.push(crate::lineage::scalar(
            reports,
            DomainType::Meteorology,
            "radar_reflectivity_dbz",
            &[("rain_rate", rate)],
        )?);
    }
    let mut volume = Vec::new();
    for a in 0..36 {
        for (index, reflectivity) in gates.iter().enumerate() {
            let r = index + 1;
            volume.push(json!({"radar":"virtual PPI","sweep":1,"elevation":q(0.5,"deg"),"azimuth":q(10.*a as f64,"deg"),"range_gate":q(r as f64,"km"),"instant":time(0,"elapsed seconds"),"field":"equivalent reflectivity","value":q(reflectivity,"dBZ")}));
        }
    }
    b.emit(
        "radar_volume",
        "Virtual horizontal rain field with exponential radial decay; Marshall-Palmer Z=200 R^1.6",
        volume,
    )?;

    let mut rows = vec![];
    let mut wind = vec![];
    for line in include_str!("../../sciforge/crates/lib/tests/data/dataset_cases/oun.txt").lines() {
        let cell = |i: usize| line.get(i * 7..(i + 1) * 7)?.trim().parse::<f64>().ok();
        let (Some(p), Some(z)) = (cell(0), cell(1)) else {
            continue;
        };
        if let (Some(t), Some(d)) = (cell(2), cell(3)) {
            rows.push(json!({"profile_id":"OUN-20110522T12Z","station":"72357","instant":time("2011-05-22T12:00:00Z","UTC"),"pressure_pa":polynomial_field(reports,&[0.,100.],p)?,"height_m":z,"temperature_k":polynomial_field(reports,&[273.15,1.],t)?,"dewpoint_k":polynomial_field(reports,&[273.15,1.],d)?}));
        }
        if let (Some(dir), Some(kn)) = (cell(6), cell(7)) {
            let experiment = Experiment::new(DomainType::Meteorology, "horizontal_wind_from_knots")
                .param("direction_from_deg", ParameterValue::Scalar(dir))
                .param("knots", ParameterValue::Scalar(kn));
            let result = crate::lineage::Recorded::run(reports,&experiment)?;
            wind.push(json!({"level":q(z,"m"),"wind":vec3(json!([result.field("/0")?,result.field("/1")?,0.]),"m/s"),"frame":frame("horizontal wind ENU; vertical component excluded","station 72357",["east","north","up"]),"direction_convention":"towards"}));
        }
    }
    b.write(
        "vertical_sounding",
        "measured",
        "MetPy OUN pressure levels with recorded temperature and dew point, converted to SI",
        rows,
    )?;
    b.write(
        "wind_profile",
        "derived",
        "Horizontal projection of OUN reported wind direction and speed; height MSL",
        wind,
    )
}
