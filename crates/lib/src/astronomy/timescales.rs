//! UTC expressed as a modified Julian day and SI seconds within that UTC day.
//! EOP input is UT1−UTC at UTC midnight, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Utc {
    pub mjd: i32,
    pub seconds: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scale {
    Tai,
    Tt,
    Ut1,
}
/// Day and seconds within a uniform 86400-second day. Splitting the parts
/// preserves submicrosecond precision at contemporary Julian dates.
#[derive(Clone, Copy, Debug)]
pub struct Uniform {
    pub mjd: i32,
    pub seconds: f64,
}
pub struct Tables<'a> {
    /// Effective UTC midnight MJD and TAI−UTC after the step (s).
    pub leaps: &'a [(i32, i32)],
    pub dut1: &'a [(i32, f64)],
}
impl Tables<'_> {
    fn offset(&self, day: i32) -> Option<i32> {
        self.leaps
            .partition_point(|x| x.0 <= day)
            .checked_sub(1)
            .map(|i| self.leaps[i].1)
    }
    fn length(&self, d: i32) -> Option<f64> {
        Some(86400. + (f64::from(self.offset(d.checked_add(1)?)?) - f64::from(self.offset(d)?)))
    }
    fn shift(&self, day: i32, s: f64, scale: Scale) -> Option<f64> {
        let leap = f64::from(self.offset(day)?);
        match scale {
            Scale::Tai => Some(leap),
            Scale::Tt => Some(leap + 32.184),
            Scale::Ut1 => {
                let i = self.dut1.partition_point(|x| x.0 <= day).checked_sub(1)?;
                let &(a, ua) = self.dut1.get(i)?;
                if a == day && s == 0. {
                    return Some(ua);
                }
                let &(b, ub) = self.dut1.get(i + 1)?;
                let offset_a = f64::from(self.offset(a)?);
                let offset_b = f64::from(self.offset(b)?);
                let elapsed = (f64::from(day) - f64::from(a)) * 86400. + leap - offset_a + s;
                let total = (f64::from(b) - f64::from(a)) * 86400. + offset_b - offset_a;
                Some(ua - offset_a + leap + (ub - offset_b - ua + offset_a) * elapsed / total)
            }
        }
    }
    pub fn from_utc(&self, utc: Utc, scale: Scale) -> Option<Uniform> {
        if !utc.seconds.is_finite() || !(0. ..self.length(utc.mjd)?).contains(&utc.seconds) {
            return None;
        }
        let s = utc.seconds + self.shift(utc.mjd, utc.seconds, scale)?;
        if !s.is_finite() {
            return None;
        }
        Some(Uniform {
            mjd: utc.mjd.checked_add(s.div_euclid(86400.) as i32)?,
            seconds: s.rem_euclid(86400.),
        })
    }
    pub fn to_utc(&self, t: Uniform, scale: Scale) -> Option<Utc> {
        if !(0. ..86400.).contains(&t.seconds) {
            return None;
        }
        for delta in [-1, 0, 1] {
            let Some(d) = t.mjd.checked_add(delta) else {
                continue;
            };
            let Some(base) = self.shift(d, 0., scale) else {
                continue;
            };
            let target = t.seconds - f64::from(delta) * 86400.;
            let mut s = target - base;
            for _ in 0..4 {
                let Some(v) = self.shift(d, s, scale) else {
                    break;
                };
                s = target - v;
            }
            if (0. ..self.length(d)?).contains(&s) {
                let utc = Utc { mjd: d, seconds: s };
                let Some(mapped) = self.from_utc(utc, scale) else {
                    continue;
                };
                if mapped.mjd == t.mjd && (mapped.seconds - t.seconds).abs() < 1e-8 {
                    return Some(utc);
                }
            }
        }
        None
    }
}
/// Post-1972 steps from USNO tai-utc.dat. Supply an updated table for future changes.
pub const HISTORICAL_LEAPS: &[(i32, i32)] = &[
    (41317, 10),
    (41499, 11),
    (41683, 12),
    (42048, 13),
    (42413, 14),
    (42778, 15),
    (43144, 16),
    (43509, 17),
    (43874, 18),
    (44239, 19),
    (44786, 20),
    (45151, 21),
    (45516, 22),
    (46247, 23),
    (47161, 24),
    (47892, 25),
    (48257, 26),
    (48804, 27),
    (49169, 28),
    (49534, 29),
    (50083, 30),
    (50630, 31),
    (51179, 32),
    (53736, 33),
    (54832, 34),
    (56109, 35),
    (57204, 36),
    (57754, 37),
];

/// Parse DUT1 at UTC midnight from IERS finals2000A fixed-column records.
/// Prefer final Bulletin B values; use Bulletin A where B is unavailable.
pub fn read_iers_dut1(text: &str) -> Result<Vec<(i32, f64)>, &'static str> {
    let mut rows = Vec::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        if !line.is_ascii() {
            return Err("non-ASCII EOP record");
        }
        let day = line
            .get(7..15)
            .ok_or("short EOP record")?
            .trim()
            .parse::<f64>()
            .map_err(|_| "invalid EOP date")?;
        let value = line
            .get(154..165)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or_else(|| line.get(58..68).map(str::trim).filter(|s| !s.is_empty()));
        let Some(value) = value else {
            continue;
        };
        let dut1 = value.parse::<f64>().map_err(|_| "invalid DUT1")?;
        if !dut1.is_finite()
            || day.fract() != 0.
            || day.abs() > i32::MAX as f64
            || rows.last().is_some_and(|&(d, _)| d >= day as i32)
        {
            return Err("invalid or unsorted EOP");
        }
        rows.push((day as i32, dut1));
    }
    if rows.is_empty() {
        return Err("no DUT1 records");
    }
    Ok(rows)
}
