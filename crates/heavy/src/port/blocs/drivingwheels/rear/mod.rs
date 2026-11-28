pub mod single;
pub mod tandem;

pub use single::SingleRearAxle;
pub use tandem::TandemRearAxle;

#[derive(Debug, Clone)]
pub enum RearAxle {
    Single(SingleRearAxle),
    Tandem(TandemRearAxle),
}
