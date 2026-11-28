//! Output formatter for route responses.
//!
//! Converts a [`RunOutput`] variant into a human-readable string
//! suitable for CSV or JSON serialisation.

use crate::api::json::{fvec, number, quote};
use crate::engine::experience::runner::RunOutput;

/// Formats a [`RunOutput`] into a display string.
pub fn format(out: &RunOutput) -> String {
    match out {
        RunOutput::Scalar(v) => number(*v),
        RunOutput::Null => "null".into(),
        RunOutput::List(items) => format!(
            "[{}]",
            items.iter().map(format).collect::<Vec<_>>().join(",")
        ),
        RunOutput::Record(fields) => format!(
            "{{{}}}",
            fields
                .iter()
                .map(|(key, value)| format!("{}:{}", quote(key), format(value)))
                .collect::<Vec<_>>()
                .join(",")
        ),
        RunOutput::Integer(i) => i.to_string(),
        RunOutput::Boolean(b) => b.to_string(),
        RunOutput::Text(t) => quote(t),
        RunOutput::Pair(a, b) => fvec(&[*a, *b]),
        RunOutput::Triple(a, b, c) => fvec(&[*a, *b, *c]),
        RunOutput::Vector(v) => fvec(v),
        RunOutput::IntVector(iv) => {
            let s: Vec<String> = iv.iter().map(|x| x.to_string()).collect();
            format!("[{}]", s.join(","))
        }
        RunOutput::PairVec(pv) => {
            let s: Vec<String> = pv.iter().map(|(a, b)| fvec(&[*a, *b])).collect();
            format!("[{}]", s.join(","))
        }
        RunOutput::Matrix(m) => {
            let rows: Vec<String> = m.iter().map(|r| fvec(r)).collect();
            format!("[{}]", rows.join(","))
        }
        RunOutput::Complex(re, im) => complex(*re, *im),
        RunOutput::ComplexVector(cv) => {
            let s: Vec<String> = cv.iter().map(|(re, im)| complex(*re, *im)).collect();
            format!("[{}]", s.join(","))
        }
        RunOutput::ComplexMatrix(cm) => {
            let rows: Vec<String> = cm
                .iter()
                .map(|row| {
                    let s: Vec<String> = row.iter().map(|(re, im)| complex(*re, *im)).collect();
                    format!("[{}]", s.join(","))
                })
                .collect();
            format!("[{}]", rows.join(","))
        }
        RunOutput::PolynomialOut(c) => fvec(c),
        RunOutput::TensorOut { data, shape } => {
            let sh: Vec<String> = shape.iter().map(|x| x.to_string()).collect();
            format!(r#"{{"data":{},"shape":[{}]}}"#, fvec(data), sh.join(","))
        }
        RunOutput::SparseOut {
            rows,
            cols,
            row_ptr,
            col_idx,
            values,
        } => {
            let rp: Vec<String> = row_ptr.iter().map(|x| x.to_string()).collect();
            let ci: Vec<String> = col_idx.iter().map(|x| x.to_string()).collect();
            format!(
                r#"{{"rows":{rows},"cols":{cols},"row_ptr":[{}],"col_idx":[{}],"values":{}}}"#,
                rp.join(","),
                ci.join(","),
                fvec(values)
            )
        }
        RunOutput::TimeSeries { times, values } => {
            format!(r#"{{"times":{},"values":{}}}"#, fvec(times), fvec(values))
        }
    }
}

fn complex(re: f64, im: f64) -> String {
    format!(r#"{{"re":{},"im":{}}}"#, number(re), number(im))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_text_and_serializes_nonfinite_values() {
        let output = RunOutput::List(vec![
            RunOutput::Text("a\"\\\n\t\0".into()),
            RunOutput::Complex(f64::INFINITY, f64::NEG_INFINITY),
            RunOutput::TensorOut {
                data: vec![1., f64::NAN],
                shape: vec![2],
            },
        ]);
        let json = format(&output);
        assert_eq!(
            json,
            r#"["a\"\\\n\t\u0000",{"re":null,"im":null},{"data":[1,null],"shape":[2]}]"#
        );
        sciforge_parser::json::parse_json(json.as_bytes()).unwrap();
    }
}
