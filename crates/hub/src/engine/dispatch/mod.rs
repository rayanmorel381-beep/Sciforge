//! Domain dispatch layer.
//!
//! Routes a `(domain, function, params)` triplet to the matching
//! scientific function and returns a [`RunOutput`].

#[cfg(feature = "astronomy")]
pub mod astronomy;
#[cfg(feature = "biology")]
pub mod biology;
#[cfg(feature = "chemistry")]
pub mod chemistry;
#[cfg(feature = "cross_domain")]
pub mod crossdomain;
#[cfg(feature = "geology")]
pub mod geology;
#[cfg(feature = "maths")]
pub mod maths;
#[cfg(feature = "meteorology")]
pub mod meteorology;
pub mod params;
#[cfg(feature = "physics")]
pub mod physics;

#[cfg(not(all(
    feature = "maths",
    feature = "physics",
    feature = "chemistry",
    feature = "biology",
    feature = "astronomy",
    feature = "geology",
    feature = "meteorology",
    feature = "astrobiology",
    feature = "astrochemistry",
    feature = "astrophysics",
    feature = "atmospheric_chemistry",
    feature = "atmospheric_physics",
    feature = "biochemistry",
    feature = "biomathematics",
    feature = "biophysics",
    feature = "geochemistry",
    feature = "geophysics",
    feature = "mathematical_physics",
    feature = "planetary_geology",
)))]
use crate::domain::common::errors::HubError;
#[cfg(any(
    feature = "maths",
    feature = "physics",
    feature = "chemistry",
    feature = "biology",
    feature = "astronomy",
    feature = "geology",
    feature = "meteorology",
))]
use crate::engine::experience::experiment::DomainType;
use crate::engine::experience::experiment::Experiment;
use crate::engine::experience::runner::RunOutput;

/// Routes an [`Experiment`] to the appropriate domain dispatcher based on its [`DomainType`].
pub fn dispatch(
    experiment: &Experiment,
) -> Result<RunOutput, crate::domain::common::errors::HubError> {
    match &experiment.domain {
        #[cfg(feature = "maths")]
        DomainType::Maths => maths::dispatch(&experiment.function_name, &experiment.parameters),
        #[cfg(feature = "physics")]
        DomainType::Physics => physics::dispatch(&experiment.function_name, &experiment.parameters),
        #[cfg(feature = "chemistry")]
        DomainType::Chemistry => {
            chemistry::dispatch(&experiment.function_name, &experiment.parameters)
        }
        #[cfg(feature = "biology")]
        DomainType::Biology => biology::dispatch(&experiment.function_name, &experiment.parameters),
        #[cfg(feature = "astronomy")]
        DomainType::Astronomy => {
            astronomy::dispatch(&experiment.function_name, &experiment.parameters)
        }
        #[cfg(feature = "geology")]
        DomainType::Geology => geology::dispatch(&experiment.function_name, &experiment.parameters),
        #[cfg(feature = "meteorology")]
        DomainType::Meteorology => {
            meteorology::dispatch(&experiment.function_name, &experiment.parameters)
        }
        #[cfg(feature = "astrochemistry")]
        DomainType::Astrochemistry => {
            crossdomain::astrochemistry::dispatch(&experiment.function_name, &experiment.parameters)
        }
        #[cfg(feature = "geophysics")]
        DomainType::Geophysics => {
            crossdomain::geophysics::dispatch(&experiment.function_name, &experiment.parameters)
        }
        #[cfg(feature = "astrophysics")]
        DomainType::Astrophysics => {
            crossdomain::astrophysics::dispatch(&experiment.function_name, &experiment.parameters)
        }
        #[cfg(feature = "biochemistry")]
        DomainType::Biochemistry => {
            crossdomain::biochemistry::dispatch(&experiment.function_name, &experiment.parameters)
        }
        #[cfg(feature = "biophysics")]
        DomainType::Biophysics => {
            crossdomain::biophysics::dispatch(&experiment.function_name, &experiment.parameters)
        }
        #[cfg(feature = "geochemistry")]
        DomainType::Geochemistry => {
            crossdomain::geochemistry::dispatch(&experiment.function_name, &experiment.parameters)
        }
        #[cfg(feature = "astrobiology")]
        DomainType::Astrobiology => {
            crossdomain::astrobiology::dispatch(&experiment.function_name, &experiment.parameters)
        }
        #[cfg(feature = "atmospheric_chemistry")]
        DomainType::AtmosphericChemistry => crossdomain::atmospheric_chemistry::dispatch(
            &experiment.function_name,
            &experiment.parameters,
        ),
        #[cfg(feature = "atmospheric_physics")]
        DomainType::AtmosphericPhysics => crossdomain::atmospheric_physics::dispatch(
            &experiment.function_name,
            &experiment.parameters,
        ),
        #[cfg(feature = "planetary_geology")]
        DomainType::PlanetaryGeology => crossdomain::planetary_geology::dispatch(
            &experiment.function_name,
            &experiment.parameters,
        ),
        #[cfg(feature = "biomathematics")]
        DomainType::Biomathematics => {
            crossdomain::biomathematics::dispatch(&experiment.function_name, &experiment.parameters)
        }
        #[cfg(feature = "mathematical_physics")]
        DomainType::MathematicalPhysics => crossdomain::mathematical_physics::dispatch(
            &experiment.function_name,
            &experiment.parameters,
        ),
        #[cfg(not(all(
            feature = "maths",
            feature = "physics",
            feature = "chemistry",
            feature = "biology",
            feature = "astronomy",
            feature = "geology",
            feature = "meteorology",
            feature = "astrobiology",
            feature = "astrochemistry",
            feature = "astrophysics",
            feature = "atmospheric_chemistry",
            feature = "atmospheric_physics",
            feature = "biochemistry",
            feature = "biomathematics",
            feature = "biophysics",
            feature = "geochemistry",
            feature = "geophysics",
            feature = "mathematical_physics",
            feature = "planetary_geology",
        )))]
        other => Err(HubError::InvalidInput(format!(
            "domain {other:?} not enabled (missing feature)"
        ))),
    }
}

#[cfg(any(
    feature = "maths",
    feature = "astronomy",
    feature = "biology",
    feature = "chemistry",
    feature = "geology",
    feature = "meteorology",
    feature = "physics"
))]
type DomainHandler = fn(
    &str,
    &[(
        String,
        crate::engine::experience::experiment::ParameterValue,
    )],
) -> Result<Option<RunOutput>, crate::domain::common::errors::HubError>;

#[cfg(any(
    feature = "maths",
    feature = "astronomy",
    feature = "biology",
    feature = "chemistry",
    feature = "geology",
    feature = "meteorology",
    feature = "physics"
))]
fn dispatch_handlers(
    func: &str,
    params: &[(
        String,
        crate::engine::experience::experiment::ParameterValue,
    )],
    handlers: &[DomainHandler],
) -> Result<Option<RunOutput>, crate::domain::common::errors::HubError> {
    for handler in handlers {
        if let Some(output) = handler(func, params)? {
            return Ok(Some(output));
        }
    }
    Ok(None)
}
