//! Channel inventory and overall instrument sensitivity from StationXML.
//! The sensitivity applies at the specified reference frequency.
#[derive(Debug, Default)]
pub struct Channel {
    pub stages: Vec<ResponseStage>,
    pub network: String,
    pub station: String,
    pub location: String,
    pub code: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub elevation_m: Option<f64>,
    pub sample_rate_hz: Option<f64>,
    pub sensitivity: Option<f64>,
    pub reference_hz: Option<f64>,
    pub input_unit: String,
    pub output_unit: String,
}
/// Poles, zeros and stage gain as encoded in StationXML. A digital or
/// non-pole-zero stage must be handled according to its filter type.
#[derive(Debug, Default)]
pub struct ResponseStage {
    pub numerator: Vec<f64>,
    pub denominator: Vec<f64>,
    pub symmetry: String,
    pub input_rate: Option<f64>,
    pub number: u32,
    pub filter_type: String,
    pub transfer_type: String,
    pub normalization: Option<f64>,
    pub gain: Option<f64>,
    pub zeros: Vec<(f64, f64)>,
    pub poles: Vec<(f64, f64)>,
}
fn attribute<'a>(mut text: &'a str, wanted: &str) -> Option<&'a str> {
    while !text.trim().is_empty() {
        let (key, rest) = text.trim_start().split_once('=')?;
        let value = rest.trim_start();
        let quote = value.chars().next()?;
        if !matches!(quote, '\'' | '"') {
            return None;
        }
        let (field, next) = value[1..].split_once(quote)?;
        if key.trim() == wanted {
            return Some(field);
        }
        text = next;
    }
    None
}
pub fn read_channels(mut xml: &str) -> Result<Vec<Channel>, &'static str> {
    let mut stack = Vec::new();
    let mut network = "";
    let mut station = "";
    let mut channel = None;
    let mut channels = Vec::new();
    let mut root_seen = false;
    while let Some((value, rest)) = xml.split_once('<') {
        if let Some(comment) = rest.strip_prefix("!--") {
            xml = comment.split_once("-->").ok_or("unterminated comment")?.1;
            continue;
        }
        let (tag, tail) = rest.split_once('>').ok_or("unterminated XML tag")?;
        xml = tail;
        if tag.starts_with('?') {
            continue;
        }
        if tag.starts_with('!') {
            return Err("unsupported XML declaration");
        }
        let closing = tag.starts_with('/');
        let singleton = tag.ends_with('/');
        let tag = tag.trim_matches('/').trim();
        let (qualified, attrs) = tag.split_once(char::is_whitespace).unwrap_or((tag, ""));
        let key = qualified.rsplit(':').next().unwrap_or(qualified);
        if closing {
            if stack.last() != Some(&key) {
                return Err("unbalanced XML");
            }
            if let Some(c) = channel.as_mut() {
                let c: &mut Channel = c;
                let numeric = || {
                    value
                        .trim()
                        .parse::<f64>()
                        .ok()
                        .filter(|v| v.is_finite())
                        .ok_or("invalid StationXML number")
                };
                match stack.as_slice() {
                    [.., "Channel", "Latitude"] => c.latitude = Some(numeric()?),
                    [.., "Channel", "Longitude"] => c.longitude = Some(numeric()?),
                    [.., "Channel", "Elevation"] => c.elevation_m = Some(numeric()?),
                    [.., "Channel", "SampleRate"] => c.sample_rate_hz = Some(numeric()?),
                    [.., "InstrumentSensitivity", "Value"] => c.sensitivity = Some(numeric()?),
                    [.., "InstrumentSensitivity", "Frequency"] => c.reference_hz = Some(numeric()?),
                    [.., "InstrumentSensitivity", "InputUnits", "Name"] => {
                        c.input_unit = value.trim().into()
                    }
                    [.., "InstrumentSensitivity", "OutputUnits", "Name"] => {
                        c.output_unit = value.trim().into()
                    }
                    [.., "Stage", "FIR", "NumeratorCoefficient"]
                    | [.., "Stage", "Coefficients", "Numerator"] => c
                        .stages
                        .last_mut()
                        .ok_or("missing stage")?
                        .numerator
                        .push(numeric()?),
                    [.., "Stage", "Coefficients", "Denominator"] => c
                        .stages
                        .last_mut()
                        .ok_or("missing stage")?
                        .denominator
                        .push(numeric()?),
                    [.., "Stage", "Coefficients", "CfTransferFunctionType"] => {
                        c.stages.last_mut().ok_or("missing stage")?.transfer_type =
                            value.trim().into()
                    }
                    [.., "Stage", "FIR", "Symmetry"] => {
                        c.stages.last_mut().ok_or("missing stage")?.symmetry = value.trim().into()
                    }
                    [.., "Stage", "Decimation", "InputSampleRate"] => {
                        c.stages.last_mut().ok_or("missing stage")?.input_rate = Some(numeric()?)
                    }
                    [.., "Stage", "StageGain", "Value"] => {
                        if let Some(stage) = c.stages.last_mut() {
                            stage.gain = Some(numeric()?);
                        }
                    }
                    [.., "Stage", "PolesZeros", "PzTransferFunctionType"] => {
                        if let Some(stage) = c.stages.last_mut() {
                            stage.transfer_type = value.trim().into();
                        }
                    }
                    [.., "Stage", "PolesZeros", "NormalizationFactor"] => {
                        if let Some(stage) = c.stages.last_mut() {
                            stage.normalization = Some(numeric()?);
                        }
                    }
                    [
                        ..,
                        "Stage",
                        "PolesZeros",
                        root @ ("Zero" | "Pole"),
                        component @ ("Real" | "Imaginary"),
                    ] => {
                        let stage = c.stages.last_mut().ok_or("missing response stage")?;
                        let roots = if *root == "Zero" {
                            &mut stage.zeros
                        } else {
                            &mut stage.poles
                        };
                        let point = roots.last_mut().ok_or("missing complex root")?;
                        if *component == "Real" {
                            point.0 = numeric()?;
                        } else {
                            point.1 = numeric()?;
                        }
                    }
                    _ => {}
                }
            }
            if key == "Channel" {
                channels.push(channel.take().ok_or("unexpected channel end")?);
            }
            stack.pop();
        } else {
            if stack.is_empty() {
                if root_seen || key != "FDSNStationXML" {
                    return Err("invalid StationXML root");
                }
                root_seen = true;
            }
            let code = || attribute(attrs, "code").ok_or("missing code");
            if let Some(c) = channel.as_mut() {
                match (stack.as_slice(), key) {
                    ([.., "Channel", "Response"], "Stage") => {
                        let number = attribute(attrs, "number")
                            .ok_or("missing response stage number")?
                            .parse()
                            .map_err(|_| "invalid stage number")?;
                        c.stages.push(ResponseStage {
                            number,
                            ..Default::default()
                        });
                    }
                    (
                        [.., "Response", "Stage"],
                        "PolesZeros" | "FIR" | "Coefficients" | "ResponseList" | "Polynomial",
                    ) => {
                        c.stages
                            .last_mut()
                            .ok_or("missing response stage")?
                            .filter_type = key.into();
                    }
                    ([.., "Stage", "PolesZeros"], "Pole" | "Zero") => {
                        let stage = c.stages.last_mut().ok_or("missing response stage")?;
                        let roots = if key == "Zero" {
                            &mut stage.zeros
                        } else {
                            &mut stage.poles
                        };
                        roots.push((0., 0.));
                    }
                    _ => {}
                }
            }
            match (stack.last(), key) {
                (Some(&"FDSNStationXML"), "Network") => network = code()?,
                (Some(&"Network"), "Station") => station = code()?,
                (Some(&"Station"), "Channel") => {
                    let c = Channel {
                        network: network.into(),
                        station: station.into(),
                        location: attribute(attrs, "locationCode").unwrap_or("").into(),
                        code: code()?.into(),
                        ..Default::default()
                    };
                    if singleton {
                        channels.push(c);
                    } else {
                        channel = Some(c);
                    }
                }
                _ => {}
            }
            if !singleton {
                stack.push(key);
            }
        }
    }
    if !root_seen || !stack.is_empty() || !xml.trim().is_empty() {
        return Err("incomplete StationXML");
    }
    Ok(channels)
}

