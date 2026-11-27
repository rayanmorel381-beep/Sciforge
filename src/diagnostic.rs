//! Collect comparable controls during one synchronous collection verification.
use sciforge_hub::api::document::{Value, json};
use std::{cell::RefCell, collections::BTreeMap, fmt, panic::Location};

#[derive(Clone, Copy)]
struct Sample {
    row: Option<usize>,
    actual: f64,
    expected: f64,
    tolerance: f64,
}

impl Sample {
    fn evidence(self) -> Value {
        json!({"row":self.row,"actual":self.actual.to_string(),"expected":self.expected.to_string(),
            "absolute_tolerance":self.tolerance.to_string()})
    }
}

#[derive(Default)]
struct Series {
    oracle: bool,
    passing: Option<Sample>,
    failures: Vec<Sample>,
}

#[derive(Default)]
struct Journal {
    row: Option<usize>,
    series: BTreeMap<String, Series>,
}

thread_local! { static ACTIVE: RefCell<Option<Journal>> = const { RefCell::new(None) }; }

pub fn begin() {
    ACTIVE.with(|j| *j.borrow_mut() = Some(Journal::default()));
}
pub fn row(value: Option<usize>) {
    ACTIVE.with(|j| {
        if let Some(journal) = j.borrow_mut().as_mut() {
            journal.row = value;
        }
    });
}

#[track_caller]
pub fn verify_value(actual: f64, expected: f64, tolerance: f64) -> std::io::Result<()> {
    let location = Location::caller();
    compare(
        location.file(),
        location.line(),
        location.column(),
        "",
        actual,
        expected,
        tolerance,
        false,
    )
}

#[track_caller]
pub fn oracle(group: &str, actual: f64, expected: f64, tolerance: f64) -> std::io::Result<()> {
    let location = Location::caller();
    compare(
        location.file(),
        location.line(),
        location.column(),
        group,
        actual,
        expected,
        tolerance,
        true,
    )
}

#[track_caller]
pub fn named(group: &str, actual: f64, expected: f64, tolerance: f64) -> std::io::Result<()> {
    let location = Location::caller();
    compare(
        location.file(),
        location.line(),
        location.column(),
        group,
        actual,
        expected,
        tolerance,
        false,
    )
}

fn compare(
    file: &str,
    line: u32,
    column: u32,
    group: &str,
    actual: f64,
    expected: f64,
    tolerance: f64,
    oracle: bool,
) -> std::io::Result<()> {
    let result = sciforge_hub::tools::validation::verify_value(actual, expected, tolerance);
    ACTIVE.with(|j| {
        let mut active = j.borrow_mut();
        let Some(journal) = active.as_mut() else {
            return result;
        };
        let series = journal
            .series
            .entry(format!("{file}:{line}:{column} {group}"))
            .or_default();
        series.oracle = oracle;
        let sample = Sample {
            row: journal.row,
            actual,
            expected,
            tolerance,
        };
        if result.is_err() {
            series.failures.push(sample);
        } else if series.passing.is_none() {
            series.passing = Some(sample);
        }
        // Numeric failures are rejected together after checking the collection.
        Ok(())
    })
}

pub fn finish(file: &str, error: Option<&str>) -> Vec<Value> {
    let journal = ACTIVE.with(|j| j.borrow_mut().take()).unwrap_or_default();
    let mut findings = Vec::new();
    for (control, series) in journal.series {
        for failed in series.failures {
            findings.push(json!({"collection":file,"control":control,"origin":if series.oracle {"sciforge"} else {"undetermined"},
                "conclusion":if series.oracle {"The SciForge result violates the independent mathematical control for the same inputs. Inspect the generator, binding and implementation."} else {"A tolerance was exceeded. A discrepancy alone does not establish which operand is wrong."},
                "counterexample":failed.evidence(),"passing_example":series.passing.map(Sample::evidence),
                "search_scope":"same control in this collection; null means no passing observation"}));
        }
    }
    if let Some(error) = error {
        findings.push(json!({"collection":file,"origin":"undetermined","counterexample":error,
            "passing_example":Value::Null,"search_scope":"no matched passing witness established for this failed check",
            "conclusion":"Verification stopped at this control; the error alone cannot establish scientific attribution."}));
    }
    findings
}

#[derive(Debug)]
pub struct Failures(pub Vec<Value>);
impl fmt::Display for Failures {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let bytes = sciforge_hub::api::document::to_vec_pretty(&self.0).map_err(|_| fmt::Error)?;
        f.write_str(std::str::from_utf8(&bytes).map_err(|_| fmt::Error)?)
    }
}
impl std::error::Error for Failures {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn electrical_series_attributes_broken_ohm_identity_and_finds_later_witness() {
        begin();
        for (index, voltage) in [6., 10.].into_iter().enumerate() {
            row(Some(index+1));
            let record=json!({"current":{"value":0.1},"voltage":{"value":voltage}});
            crate::reference::numeric("physics/electrical_component_curve",&record).unwrap();
        }
        let findings=finish("physics/electrical_component_curve/data.csv",None);
        assert_eq!(findings.len(),1);
        assert_eq!(findings[0]["origin"],"sciforge");
        assert_eq!(findings[0]["counterexample"]["row"],1);
        assert_eq!(findings[0]["passing_example"]["row"],2);
    }

    #[test]
    fn every_profile_collects_later_witnesses_and_keeps_unmatched_failures() {
        let profiles = crate::schema::profiles().unwrap();
        assert_eq!(profiles.len(), 98);
        for profile in profiles {
            begin();
            for (index, actual) in [9., 2., 8.].into_iter().enumerate() {
                row(Some(index + 1));
                named("same published quantity", actual, 2., 0.).unwrap();
            }
            oracle("independent identity", 5., 6., 0.).unwrap();
            let failures = finish(&profile, None);
            assert_eq!(failures.len(), 3);
            let uncertain: Vec<_> = failures
                .iter()
                .filter(|f| f["origin"] == "undetermined")
                .collect();
            assert_eq!(uncertain.len(), 2);
            assert!(uncertain.iter().all(|f| f["passing_example"]["row"] == 2));
            let defect = failures.iter().find(|f| f["origin"] == "sciforge").unwrap();
            assert_eq!(defect["passing_example"], Value::Null);
        }
        assert!(verify_value(2., 3., 0.).is_err());
    }
}
