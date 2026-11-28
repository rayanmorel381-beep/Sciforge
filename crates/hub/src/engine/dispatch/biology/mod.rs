//! Dispatch handler for biology functions.
//!
//! Delegates to sub-modules covering all biology sub-disciplines from
//! aging to virology.

use crate::engine::dispatch::dispatch_handlers;
use crate::engine::experience::experiment::ParameterValue;
mod aging;
mod bioelectricity;
mod bioenergetics;
mod biogeography;
mod bioinformatics;
mod biomechanics;
mod biophysics;
mod biostatistics;
mod cancer_biology;
mod cell;
mod chronobiology;
mod cryobiology;
mod developmental;
mod ecology;
mod endocrinology;
mod enzyme;
mod epigenetics;
mod ethology;
mod evolution;
mod genetics;
mod genomics;
mod immunology;
mod marine_biology;
mod microbiology;
mod mycology;
mod neuroscience;
mod nutrition;
mod paleobiology;
mod parasitology;
mod pharmacology;
mod phylogenetics;
mod physiology;
mod plant_biology;
mod population;
mod proteomics;
mod radiobiology;
mod reproduction;
mod stem_cell;
mod structural;
mod synthetic_biology;
mod systems_biology;
mod tissue_engineering;
mod toxicology;
mod virology;

use crate::domain::common::errors::HubError;
use crate::engine::experience::runner::RunOutput;

pub fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<RunOutput, HubError> {
    dispatch_handlers(
        func,
        p,
        &[
            aging::dispatch,
            bioelectricity::dispatch,
            bioenergetics::dispatch,
            biogeography::dispatch,
            bioinformatics::dispatch,
            biomechanics::dispatch,
            biophysics::dispatch,
            biostatistics::dispatch,
            cancer_biology::dispatch,
            cell::dispatch,
            chronobiology::dispatch,
            cryobiology::dispatch,
            developmental::dispatch,
            ecology::dispatch,
            endocrinology::dispatch,
            enzyme::dispatch,
            epigenetics::dispatch,
            ethology::dispatch,
            evolution::dispatch,
            genetics::dispatch,
            genomics::dispatch,
            immunology::dispatch,
            marine_biology::dispatch,
            microbiology::dispatch,
            mycology::dispatch,
            neuroscience::dispatch,
            nutrition::dispatch,
            paleobiology::dispatch,
            parasitology::dispatch,
            pharmacology::dispatch,
            phylogenetics::dispatch,
            physiology::dispatch,
            plant_biology::dispatch,
            population::dispatch,
            proteomics::dispatch,
            radiobiology::dispatch,
            reproduction::dispatch,
            stem_cell::dispatch,
            structural::dispatch,
            synthetic_biology::dispatch,
            systems_biology::dispatch,
            tissue_engineering::dispatch,
            toxicology::dispatch,
            virology::dispatch,
        ],
    )?
    .ok_or_else(|| HubError::InvalidInput(format!("biology: unknown function: {func}")))
}
