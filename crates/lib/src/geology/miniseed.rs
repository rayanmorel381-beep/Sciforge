//! miniSEED 3 records with numeric samples (plain, Steim-1 or Steim-2).
#[derive(Debug)]
pub struct TraceRecord<'a> {
    pub source_id: &'a str,
    pub year: u16,
    pub ordinal_day: u16,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub nanosecond: u32,
    pub sample_rate_hz: f64,
    pub samples: Vec<f64>,
}
pub fn read_record(bytes: &[u8]) -> Result<(TraceRecord<'_>, &[u8]), &'static str> {
    let h = bytes.get(..40).ok_or("truncated miniSEED header")?;
    if &h[..3] != b"MS\x03" {
        return Err("expected miniSEED 3");
    }
    let u16_at = |i| u16::from_le_bytes([h[i], h[i + 1]]);
    let u32_at = |i| u32::from_le_bytes([h[i], h[i + 1], h[i + 2], h[i + 3]]);
    let id_end = 40 + usize::from(h[33]);
    let payload_start = id_end + usize::from(u16_at(34));
    let end = payload_start
        .checked_add(u32_at(36) as usize)
        .ok_or("record too large")?;
    let record = bytes.get(..end).ok_or("truncated miniSEED record")?;
    let mut crc = !0u32;
    for (i, &b) in record.iter().enumerate() {
        crc ^= u32::from(if (28..32).contains(&i) { 0 } else { b });
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0x82f63b78 & 0u32.wrapping_sub(crc & 1));
        }
    }
    if !crc != u32_at(28) {
        return Err("miniSEED CRC-32C mismatch");
    }
    let samples = if matches!(h[15], 10 | 11) {
        decode_steim(&record[payload_start..], h[15], u32_at(24) as usize)?
    } else {
        let width = match h[15] {
            1 => 2,
            3 | 4 => 4,
            5 => 8,
            _ => return Err("unsupported miniSEED encoding"),
        };
        if (u32_at(24) as usize).checked_mul(width) != Some(end - payload_start) {
            return Err("inconsistent sample count");
        }
        record[payload_start..]
            .chunks_exact(width)
            .map(|x| match h[15] {
                1 => i16::from_le_bytes(x.try_into().unwrap()) as f64,
                3 => i32::from_le_bytes(x.try_into().unwrap()) as f64,
                4 => f32::from_le_bytes(x.try_into().unwrap()) as f64,
                _ => f64::from_le_bytes(x.try_into().unwrap()),
            })
            .collect()
    };
    let rate = f64::from_le_bytes(h[16..24].try_into().unwrap());
    let source_id =
        std::str::from_utf8(&record[40..id_end]).map_err(|_| "invalid source identifier")?;
    let (year, ordinal_day) = (u16_at(8), u16_at(10));
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    if ordinal_day == 0
        || ordinal_day > 365 + u16::from(leap)
        || h[12] > 23
        || h[13] > 59
        || h[14] > 60
        || u32_at(4) >= 1_000_000_000
        || !rate.is_finite()
        || rate == 0.
    {
        return Err("invalid timestamp or sample rate");
    }
    Ok((
        TraceRecord {
            source_id,
            year,
            ordinal_day,
            hour: h[12],
            minute: h[13],
            second: h[14],
            nanosecond: u32_at(4),
            sample_rate_hz: if rate < 0. { -1. / rate } else { rate },
            samples,
        },
        &bytes[end..],
    ))
}

fn decode_steim(payload: &[u8], encoding: u8, count: usize) -> Result<Vec<f64>, &'static str> {
    if payload.is_empty() || !payload.len().is_multiple_of(64) || count == 0 {
        return Err("invalid Steim frame length");
    }
    let word = |bytes: &[u8]| u32::from_be_bytes(bytes.try_into().unwrap());
    let mut sample = word(&payload[4..8]) as i32;
    let end = word(&payload[8..12]) as i32;
    let mut output = Vec::new();
    for (frame_idx, frame) in payload.chunks_exact(64).enumerate() {
        let control = word(&frame[..4]);
        for (i, bytes) in frame
            .chunks_exact(4)
            .enumerate()
            .skip(if frame_idx == 0 { 3 } else { 1 })
        {
            let code = (control >> (30 - 2 * i)) & 3;
            let packed = word(bytes);
            let (n, width) = match (encoding, code, packed >> 30) {
                (_, 0, _) => continue,
                (_, 1, _) => (4, 8),
                (10, 2, _) => (2, 16),
                (10, 3, _) => (1, 32),
                (11, 2, 1) => (1, 30),
                (11, 2, 2) => (2, 15),
                (11, 2, 3) => (3, 10),
                (11, 3, 0) => (5, 6),
                (11, 3, 1) => (6, 5),
                (11, 3, 2) => (7, 4),
                _ => return Err("invalid Steim packing code"),
            };
            for j in (0..n).rev() {
                if output.len() == count {
                    break;
                }
                let diff = (((packed >> (j * width)) << (32 - width)) as i32) >> (32 - width);
                // First difference bridges the previous record. X0 is already absolute.
                if !output.is_empty() {
                    sample = sample.wrapping_add(diff);
                }
                output.push(f64::from(sample));
            }
        }
    }
    if output.len() != count || sample != end {
        return Err("Steim integration mismatch");
    }
    Ok(output)
}

