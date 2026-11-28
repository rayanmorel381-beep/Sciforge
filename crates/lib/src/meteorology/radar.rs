//! Uncompressed NEXRAD Level III binary message with a digital radial
//! symbology layer (packet 16). Gates retain the product's raw level codes.
#[derive(Debug)]
pub struct RadarSweep<'a> {
    pub product: u16,
    pub first_gate: u16,
    thresholds: [u16; 3],
    pub gate_scale: f64,
    pub radials: Vec<Radial<'a>>,
}
#[derive(Debug)]
pub struct Radial<'a> {
    pub start_deg: f64,
    pub width_deg: f64,
    pub gates: &'a [u8],
}
fn word(b: &[u8], i: usize) -> Result<u16, &'static str> {
    Ok(u16::from_be_bytes(
        b.get(i..)
            .and_then(|s| s.get(..2))
            .ok_or("short radar word")?
            .try_into()
            .unwrap(),
    ))
}
fn long(b: &[u8], i: usize) -> Result<usize, &'static str> {
    Ok(u32::from_be_bytes(
        b.get(i..)
            .and_then(|s| s.get(..4))
            .ok_or("short radar offset")?
            .try_into()
            .unwrap(),
    ) as usize)
}
pub fn level3(data: &[u8]) -> Result<RadarSweep<'_>, &'static str> {
    let product = word(data, 0)?;
    if word(data, 18)? != 65535 || word(data, 30)? != product {
        return Err("invalid product description");
    }
    let offset = long(data, 108)?
        .checked_mul(2)
        .ok_or("invalid block offset")?;
    let block = data.get(offset..).ok_or("missing symbology block")?;
    if word(block, 0)? != 65535
        || word(block, 2)? != 1
        || word(block, 8)? != 1
        || word(block, 10)? != 65535
    {
        return Err("expected single uncompressed symbology layer");
    }
    let block = block
        .get(..long(block, 4)?)
        .ok_or("truncated symbology block")?;
    let layer = block
        .get(16..)
        .and_then(|s| s.get(..long(block, 12).ok()?))
        .ok_or("truncated radar layer")?;
    if word(layer, 0)? != 16 {
        return Err("unsupported radar packet");
    }
    let first_gate = word(layer, 2)?;
    let bins = word(layer, 4)? as usize;
    let gate_scale = f64::from(word(layer, 10)? as i16) * 0.001;
    let count = word(layer, 12)?;
    let mut rest = &layer[14..];
    let mut radials = Vec::new();
    for _ in 0..count {
        let bytes = usize::from(word(rest, 0)?);
        let start_deg = f64::from(word(rest, 2)? as i16) * 0.1;
        let width_deg = f64::from(word(rest, 4)? as i16) * 0.1;
        if bytes < bins || bytes > bins + 1 {
            return Err("unexpected radial gate count");
        }
        let gates = rest.get(6..6 + bytes).ok_or("truncated radial gates")?;
        radials.push(Radial {
            start_deg,
            width_deg,
            gates: &gates[..bins],
        });
        rest = &rest[6 + bytes..];
    }
    if !rest.is_empty() {
        return Err("unexpected trailing packet");
    }
    Ok(RadarSweep {
        product,
        thresholds: [word(data, 60)?, word(data, 62)?, word(data, 64)?],
        first_gate,
        gate_scale,
        radials,
    })
}

