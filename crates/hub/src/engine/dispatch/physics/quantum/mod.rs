//! Dispatch handler for quantum physics functions.
//!
//! Delegates to gates, operators, particles, and wavefunctions.

use crate::domain::common::errors::HubError;
use crate::engine::dispatch::dispatch_handlers;
use crate::engine::experience::experiment::ParameterValue;
mod gates;
mod operators;
mod particles;
mod wavefunctions;

use crate::engine::experience::runner::RunOutput;

pub(super) fn dispatch(
    func: &str,
    p: &[(String, ParameterValue)],
) -> Result<Option<RunOutput>, HubError> {
    dispatch_handlers(
        func,
        p,
        &[
            wavefunctions::dispatch,
            gates::dispatch,
            operators::dispatch,
            particles::dispatch,
        ],
    )
}
