//! Spherical, piecewise-constant ray integration. Pure P or S turning
//! branches, without reflections or mode conversions. Radii and paths in km.
#[derive(Clone, Copy)]
pub enum Wave {
    P,
    S,
}
#[derive(Clone, Copy)]
pub struct Shell {
    pub outer_km: f64,
    pub inner_km: f64,
    pub velocity_km_s: f64,
}
pub struct Arrival {
    pub time_s: f64,
    pub ray_parameter_s: f64,
    pub path: Vec<(f64, f64)>,
}
/// IASP91 (Kennett & Engdahl 1991), from the ObsPy TauP data distribution. Sample linear gradients at shell midpoints.
pub fn iasp91(wave: Wave) -> Vec<Shell> {
    let rows: Vec<Vec<f64>> = include_str!("iasp91.tvel")
        .lines()
        .skip(2)
        .map(|l| l.split_whitespace().map(|x| x.parse().unwrap()).collect())
        .collect();
    let col = match wave {
        Wave::P => 1,
        Wave::S => 2,
    };
    let mut shells = Vec::new();
    for pair in rows.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let dz = b[0] - a[0];
        let n = (dz / 5.).ceil() as usize;
        for i in 0..n {
            let f = i as f64 / n as f64;
            let step = 1. / n as f64;
            shells.push(Shell {
                outer_km: 6371. - a[0] - dz * f,
                inner_km: 6371. - a[0] - dz * (f + step),
                velocity_km_s: a[col] + (f + step / 2.) * (b[col] - a[col]),
            });
        }
    }
    shells
}
/// Rays emitted downwards at source_depth_km and received at the surface.
/// Each path point is (angular distance in degrees, depth in km).
pub fn turning_arrivals(shells: &[Shell], source_depth_km: f64, distance_deg: f64) -> Vec<Arrival> {
    if shells.is_empty()
        || !(0. ..=180.).contains(&distance_deg)
        || source_depth_km < 0.
        || !source_depth_km.is_finite()
    {
        return vec![];
    }
    let radius = shells[0].outer_km;
    let source = radius - source_depth_km;
    let target = distance_deg.to_radians();
    let mut arrivals = Vec::new();
    let mut upper = f64::INFINITY;
    for (k, s) in shells.iter().enumerate() {
        let v = s.velocity_km_s;
        if !(v > 0. && s.outer_km > s.inner_km && s.inner_km >= 0.) {
            break;
        }
        upper = upper.min(s.outer_km / v);
        let lo = s.inner_km / v;
        let hi = upper.min(source.min(s.outer_km) / v);
        if lo < hi && source >= s.inner_km {
            let trace = |p: f64, save: bool| {
                let mut time = 0.;
                let mut angle = 0.;
                let mut path = Vec::new();
                if save {
                    path.push((0., source_depth_km));
                }
                let mut segment = |sh: &Shell, outer: f64, inner: f64, down: bool| {
                    let b = p * sh.velocity_km_s;
                    let inner = inner.max(b);
                    if outer <= inner {
                        return;
                    }
                    let acos = |r: f64| {
                        if r == 0. {
                            0.
                        } else {
                            (b / r).clamp(0., 1.).acos()
                        }
                    };
                    angle += acos(outer) - acos(inner);
                    time += ((outer * outer - b * b).max(0.).sqrt()
                        - (inner * inner - b * b).max(0.).sqrt())
                        / sh.velocity_km_s;
                    if save {
                        path.push((
                            angle.to_degrees(),
                            radius - if down { inner } else { outer },
                        ));
                    }
                };
                for sh in &shells[..=k] {
                    segment(sh, sh.outer_km.min(source), sh.inner_km, true);
                }
                for sh in shells[..=k].iter().rev() {
                    segment(sh, sh.outer_km, sh.inner_km, false);
                }
                (
                    angle,
                    Arrival {
                        time_s: time,
                        ray_parameter_s: p,
                        path,
                    },
                )
            };
            let (mut a, mut b) = (lo.max(1e-12), hi);
            let fa = trace(a, false).0 - target;
            let fb = trace(b, false).0 - target;
            if fa * fb <= 0. {
                for _ in 0..42 {
                    let mid = (a + b) / 2.;
                    if (trace(mid, false).0 - target) * fa > 0. {
                        a = mid;
                    } else {
                        b = mid;
                    }
                }
                let (angle, arrival) = trace((a + b) / 2., true);
                if (angle - target).abs() < 1e-6 {
                    arrivals.push(arrival);
                }
            }
        }
        upper = upper.min(lo);
    }
    arrivals.sort_by(|a, b| a.time_s.total_cmp(&b.time_s));
    arrivals
}