impl Channel {
    /// Builds the waveform correction for one analog pole-zero stage mapping
    /// ground motion directly to counts. Rejects other response chains.
    pub fn analog_response(&self) -> Result<super::waveform::StationResponse, &'static str> {
        use super::waveform::{GroundMotionUnit, StationResponse};
        let [stage] = self.stages.as_slice() else {
            return Err("expected one analog response stage");
        };
        if stage.filter_type != "PolesZeros"
            || stage.transfer_type != "LAPLACE (RADIANS/SECOND)"
            || !matches!(
                self.output_unit.to_ascii_uppercase().as_str(),
                "COUNTS" | "COUNT"
            )
        {
            return Err("unsupported response transfer or units");
        }
        let unit = match self.input_unit.to_ascii_uppercase().as_str() {
            "M" => GroundMotionUnit::Metres,
            "M/S" => GroundMotionUnit::MetresPerSecond,
            "M/S**2" | "M/S^2" => GroundMotionUnit::MetresPerSecondSquared,
            _ => return Err("unsupported ground motion unit"),
        };
        let gain = stage.normalization.ok_or("missing normalization")?
            * stage.gain.ok_or("missing gain")?;
        if gain == 0. || !gain.is_finite() {
            return Err("invalid response gain");
        }
        Ok(StationResponse {
            channel: self.code.clone(),
            unit,
            gain,
            zeros: stage.zeros.clone(),
            poles: stage.poles.clone(),
        })
    }
}

