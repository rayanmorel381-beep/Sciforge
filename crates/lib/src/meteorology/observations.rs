//! Surface observations in SI units and a pressure/temperature diagram.
#[derive(Debug, Default)]
pub struct Metar<'a> {
    pub visibility_m: Option<f64>,
    pub visibility_limit: Option<char>,
    pub clouds: Vec<CloudLayer<'a>>,
    pub weather: Vec<&'a str>,
    pub station: &'a str,
    pub utc_group: &'a str,
    pub wind_deg: Option<u16>,
    pub wind_m_s: Option<f64>,
    pub gust_m_s: Option<f64>,
    pub temperature_c: Option<f64>,
    pub dewpoint_c: Option<f64>,
    pub pressure_hpa: Option<f64>,
}
#[derive(Debug)]
pub struct CloudLayer<'a> {
    pub cover: &'a str,
    pub base_m: Option<f64>,
    pub cloud_type: &'a str,
}
fn miles(s: &str) -> Option<f64> {
    if let Some((a, b)) = s.split_once('/') {
        let b = b.parse::<u16>().ok()?;
        if b == 0 {
            return None;
        }
        Some(f64::from(a.parse::<u16>().ok()?) / f64::from(b))
    } else {
        Some(f64::from(s.parse::<u16>().ok()?))
    }
}
/// Extracts the main observation, stopping at remarks or a trend forecast.
pub fn metar(text: &str) -> Result<Metar<'_>, &'static str> {
    let mut words = text
        .trim()
        .trim_end_matches('=')
        .split_whitespace()
        .peekable();
    if matches!(words.peek(), Some(&"METAR" | &"SPECI")) {
        words.next();
    }
    if words.peek() == Some(&"COR") {
        words.next();
    }
    let station = words.next().ok_or("missing station")?;
    let utc_group = words.next().ok_or("missing observation time")?;
    if station.len() != 4
        || !station.bytes().all(|c| c.is_ascii_alphanumeric())
        || !utc_group.is_ascii()
        || utc_group.len() != 7
        || !utc_group.ends_with('Z')
        || !utc_group[..6].bytes().all(|c| c.is_ascii_digit())
    {
        return Err("invalid station or time");
    }
    if !("01"..="31").contains(&&utc_group[..2])
        || &utc_group[2..4] > "23"
        || &utc_group[4..6] > "59"
    {
        return Err("invalid UTC group");
    }
    let mut obs = Metar {
        station,
        utc_group,
        ..Default::default()
    };
    while let Some(w) = words.next() {
        if !w.is_ascii() {
            return Err("invalid METAR character");
        }
        if matches!(w, "RMK" | "TEMPO" | "BECMG" | "NOSIG") {
            break;
        }
        if w == "CAVOK" || w == "9999" {
            obs.visibility_m = Some(10000.);
            obs.visibility_limit = Some('P');
            continue;
        }
        if w.len() == 4 && w.bytes().all(|b| b.is_ascii_digit()) {
            obs.visibility_m = Some(w.parse().unwrap());
            continue;
        }
        if let Some(s) = w.strip_suffix("SM") {
            let v = s.trim_start_matches(['M', 'P']);
            obs.visibility_limit = s.chars().next().filter(|c| matches!(c, 'M' | 'P'));
            obs.visibility_m = Some(1609.344 * miles(v).ok_or("invalid visibility")?);
            continue;
        }
        if w.len() == 1
            && w.as_bytes()[0].is_ascii_digit()
            && words
                .peek()
                .is_some_and(|v| v.ends_with("SM") && v.contains('/'))
        {
            let part = words.next().unwrap().trim_end_matches("SM");
            obs.visibility_m = Some(
                1609.344
                    * (miles(w).unwrap() + miles(part).ok_or("invalid fractional visibility")?),
            );
            continue;
        }
        if let Some(prefix) = ["FEW", "SCT", "BKN", "OVC", "VV", "NSC", "NCD", "CLR", "SKC"]
            .into_iter()
            .find(|p| w.starts_with(p))
        {
            let rest = &w[prefix.len()..];
            let base = rest
                .get(..3)
                .and_then(|s| s.parse::<u16>().ok())
                .map(|v| f64::from(v) * 30.48);
            obs.clouds.push(CloudLayer {
                cover: prefix,
                base_m: base,
                cloud_type: rest.get(3..).unwrap_or(""),
            });
            continue;
        }
        let wx = w.trim_start_matches(['+', '-']);
        if !wx.is_empty()
            && wx.len().is_multiple_of(2)
            && wx.as_bytes().chunks_exact(2).all(|p| {
                matches!(
                    p,
                    b"VC"
                        | b"MI"
                        | b"BC"
                        | b"PR"
                        | b"DR"
                        | b"BL"
                        | b"SH"
                        | b"TS"
                        | b"FZ"
                        | b"DZ"
                        | b"RA"
                        | b"SN"
                        | b"SG"
                        | b"IC"
                        | b"PL"
                        | b"GR"
                        | b"GS"
                        | b"UP"
                        | b"BR"
                        | b"FG"
                        | b"FU"
                        | b"VA"
                        | b"DU"
                        | b"SA"
                        | b"HZ"
                        | b"PY"
                        | b"PO"
                        | b"SQ"
                        | b"FC"
                        | b"SS"
                        | b"DS"
                )
            })
        {
            obs.weather.push(w);
            continue;
        }
        if let Some((wind, factor)) = w
            .strip_suffix("KT")
            .map(|v| (v, 1852. / 3600.))
            .or_else(|| w.strip_suffix("MPS").map(|v| (v, 1.)))
        {
            if wind.len() < 5 {
                return Err("short wind group");
            }
            if &wind[..3] != "VRB" {
                let dir = wind[..3].parse().map_err(|_| "invalid direction")?;
                if dir > 360 {
                    return Err("invalid direction");
                }
                obs.wind_deg = Some(dir);
            }
            let (speed, gust) = wind[3..]
                .split_once('G')
                .map_or((&wind[3..], None), |(s, g)| (s, Some(g)));
            let velocity = |s: &str| {
                s.parse::<u16>()
                    .map(|v| f64::from(v) * factor)
                    .map_err(|_| "invalid wind speed")
            };
            obs.wind_m_s = Some(velocity(speed)?);
            obs.gust_m_s = gust.map(velocity).transpose()?;
        } else if w.len() == 5
            && matches!(w.as_bytes()[0], b'A' | b'Q')
            && w[1..].bytes().all(|c| c.is_ascii_digit())
        {
            let v = w[1..].parse::<f64>().map_err(|_| "invalid altimeter")?;
            obs.pressure_hpa = Some(if w.starts_with('A') {
                v * 0.33863886667
            } else {
                v
            });
        } else if let Some((t, d)) = w.split_once('/') {
            fn temperature(s: &str) -> Option<f64> {
                let digits = s.strip_prefix('M').unwrap_or(s);
                if digits.len() != 2 || !digits.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                Some(digits.parse::<f64>().ok()? * if s.starts_with('M') { -1. } else { 1. })
            }
            if let Some(t) = temperature(t) {
                obs.temperature_c = Some(t);
                obs.dewpoint_c = temperature(d);
            }
        }
    }
    Ok(obs)
}
/// Skew-T log-P SVG. Inputs are (hPa, temperature °C, dewpoint °C).
pub fn skew_t_svg(profile: &[(f64, f64, f64)]) -> Result<String, &'static str> {
    use std::fmt::Write;
    if profile.len() < 2
        || profile
            .iter()
            .any(|&(p, t, d)| !(p > 0. && p.is_finite() && t.is_finite() && d.is_finite()))
    {
        return Err("invalid sounding");
    }
    let point = |p: f64, t: f64| {
        let h = (1050. / p).ln() / (10.5_f64).ln();
        (50. + (t + 50.) * 5. + h * 280., 510. - h * 480.)
    };
    let mut svg = String::from(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 700 560"><defs><clipPath id="plot"><rect x="50" y="30" width="630" height="480"/></clipPath></defs><rect width="700" height="560" fill="white"/>"#,
    );
    for p in [1000., 850., 700., 500., 300., 200., 100.] {
        let (_, y) = point(p, 0.);
        write!(
            svg,
            r#"<path d="M50 {y}h630" stroke="silver"/><text x="5" y="{y}">{p}</text>"#
        )
        .unwrap();
    }
    for t in (-100..=70).step_by(10) {
        let (x, y) = point(1050., t as f64);
        let (xx, yy) = point(100., t as f64);
        write!(
            svg,
            r#"<path clip-path="url(#plot)" d="M{x} {y}L{xx} {yy}" stroke="silver"/>"#
        )
        .unwrap();
        if (50. ..=675.).contains(&x) {
            write!(svg, r#"<text x="{x}" y="530">{t}</text>"#).unwrap();
        }
    }
    for (dew, color) in [(false, "red"), (true, "green")] {
        write!(svg,r#"<polyline clip-path="url(#plot)" stroke="{color}" stroke-width="2" fill="none" points=""#).unwrap();
        for &(p, t, d) in profile {
            let (x, y) = point(p, if dew { d } else { t });
            write!(svg, "{x:.3},{y:.3} ").unwrap();
        }
        svg.push_str("\"/>");
    }
    svg.push_str(
        r#"<text x="5" y="20">hPa</text><text x="250" y="553">Temperature (°C)</text></svg>"#,
    );
    Ok(svg)
}
