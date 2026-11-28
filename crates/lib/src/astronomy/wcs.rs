//! Equatorial zenithal projections, including TAN with SIP distortion. Pixel coordinates
//! follow FITS convention (first pixel centre is 1,1). Angles are degrees.
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct TanWcs {
    projection: String,
    sip: [Vec<(i32, i32, f64)>; 2],
    pixel: [f64; 2],
    center: [f64; 2],
    cd: [[f64; 2]; 2],
}

impl TanWcs {
    /// Reads 80-byte cards through END from the start of a FITS HDU.
    pub fn from_fits_header(data: &[u8]) -> Result<Self, &'static str> {
        let mut fields = BTreeMap::new();
        let mut ended = false;
        for card in data.chunks_exact(80) {
            if !card.is_ascii() {
                return Err("non-ASCII FITS header");
            }
            let card = std::str::from_utf8(card).map_err(|_| "invalid card")?;
            let key = card[..8].trim();
            if key == "END" {
                ended = true;
                break;
            }
            if &card[8..10] == "= " {
                fields.insert(
                    key,
                    card[10..]
                        .split('/')
                        .next()
                        .unwrap_or("")
                        .trim()
                        .trim_matches('\'')
                        .trim(),
                );
            }
        }
        let ra = fields.get("CTYPE1").and_then(|s| s.strip_prefix("RA---"));
        let dec = fields.get("CTYPE2").and_then(|s| s.strip_prefix("DEC--"));
        if !ended
            || ra != dec
            || !matches!(ra, Some("TAN" | "TAN-SIP" | "SIN" | "ARC" | "STG" | "ZEA"))
        {
            return Err("unsupported celestial projection");
        }
        let projection = ra.unwrap().to_owned();
        if fields.keys().any(|k| {
            k.starts_with("CROTA")
                || k.starts_with("PV")
                || k.starts_with("CPDIS")
                || k.starts_with("D2IM")
        }) || ["CUNIT1", "CUNIT2"]
            .iter()
            .any(|k| fields.get(k).is_some_and(|v| *v != "deg"))
        {
            return Err("unsupported WCS rotation, distortion or units");
        }
        let number = |key: &str, default: Option<f64>| -> Result<f64, &'static str> {
            let value = match fields.get(key) {
                Some(v) => v
                    .replace('D', "E")
                    .parse()
                    .map_err(|_| "invalid WCS number")?,
                None => default.ok_or("missing WCS keyword")?,
            };
            if value.is_finite() {
                Ok(value)
            } else {
                Err("non-finite WCS keyword")
            }
        };
        if number("LONPOLE", Some(180.))? != 180. {
            return Err("unsupported pole orientation");
        }
        let pixel = [number("CRPIX1", None)?, number("CRPIX2", None)?];
        let center = [
            number("CRVAL1", None)?.to_radians(),
            number("CRVAL2", None)?.to_radians(),
        ];
        let mut cd = [[0.; 2]; 2];
        let has_cd = ["CD1_1", "CD1_2", "CD2_1", "CD2_2"]
            .iter()
            .any(|k| fields.contains_key(k));
        for (i, row) in cd.iter_mut().enumerate() {
            for (j, val) in row.iter_mut().enumerate() {
                let suffix = format!("{}_{}", i + 1, j + 1);
                *val = if has_cd {
                    number(&format!("CD{suffix}"), Some(0.))?
                } else {
                    number(&format!("CDELT{}", i + 1), Some(1.))?
                        * number(&format!("PC{suffix}"), Some(if i == j { 1. } else { 0. }))?
                };
            }
        }
        let det = cd[0][0] * cd[1][1] - cd[1][0] * cd[0][1];
        if !det.is_finite() || det == 0. || center[1].abs() > std::f64::consts::FRAC_PI_2 {
            return Err("invalid WCS transform");
        }
        let mut sip = [Vec::new(), Vec::new()];
        if projection == "TAN-SIP" {
            for (i, axis) in ["A", "B"].iter().enumerate() {
                let order = number(&format!("{axis}_ORDER"), None)?;
                if order.fract() != 0. || !(2. ..=9.).contains(&order) {
                    return Err("unsupported SIP order");
                }
                for m in 0..=order as i32 {
                    for n in 0..=order as i32 - m {
                        let v = number(&format!("{axis}_{m}_{n}"), Some(0.))?;
                        if v != 0. {
                            sip[i].push((m, n, v));
                        }
                    }
                }
            }
        }
        Ok(Self {
            pixel,
            center,
            cd,
            projection,
            sip,
        })
    }
    fn distortion(&self, x: f64, y: f64) -> [[f64; 3]; 2] {
        self.sip.each_ref().map(|poly| {
            let mut out = [0.; 3];
            for &(m, n, c) in poly {
                out[0] += c * x.powi(m) * y.powi(n);
                if m > 0 {
                    out[1] += c * f64::from(m) * x.powi(m - 1) * y.powi(n);
                }
                if n > 0 {
                    out[2] += c * f64::from(n) * x.powi(m) * y.powi(n - 1);
                }
            }
            out
        })
    }
    pub fn pixel_to_sky(&self, x: f64, y: f64) -> [f64; 2] {
        let (x, y) = (x - self.pixel[0], y - self.pixel[1]);
        let d = self.distortion(x, y);
        let offset = |row: [f64; 2]| (row[0] * (x + d[0][0]) + row[1] * (y + d[1][0])).to_radians();
        let (mut u, mut v) = (offset(self.cd[0]), offset(self.cd[1]));
        let radius = u.hypot(v);
        if radius == 0. {
            return [
                self.center[0].to_degrees().rem_euclid(360.),
                self.center[1].to_degrees(),
            ];
        }
        let angle = match self.projection.as_str() {
            "SIN" => radius.asin(),
            "ARC" if radius <= std::f64::consts::PI => radius,
            "ARC" => f64::NAN,
            "ZEA" => 2. * (radius / 2.).asin(),
            "STG" => 2. * (radius / 2.).atan(),
            _ => radius.atan(),
        };
        let z = angle.cos();
        u *= angle.sin() / radius;
        v *= angle.sin() / radius;
        let (s, c) = self.center[1].sin_cos();
        let a = z * c - v * s;
        [
            (self.center[0] + u.atan2(a)).to_degrees().rem_euclid(360.),
            (z * s + v * c).atan2(a.hypot(u)).to_degrees(),
        ]
    }
    pub fn sky_to_pixel(&self, ra: f64, dec: f64) -> Option<[f64; 2]> {
        if !ra.is_finite() || !dec.is_finite() || dec.abs() > 90. {
            return None;
        }
        let (s, c) = self.center[1].sin_cos();
        let (sd, cd) = dec.to_radians().sin_cos();
        let (sa, ca) = (ra.to_radians() - self.center[0]).sin_cos();
        let denom = s * sd + c * cd * ca;
        let east = cd * sa;
        let north = c * sd - s * cd * ca;
        let radial = east.hypot(north);
        let angle = radial.atan2(denom);
        let scale = match self.projection.as_str() {
            "SIN" if denom >= 0. => 1.,
            "ARC" if radial > 1e-15 => angle / radial,
            "ARC" if denom > 0. => 1.,
            "STG" if 1. + denom > 0. => 2. / (1. + denom),
            "ZEA" if 1. + denom > 0. => (2. / (1. + denom)).sqrt(),
            "TAN" | "TAN-SIP" if denom > 0. => 1. / denom,
            _ => return None,
        };
        let (u, v) = ((east * scale).to_degrees(), (north * scale).to_degrees());
        let [[a, b], [e, f]] = self.cd;
        let det = a * f - b * e;
        let (tx, ty) = ((f * u - b * v) / det, (a * v - e * u) / det);
        let (mut x, mut y) = (tx, ty);
        for _ in 0..32 {
            let [[du, ux, uy], [dv, vx, vy]] = self.distortion(x, y);
            let (rx, ry) = (x + du - tx, y + dv - ty);
            if rx.abs().max(ry.abs()) < 1e-9 {
                return Some([self.pixel[0] + x, self.pixel[1] + y]);
            }
            let jac = (1. + ux) * (1. + vy) - uy * vx;
            if jac == 0. || !jac.is_finite() {
                return None;
            }
            x -= ((1. + vy) * rx - uy * ry) / jac;
            y -= ((1. + ux) * ry - vx * rx) / jac;
        }
        None
    }
}
