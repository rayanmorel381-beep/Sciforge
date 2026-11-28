//! Experiment runner.
//!
//! [`ExperimentRunner`] takes an [`Experiment`], dispatches it to the
//! correct domain handler, and returns a [`RunOutput`] variant (scalar,
//! vector, matrix, text, …).

use crate::domain::common::errors::HubError;
use super::experiment::Experiment;

/// Typed output of an experiment execution.
#[derive(Debug, Clone)]
pub enum RunOutput {
    Scalar(f64),
    Vector(Vec<f64>),
    Pair(f64, f64),
    Triple(f64, f64, f64),
    Matrix(Vec<Vec<f64>>),
    Boolean(bool),
    Text(String),
    Null,
    Record(Vec<(&'static str, RunOutput)>),
    List(Vec<RunOutput>),
    Complex(f64, f64),
    ComplexVector(Vec<(f64, f64)>),
    ComplexMatrix(Vec<Vec<(f64, f64)>>),
    PolynomialOut(Vec<f64>),
    TensorOut {
        data: Vec<f64>,
        shape: Vec<usize>,
    },
    SparseOut {
        rows: usize,
        cols: usize,
        row_ptr: Vec<usize>,
        col_idx: Vec<usize>,
        values: Vec<f64>,
    },
    Integer(i64),
    IntVector(Vec<i64>),
    PairVec(Vec<(f64, f64)>),
    TimeSeries {
        times: Vec<f64>,
        values: Vec<f64>,
    },
}

impl RunOutput {
    pub const JSON_SCHEMA: &'static str = include_str!("run_output.schema.json");

    pub fn format_name(&self) -> &'static str {
        match self {
            Self::Scalar(..) => "Scalar",
            Self::Integer(..) => "Integer",
            Self::Null => "Null",
            Self::Text(..) => "Text",
            Self::Boolean(..) => "Boolean",
            Self::Pair(..) => "Pair",
            Self::Triple(..) => "Triple",
            Self::Vector(..) => "Vector",
            Self::IntVector(..) => "IntVector",
            Self::PairVec(..) => "PairVec",
            Self::Matrix(..) => "Matrix",
            Self::Complex(..) => "Complex",
            Self::ComplexVector(..) => "ComplexVector",
            Self::ComplexMatrix(..) => "ComplexMatrix",
            Self::PolynomialOut(..) => "PolynomialOut",
            Self::TensorOut { .. } => "TensorOut",
            Self::SparseOut { .. } => "SparseOut",
            Self::TimeSeries { .. } => "TimeSeries",
            Self::Record(..) => "Record",
            Self::List(..) => "List",
        }
    }

    /// JSON representation shared with the hub routes and benchmark reports.
    pub fn to_json(&self) -> String {
        crate::api::routes::formatter::format(self)
    }
}

/// Dispatches experiments to domain handlers and returns results.
pub struct ExperimentRunner;

impl Default for ExperimentRunner {
    fn default() -> Self {
        Self
    }
}

impl ExperimentRunner {
    /// Creates a new runner.
    pub fn new() -> Self {
        Self
    }

    /// Runs the experiment and returns the typed output.
    pub fn run(&self, experiment: &Experiment) -> Result<RunOutput, HubError> {
        crate::engine::dispatch::dispatch(experiment)
    }
}