/// Waveform and timing metadata for a miniSEED 2 fixed-header record.
/// The start fields precede the optional time corrections returned separately.
pub struct LegacyRecord<'a> {
    pub network: &'a str,
    pub station: &'a str,
    pub location: &'a str,
    pub channel: &'a str,
    pub year: u16,
    pub ordinal_day: u16,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub fractional_ns: u32,
    pub correction_ns: i64,
    pub sample_rate_hz: f64,
    pub samples: Vec<f64>,
}
/// Big-endian fixed header, blockette 1000, and plain numeric or Steim data.
pub fn read_record_v2(data: &[u8]) -> Result<(LegacyRecord<'_>, &[u8]), &'static str> {
    let h = data.get(..48).ok_or("short SEED 2 header")?;
    if !matches!(h[6], b'D' | b'R' | b'Q' | b'M') {
        return Err("invalid fixed header");
    }
    let word = |i: usize| u16::from_be_bytes([h[i], h[i + 1]]);
    let start = usize::from(word(44));
    let header = data.get(..start).ok_or("invalid data offset")?;
    let mut offset = usize::from(word(46));
    let mut format = None;
    let mut extra_us = 0;
    let factor = |v: i16| {
        if v < 0 {
            -1. / f64::from(v)
        } else {
            f64::from(v)
        }
    };
    let mut rate = factor(word(32) as i16) * factor(word(34) as i16);
    while offset != 0 {
        if offset < 48 {
            return Err("invalid blockette offset");
        }
        let b = header
            .get(offset..)
            .filter(|b| b.len() >= 4)
            .ok_or("short blockette")?;
        let next = usize::from(u16::from_be_bytes([b[2], b[3]]));
        if next != 0 && next <= offset {
            return Err("invalid blockette chain");
        }
        match u16::from_be_bytes([b[0], b[1]]) {
            1000 if b.len() >= 8 => format = Some((b[4], b[5], b[6])),
            1001 if b.len() >= 8 => extra_us = i64::from(b[5] as i8),
            100 if b.len() >= 12 => {
                rate = f64::from(f32::from_be_bytes(b[4..8].try_into().unwrap()))
            }
            1000 | 1001 | 100 => return Err("short blockette"),
            _ => {}
        }
        offset = next;
    }
    let (encoding, endian, exponent) = format.ok_or("missing blockette 1000")?;
    let size = 1usize
        .checked_shl(exponent.into())
        .ok_or("invalid record length")?;
    let payload = data.get(start..size).ok_or("short SEED 2 record")?;
    if endian > 1 || !(rate > 0. && rate.is_finite()) {
        return Err("invalid byte order or rate");
    }
    let count = usize::from(word(30));
    let samples = if matches!(encoding, 10 | 11) {
        if endian != 1 {
            return Err("unsupported little-endian Steim frames");
        }
        decode_steim(payload, encoding, count)?
    } else {
        let width = match encoding {
            1 => 2,
            3 | 4 => 4,
            5 => 8,
            _ => return Err("unsupported SEED 2 encoding"),
        };
        let bytes = payload.get(..count * width).ok_or("truncated samples")?;
        let mut out = Vec::with_capacity(count);
        for chunk in bytes.chunks_exact(width) {
            let mut b = [0u8; 8];
            b[..width].copy_from_slice(chunk);
            if endian == 0 {
                b[..width].reverse();
            }
            out.push(match encoding {
                1 => f64::from(i16::from_be_bytes(b[..2].try_into().unwrap())),
                3 => f64::from(i32::from_be_bytes(b[..4].try_into().unwrap())),
                4 => f64::from(f32::from_be_bytes(b[..4].try_into().unwrap())),
                _ => f64::from_be_bytes(b),
            });
        }
        out
    };
    let code = |r: std::ops::Range<usize>| {
        std::str::from_utf8(&h[r])
            .map(str::trim)
            .map_err(|_| "invalid SEED channel code")
    };
    let adjustment = if h[36] & 2 == 0 {
        i64::from(i32::from_be_bytes(h[40..44].try_into().unwrap())) * 100000
    } else {
        0
    };
    if word(28) > 9999 || word(22) == 0 || word(22) > 366 || h[24] > 23 || h[25] > 59 || h[26] > 60
    {
        return Err("invalid SEED time");
    }
    Ok((
        LegacyRecord {
            network: code(18..20)?,
            station: code(8..13)?,
            location: code(13..15)?,
            channel: code(15..18)?,
            year: word(20),
            ordinal_day: word(22),
            hour: h[24],
            minute: h[25],
            second: h[26],
            fractional_ns: u32::from(word(28)) * 100000,
            correction_ns: adjustment + extra_us * 1000,
            sample_rate_hz: rate,
            samples,
        },
        &data[size..],
    ))
}
