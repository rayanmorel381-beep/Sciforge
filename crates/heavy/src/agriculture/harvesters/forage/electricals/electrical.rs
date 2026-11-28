pub struct ForageElectrical {
    pub can_bus_version: u8,
    pub yield_monitoring: bool,
    pub gps_guidance: bool,
    pub isobus_compatible: bool,
    pub system_voltage_v: u16,
}

impl ForageElectrical {
    pub fn standard() -> Self {
        Self {
            can_bus_version: 2,
            yield_monitoring: false,
            gps_guidance: false,
            isobus_compatible: true,
            system_voltage_v: 12,
        }
    }

    pub fn precision() -> Self {
        Self {
            can_bus_version: 2,
            yield_monitoring: true,
            gps_guidance: true,
            isobus_compatible: true,
            system_voltage_v: 24,
        }
    }
}
