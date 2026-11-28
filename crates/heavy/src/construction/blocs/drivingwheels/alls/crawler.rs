#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackType { Steel, Rubber }

#[derive(Debug, Clone)]
pub struct CrawlerDrivetrain {
    pub track_type: TrackType,
    pub sprocket_pitch_mm: f64,
    pub sprocket_teeth: u8,
    pub shoe_width_mm: f64,
    pub contact_length_mm: f64,
    pub max_drawbar_pull_kn: f64,
    pub hydraulic_final_drive: bool,
}

impl CrawlerDrivetrain {
    pub fn steel(sprocket_pitch_mm: f64, sprocket_teeth: u8, shoe_width_mm: f64, contact_length_mm: f64, max_drawbar_pull_kn: f64) -> Self {
        Self { track_type: TrackType::Steel, sprocket_pitch_mm, sprocket_teeth, shoe_width_mm, contact_length_mm, max_drawbar_pull_kn, hydraulic_final_drive: true }
    }
    pub fn rubber(sprocket_pitch_mm: f64, sprocket_teeth: u8, shoe_width_mm: f64, contact_length_mm: f64, max_drawbar_pull_kn: f64) -> Self {
        Self { track_type: TrackType::Rubber, sprocket_pitch_mm, sprocket_teeth, shoe_width_mm, contact_length_mm, max_drawbar_pull_kn, hydraulic_final_drive: false }
    }
}
