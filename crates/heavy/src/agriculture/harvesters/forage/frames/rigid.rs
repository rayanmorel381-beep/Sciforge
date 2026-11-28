use crate::components::frames::LadderFrame;

#[derive(Debug, Clone)]
pub struct FrameKit {
    pub ladder: LadderFrame,
}

pub fn entry() -> FrameKit {
    FrameKit {
        ladder: LadderFrame::steel(180.0, 8, 2200.0),
    }
}
