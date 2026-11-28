use crate::components::lights::outdoor::{FogLight, Headlight, Indicator, IndicatorPosition, Taillight, TaillightTechnology};

#[derive(Debug, Clone)]
pub struct LightKit {
    pub headlights: (Headlight, Headlight),
    pub taillights: (Taillight, Taillight),
    pub fog_front: FogLight,
    pub indicator_front: (Indicator, Indicator),
    pub indicator_rear: (Indicator, Indicator),
    pub work_lights_count: u8,
    pub beacon_amber: bool,
}

pub fn standard() -> LightKit {
    LightKit {
        headlights: (Headlight::led(true), Headlight::led(true)),
        taillights: (Taillight::standard(TaillightTechnology::Led), Taillight::standard(TaillightTechnology::Led)),
        fog_front: FogLight::front(true),
        indicator_front: (Indicator::led(IndicatorPosition::Front), Indicator::led(IndicatorPosition::Front)),
        indicator_rear: (Indicator::led(IndicatorPosition::Rear), Indicator::led(IndicatorPosition::Rear)),
        work_lights_count: 6,
        beacon_amber: true,
    }
}

pub fn all() -> Vec<LightKit> {
    vec![standard()]
}
