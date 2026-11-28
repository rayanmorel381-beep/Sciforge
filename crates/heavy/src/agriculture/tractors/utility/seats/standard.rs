use crate::components::seats::SportSeat;

#[derive(Debug, Clone)]
pub struct SeatKit {
    pub operator: SportSeat,
    pub instructor_seat: bool,
    pub air_suspension: bool,
}

pub fn standard() -> SeatKit {
    SeatKit {
        operator: SportSeat::electric(true, false),
        instructor_seat: true,
        air_suspension: true,
    }
}

pub fn all() -> Vec<SeatKit> {
    vec![standard()]
}
