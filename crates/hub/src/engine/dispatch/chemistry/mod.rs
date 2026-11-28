//! Dispatch handler for chemistry functions.
//!
//! Delegates to sub-modules covering acid-base, kinetics,
//! electrochemistry, spectroscopy, thermochemistry, and more.

use crate::engine::dispatch::dispatch_handlers;
use crate::engine::experience::experiment::ParameterValue;
mod acid_base;
mod analytical;
mod colloids;
mod computational;
mod crystallography;
mod electrochemistry;
mod environmental;
mod equilibrium;
mod gas_laws;
mod green_chemistry;
mod inorganic;
mod kinetics;
mod molecular;
mod nuclear;
mod organic;
mod photochemistry;
mod polymers;
mod quantum_chem;
mod reaction_engineering;
mod solid_state;
mod solutions;
mod spectroscopy;
mod stoichiometry;
mod surface;
mod thermochemistry;
mod transport;

use crate::domain::common::errors::HubError;
use crate::engine::experience::runner::RunOutput;

pub fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<RunOutput, HubError> {
    dispatch_handlers(
        func,
        p,
        &[
            acid_base::dispatch,
            analytical::dispatch,
            colloids::dispatch,
            computational::dispatch,
            crystallography::dispatch,
            electrochemistry::dispatch,
            environmental::dispatch,
            equilibrium::dispatch,
            gas_laws::dispatch,
            green_chemistry::dispatch,
            inorganic::dispatch,
            kinetics::dispatch,
            molecular::dispatch,
            nuclear::dispatch,
            organic::dispatch,
            photochemistry::dispatch,
            polymers::dispatch,
            quantum_chem::dispatch,
            reaction_engineering::dispatch,
            solid_state::dispatch,
            solutions::dispatch,
            spectroscopy::dispatch,
            stoichiometry::dispatch,
            surface::dispatch,
            thermochemistry::dispatch,
            transport::dispatch,
        ],
    )?
    .ok_or_else(|| HubError::InvalidInput(format!("chemistry: unknown function: {func}")))
}