impl Channel {
    /// Counts per input unit, preserving the phase of causal FIR coefficients.
    pub fn frequency_response(&self, hz: f64) -> Result<(f64, f64), &'static str> {
        type Z = (f64, f64);
        let mul = |(a, b): Z, (c, d): Z| (a * c - b * d, a * d + b * c);
        let div = |(a, b): Z, (c, d): Z| {
            let q = c * c + d * d;
            ((a * c + b * d) / q, (b * c - a * d) / q)
        };
        if !hz.is_finite() || hz < 0. || self.stages.is_empty() {
            return Err("invalid frequency or missing stages");
        }
        let mut total = (1., 0.);
        for s in &self.stages {
            let digital = || {
                let fs = s
                    .input_rate
                    .filter(|x| x.is_finite() && *x > 0.)
                    .ok_or("missing stage input rate")?;
                let (sin, cos) = (std::f64::consts::TAU * hz / fs).sin_cos();
                Ok::<Z, &'static str>((cos, sin))
            };
            let gain = s.gain.ok_or("missing stage gain")?;
            let mut value = (gain, 0.);
            match s.filter_type.as_str() {
                "" => {}
                "PolesZeros" => {
                    let z = match s.transfer_type.as_str() {
                        "LAPLACE (RADIANS/SECOND)" => (0., std::f64::consts::TAU * hz),
                        "LAPLACE (HERTZ)" => (0., hz),
                        "DIGITAL (Z-TRANSFORM)" => digital()?,
                        _ => return Err("unknown pole-zero transfer"),
                    };
                    value = mul(value, (s.normalization.ok_or("missing normalization")?, 0.));
                    for &(a, b) in &s.zeros {
                        value = mul(value, (z.0 - a, z.1 - b));
                    }
                    for &(a, b) in &s.poles {
                        value = div(value, (z.0 - a, z.1 - b));
                    }
                }
                "FIR" | "Coefficients" => {
                    if s.filter_type == "Coefficients" && s.transfer_type != "DIGITAL" {
                        return Err("unsupported coefficient transfer");
                    }
                    let (a, b) = digital()?;
                    let z = (a, -b);
                    let poly = |coeff: &[f64]| {
                        coeff.iter().rev().fold((0., 0.), |v, c| {
                            let (x, y) = mul(v, z);
                            (x + c, y)
                        })
                    };
                    let mut num = s.numerator.clone();
                    if num.is_empty() {
                        return Err("empty numerator");
                    }
                    match s.symmetry.as_str() {
                        "" | "NONE" => {}
                        "EVEN" => num.extend(s.numerator.iter().rev()),
                        "ODD" => num.extend(s.numerator[..num.len() - 1].iter().rev()),
                        _ => return Err("unknown FIR symmetry"),
                    }
                    value = mul(value, poly(&num));
                    if !s.denominator.is_empty() {
                        value = div(value, poly(&s.denominator));
                    }
                }
                _ => return Err("unsupported station response stage"),
            }
            total = mul(total, value);
        }
        if !total.0.is_finite() || !total.1.is_finite() {
            return Err("singular response");
        }
        Ok(total)
    }
    pub fn correct_counts(
        &self,
        counts: &[f64],
        sample_rate: f64,
        water_level: f64,
    ) -> Option<Vec<f64>> {
        super::waveform::remove_response(counts, sample_rate, water_level, |f| {
            self.frequency_response(f).unwrap_or((f64::NAN, f64::NAN))
        })
    }
}
