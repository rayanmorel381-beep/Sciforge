use crate::components::frames::chassis::{LadderFrame, LadderMaterial};

#[derive(Debug, Clone)]
pub struct FrameKit {
    pub chassis: LadderFrame,
    pub material: LadderMaterial,
}

pub fn standard() -> FrameKit {
    let chassis = LadderFrame::steel(220.0, 5, 480.0);
    let material = chassis.material;
    FrameKit { chassis, material }
}

pub fn all() -> Vec<FrameKit> {
    vec![standard()]
}
