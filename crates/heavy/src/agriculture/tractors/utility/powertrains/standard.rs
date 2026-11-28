use crate::agriculture::blocs::{
    drivelines::hubs::WheelBoltPattern,
    drivingwheels::{DriveLayout, Mfwd},
    engines::diesels::i4::turbo::i4_2_0_ts_d,
    gearboxes::{powershift::ps12_utility, Gearbox},
    powerpacks::{
        driveline::{DrivelineSpec, PtoSpeed},
        IcePowerpack,
    },
};
use crate::components::powertrain::engines::thermals::assemblies::{
    engine::Engine,
    fuel::Fuel,
};

#[derive(Debug, Clone)]
pub struct PowertrainKit {
    pub powerpack: IcePowerpack,
}

pub fn standard() -> PowertrainKit {
    let bloc = i4_2_0_ts_d();
    let engine = Engine::assemble_with_fuel(&bloc, Fuel::Diesel);
    let gearbox = Gearbox::PowerShift(ps12_utility());
    let powerpack = IcePowerpack::new(engine, None, gearbox).with_driveline(&DrivelineSpec {
        layout: DriveLayout::Mfwd(Mfwd::manual_with_diff_lock(2400.0)),
        input_torque_nm: 620.0,
        rear_track_mm: 1800.0,
        wheelbase_mm: 2600.0,
        bolt_pattern: WheelBoltPattern::Stud6x139_7,
        rear_drive_pinion_teeth: 9,
        rear_ring_gear_teeth: 48,
        rear_spider_gear_count: 4,
        rear_spider_gear_teeth: 14,
        rear_side_gear_teeth: 18,
        pto: Some(PtoSpeed::Dual),
    });
    PowertrainKit { powerpack }
}

pub fn all() -> Vec<PowertrainKit> {
    vec![standard()]
}
