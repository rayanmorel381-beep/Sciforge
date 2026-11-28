//! Offline comparison of response headers supplied by the scheduled CI job.
use crate::Result;
use sciforge_hub::api::document::Value;
use std::{collections::BTreeMap, fs, path::Path};

fn registry() -> Result<BTreeMap<String, Value>> {
    Ok(sciforge_hub::api::document::from_str(include_str!(
        "reference_inputs/upstream.json"
    ))?)
}
pub fn monitor(baseline: &Path) -> Result<()> {
    let responses = tempfile::tempdir()?;
    for (key, source) in registry()? {
        let url = source["uri"].as_str().ok_or("missing source URI")?;
        let host = url
            .strip_prefix("https://")
            .and_then(|s| s.split_once('/'))
            .map(|(h, _)| h);
        if !matches!(
            host,
            Some(
                "raw.githubusercontent.com"
                    | "pubchem.ncbi.nlm.nih.gov"
                    | "earthquake.usgs.gov"
                    | "math.nist.gov"
                    | "www.ncei.noaa.gov"
            )
        ) || !key
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
            || url.chars().any(char::is_control)
        {
            return Err(format!("invalid source endpoint for {key}").into());
        }
        let output = std::process::Command::new("curl")
            .args([
                "-q",
                "--silent",
                "--show-error",
                "--head",
                "--proto",
                "=https",
                "--retry",
                "1",
                "--max-time",
                "20",
                "--connect-timeout",
                "8",
                "--dump-header",
            ])
            .arg(responses.path().join(&key))
            .args(["--output", "/dev/null", "--write-out", "%{http_code}", url])
            .output()?;
        let status = std::str::from_utf8(&output.stdout)?
            .parse::<u16>()
            .unwrap_or(0);
        if !output.status.success() || !(200..300).contains(&status) {
            return Err(format!("{key}: HEAD failed (HTTP {status})").into());
        }
    }
    compare(responses.path(), baseline)
}
fn validators(response: &str) -> BTreeMap<String, String> {
    let mut values = BTreeMap::new();
    for line in response.lines() {
        if line.starts_with("HTTP/") {
            values.clear();
            continue;
        }
        if let Some((key, value)) = line.split_once(':') {
            let name = key.to_ascii_lowercase();
            if matches!(name.as_str(), "etag" | "last-modified") && !value.trim().is_empty() {
                values.insert(name, value.trim().into());
            }
        }
    }
    values
}
pub fn compare(responses: &Path, baseline: &Path) -> Result<()> {
    let previous: Option<BTreeMap<String, BTreeMap<String, String>>> = if baseline.exists() {
        Some(sciforge_hub::api::document::from_slice(&fs::read(baseline)?)?)
    } else {
        None
    };
    let mut current = BTreeMap::new();
    let mut changed = false;
    for key in registry()?.keys() {
        let raw = fs::read(responses.join(key))?;
        let values = validators(&String::from_utf8_lossy(&raw));
        let status = match &previous {
            Some(old) if old.get(key) != Some(&values) => {
                changed = true;
                "changed or missing validator; review required"
            }
            _ if values.is_empty() => "reachable; no update validator supplied",
            None => "first observation; content digest unverified",
            Some(_) => "headers unchanged; content digest unverified",
        };
        println!("- {key}: {status}");
        current.insert(key.clone(), values);
    }
    if changed {
        return Err("upstream headers changed since cached observation".into());
    }
    if previous.is_none() {
        fs::write(baseline, sciforge_hub::api::document::to_vec_pretty(&current)?)?
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uses_only_final_response_and_case_insensitive_names() {
        let headers = "HTTP/1.1 200 Connection established\r\nETag: proxy\r\n\r\nHTTP/2 200\r\nLAST-MODIFIED: date\r\netAg: W/\"123\"\r\n\r\n";
        let got = validators(headers);
        assert_eq!(got["etag"], "W/\"123\"");
        assert_eq!(got["last-modified"], "date");
    }
}
