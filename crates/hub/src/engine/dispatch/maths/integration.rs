//! Dispatch handler for numerical integration functions.

use crate::engine::experience::experiment::ParameterValue;
use super::super::params::*;
use crate::domain::common::errors::HubError;
use crate::domain::maths;
use crate::engine::experience::runner::RunOutput;

pub(super) fn dispatch(func: &str, p: &[(String, ParameterValue)]) -> Result<Option<RunOutput>, HubError> {
    match func {
        "simpson_polynomial" => {
            let polynomial = super::helpers::mk_poly(p,"poly")?;
            let intervals = get_u(p,"intervals")?;
            if !(2..=1_000_000).contains(&intervals) || intervals % 2 != 0 { return Err(HubError::InvalidInput("expected an even interval count".into())); }
            Ok(RunOutput::Scalar(maths::integration::quadrature::simpson(|x| polynomial.eval(x),get_f(p,"lower")?,get_f(p,"upper")?,intervals)))
        }
        "halton_sequence_integration" => Ok(RunOutput::Scalar(
            maths::integration::halton_sequence(get_u(p, "index")?, get_u(p, "base")?),
        )),

        _ => return Ok(None),
    }
    .map(Some)
}