#[derive(Debug, PartialEq)]
pub enum Gate {
    Missing,
    RangeFolded,
    Value(f64),
}
pub struct Moment {
    pub name: String,
    pub first_gate_m: f64,
    pub spacing_m: f64,
    pub gates: Vec<Gate>,
}
pub struct VolumeRay {
    pub elevation_number: u8,
    pub elevation_deg: f64,
    pub azimuth_deg: f64,
    pub moments: Vec<Moment>,
}
fn float(b: &[u8], i: usize) -> Result<f64, &'static str> {
    Ok(f64::from(f32::from_bits(long(b, i)? as u32)))
}
/// Read an Archive II volume (raw or bzip2 chunks, message 31, 8/16-bit moments).
pub fn level2(data: &[u8]) -> Result<Vec<VolumeRay>, &'static str> {
    if !data.starts_with(b"AR2V") && !data.starts_with(b"ARCHIVE2") {
        return Err("invalid archive signature");
    }
    let mut rest = data.get(24..).ok_or("short archive header")?;
    let mut decoded = Vec::new();
    if rest.get(4..7) == Some(b"BZh") {
        while !rest.is_empty() {
            let size = (long(rest, 0)? as u32 as i32).unsigned_abs() as usize;
            let frame = rest
                .get(4..)
                .and_then(|b| b.get(..size))
                .ok_or("short compressed archive chunk")?;
            super::radar_bzip::decode(frame, &mut decoded)?;
            rest = &rest[4 + size..];
        }
        rest = &decoded;
    }
    let mut rays = Vec::new();
    while !rest.is_empty() {
        let header = rest.get(12..28).ok_or("short message")?;
        let kind = header[3];
        let halfwords = usize::from(word(header, 0)?);
        let size = if halfwords == 65535 {
            long(header, 12)?.checked_add(12).ok_or("size overflow")?
        } else if matches!(kind, 31 | 29) {
            12 + 2 * halfwords
        } else {
            2432
        };
        let record = rest.get(..size).ok_or("truncated or compressed archive")?;
        rest = &rest[size..];
        if kind != 31 {
            continue;
        }
        let b = record
            .get(28..)
            .filter(|b| b.len() >= 32)
            .ok_or("short radial")?;
        if b[16] != 0 {
            return Err("compressed radial");
        }
        let mut moments = Vec::new();
        for k in 0..usize::from(word(b, 30)?) {
            let ptr = long(b, 32 + 4 * k)?;
            if ptr == 0 {
                continue;
            }
            let m = b
                .get(ptr..)
                .filter(|s| s.len() >= 4)
                .ok_or("invalid moment pointer")?;
            if m[0] != b'D' {
                continue;
            }
            let name = std::str::from_utf8(&m[1..4])
                .map_err(|_| "invalid field name")?
                .trim()
                .to_string();
            let count = usize::from(word(m, 8)?);
            let scale = float(m, 20)?;
            let offset = float(m, 24)?;
            if !scale.is_finite() || scale == 0. || !offset.is_finite() {
                return Err("invalid moment calibration");
            }
            let width = match m[19] {
                8 => 1,
                16 => 2,
                _ => return Err("unsupported gate width"),
            };
            let samples = m.get(28..28 + count * width).ok_or("truncated moment")?;
            let gates = samples
                .chunks_exact(width)
                .map(|c| {
                    match if width == 1 {
                        u16::from(c[0])
                    } else {
                        u16::from_be_bytes([c[0], c[1]])
                    } {
                        0 => Gate::Missing,
                        1 => Gate::RangeFolded,
                        v => Gate::Value((f64::from(v) - offset) / scale),
                    }
                })
                .collect();
            moments.push(Moment {
                name,
                first_gate_m: f64::from(word(m, 10)? as i16),
                spacing_m: f64::from(word(m, 12)?),
                gates,
            });
        }
        rays.push(VolumeRay {
            elevation_number: b[22],
            elevation_deg: float(b, 24)?,
            azimuth_deg: float(b, 12)?,
            moments,
        });
    }
    if rays.is_empty() {
        return Err("no message 31 radials");
    }
    Ok(rays)
}
impl RadarSweep<'_> {
    /// Digital reflectivity in dBZ (32/94/153), or radial velocity in m/s (93/99/154).
    pub fn physical_gate(&self, raw: u8) -> Result<Gate, &'static str> {
        let velocity = match self.product {
            32 | 94 | 153 => false,
            93 | 99 | 154 => true,
            _ => return Err("unsupported level III calibration"),
        };
        if raw == 1 && velocity {
            return Ok(Gate::RangeFolded);
        }
        if raw < 2 || u16::from(raw) - 2 >= self.thresholds[2] {
            return Ok(Gate::Missing);
        }
        Ok(Gate::Value(
            (f64::from(self.thresholds[0] as i16)
                + f64::from(raw - 2) * f64::from(self.thresholds[1]))
                * 0.1,
        ))
    }
}
