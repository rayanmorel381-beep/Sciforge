use crate::components::frames::LadderFrame;

#[derive(Debug, Clone)]
pub struct FrameKit {
    pub front: LadderFrame,
    pub rear: LadderFrame,
}

pub fn entry() -> FrameKit {
    FrameKit {
        front: LadderFrame::hydroformed(180.0, 5, 1400.0),
        rear: LadderFrame::hydroformed(180.0, 4, 1200.0),
    }
}
