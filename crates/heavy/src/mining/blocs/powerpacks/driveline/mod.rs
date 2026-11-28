pub mod assemble;
#[expect(clippy::module_inception, reason = "preserve the public driveline::driveline path")]
pub mod driveline;
pub mod spec;

pub use assemble::assemble;
pub use driveline::Driveline;
pub use spec::DrivelineSpec;
