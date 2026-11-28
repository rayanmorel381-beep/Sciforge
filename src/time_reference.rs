//! Two encodings of the locally installed IERS/tzdb historical transitions.
use crate::{
    Result,
    generate::{q, time},
};
use chrono::{DateTime, Days, NaiveDate};
use sciforge_hub::api::document::{Value, json};
pub fn rows() -> Result<Vec<Value>> {
    let mut rows = vec![];
    for line in include_str!("reference_inputs/leap-seconds.list")
        .lines()
        .filter(|s| s.starts_with(|c: char| c.is_ascii_digit()))
    {
        let mut f = line.split_whitespace();
        let ntp = f.next().ok_or("missing NTP timestamp")?.parse::<i64>()?;
        let delta = f.next().ok_or("missing TAI-UTC")?.parse::<f64>()?;
        let epoch = DateTime::from_timestamp(ntp - 2208988800, 0)
            .ok_or("invalid NTP timestamp")?
            .format("%Y-%m-%dT00:00:00Z");
        rows.push(json!({"source_scale":"UTC","target_scale":"TAI","effective_epoch":time(epoch,"UTC"),"correction":q(delta,"s"),"mode":"step"}));
    }
    Ok(rows)
}
pub fn check(rows: &[Value]) -> Result<Value> {
    let mut expected = vec![("1972-01-01T00:00:00Z".to_string(), 10.)];
    for line in include_str!("reference_inputs/leapseconds")
        .lines()
        .filter(|s| s.starts_with("Leap"))
    {
        let v = line.split_whitespace().collect::<Vec<_>>();
        if v.len() != 7 || v[4] != "23:59:60" || v[5] != "+" {
            return Err("unsupported leap record".into());
        }
        let date = NaiveDate::parse_from_str(&v[1..4].join(" "), "%Y %b %d")?
            .checked_add_days(Days::new(1))
            .ok_or("leap date overflow")?;
        expected.push((format!("{date}T00:00:00Z"), 10. + expected.len() as f64));
    }
    let tai = rows
        .iter()
        .filter(|r| r["source_scale"] == "UTC")
        .collect::<Vec<_>>();
    if tai.len() != expected.len() || rows.len() != tai.len() + 1 {
        return Err("time correction coverage mismatch".into());
    }
    for (r, (epoch, value)) in tai.iter().zip(&expected) {
        if r["effective_epoch"]["epoch"] != *epoch
            || r["correction"]["value"] != *value
            || r["target_scale"] != "TAI"
            || r["correction"]["unit"]["symbol"] != "s"
        {
            return Err("leap correction mismatch".into());
        }
    }
    let tt = rows
        .iter()
        .find(|r| r["source_scale"] == "TAI")
        .ok_or("missing TT offset")?;
    if tt["target_scale"] != "TT" || tt["correction"]["value"] != 32.184 {
        return Err("TT defining offset mismatch".into());
    }
    Ok(
        json!({"reference":"tzdb leapseconds and NIST/IERS leap-seconds.list, local public-domain snapshots","scope":"historical UTC→TAI transitions cross-checked in two encodings of the same source; TT offset checked separately by definition","transitions":tai.len()}),
    )
}
