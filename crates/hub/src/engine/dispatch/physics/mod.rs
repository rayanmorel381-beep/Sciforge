//! Dispatch handler for physics functions.
//!
//! Delegates to sub-modules: acoustics, electrodynamics, electronics,
//! fluid mechanics, nuclear, optics, quantum, relativity,
//! solid mechanics, and thermodynamics.

use crate::engine::dispatch::dispatch_handlers;
use crate::engine::experience::experiment::ParameterValue;
mod acoustics;
mod electrodynamics;
mod electronics;
mod fluid_mechanics;
mod nuclear;
mod optics;
mod quantum;
mod relativity;
mod solid_mechanics;
mod thermodynamics;

use crate::domain::common::errors::HubError;
use crate::engine::experience::runner::RunOutput;

pub fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<RunOutput, HubError> {
    dispatch_handlers(
        func,
        p,
        &[
            acoustics::dispatch,
            electrodynamics::dispatch,
            electronics::dispatch,
            fluid_mechanics::dispatch,
            nuclear::dispatch,
            optics::dispatch,
            quantum::dispatch,
            relativity::dispatch,
            solid_mechanics::dispatch,
            thermodynamics::dispatch,
        ],
    )?
    .ok_or_else(|| HubError::InvalidInput(format!("physics: unknown function: {func}")))
}
