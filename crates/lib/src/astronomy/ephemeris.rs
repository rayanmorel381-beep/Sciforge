//! Approximate heliocentric positions using JPL's 1800–2050 fitted elements.
//! Source: <https://ssd.jpl.nasa.gov/planets/approx_pos.html>, table 1.
#[derive(Clone, Copy)]
pub enum Body {
    Mercury,
    Venus,
    EarthMoonBarycenter,
    Mars,
    Jupiter,
    Saturn,
    Uranus,
    Neptune,
}
pub struct State {
    pub position_au: [f64; 3],
    pub velocity_au_per_day: [f64; 3],
}
pub enum Frame {
    EclipticJ2000,
    EquatorialJ2000,
}
/// Julian date on the TDB scale. Velocity is the centered derivative of the fitted model.
pub fn state(body: Body, jd_tdb: f64, frame: Frame) -> Option<State> {
    if !(2378496.5..=2469807.5).contains(&jd_tdb) {
        return None;
    }
    let position = |offset: f64| {
        let t = (jd_tdb - 2451545.0 + offset) / 36525.;
        let [a, e, i, l, p, node] = std::array::from_fn(|k| {
            ELEMENTS[body as usize][0][k] + t * ELEMENTS[body as usize][1][k]
        });
        let m = (l - p).to_radians() % std::f64::consts::TAU;
        let mut anomaly = m;
        for _ in 0..12 {
            anomaly -= (anomaly - e * anomaly.sin() - m) / (1. - e * anomaly.cos());
        }
        let x = a * (anomaly.cos() - e);
        let y = a * (1. - e * e).sqrt() * anomaly.sin();
        let (sw, cw) = (p - node).to_radians().sin_cos();
        let (sn, cn) = node.to_radians().sin_cos();
        let (si, ci) = i.to_radians().sin_cos();
        let u = cw * x - sw * y;
        let v = sw * x + cw * y;
        let [x, y, z] = [cn * u - sn * ci * v, sn * u + cn * ci * v, si * v];
        match frame {
            Frame::EclipticJ2000 => [x, y, z],
            Frame::EquatorialJ2000 => {
                let (s, c) = 23.43928_f64.to_radians().sin_cos();
                [x, c * y - s * z, s * y + c * z]
            }
        }
    };
    let (before, after) = (position(-0.001), position(0.001));
    Some(State {
        position_au: position(0.),
        velocity_au_per_day: std::array::from_fn(|i| (after[i] - before[i]) / 0.002),
    })
}
const ELEMENTS: [[[f64; 6]; 2]; 8] = [
    [
        [
            0.38709927,
            0.20563593,
            7.00497902,
            252.2503235,
            77.45779628,
            48.33076593,
        ],
        [
            3.7e-07,
            1.906e-05,
            -0.00594749,
            149472.67411175,
            0.16047689,
            -0.12534081,
        ],
    ],
    [
        [
            0.72333566,
            0.00677672,
            3.39467605,
            181.9790995,
            131.60246718,
            76.67984255,
        ],
        [
            3.9e-06,
            -4.107e-05,
            -0.0007889,
            58517.81538729,
            0.00268329,
            -0.27769418,
        ],
    ],
    [
        [
            1.00000261,
            0.01671123,
            -1.531e-05,
            100.46457166,
            102.93768193,
            0.0,
        ],
        [
            5.62e-06,
            -4.392e-05,
            -0.01294668,
            35999.37244981,
            0.32327364,
            0.0,
        ],
    ],
    [
        [
            1.52371034,
            0.0933941,
            1.84969142,
            -4.55343205,
            -23.94362959,
            49.55953891,
        ],
        [
            1.847e-05,
            7.882e-05,
            -0.00813131,
            19140.30268499,
            0.44441088,
            -0.29257343,
        ],
    ],
    [
        [
            5.202887,
            0.04838624,
            1.30439695,
            34.39644051,
            14.72847983,
            100.47390909,
        ],
        [
            -0.00011607,
            -0.00013253,
            -0.00183714,
            3034.74612775,
            0.21252668,
            0.20469106,
        ],
    ],
    [
        [
            9.53667594,
            0.05386179,
            2.48599187,
            49.95424423,
            92.59887831,
            113.66242448,
        ],
        [
            -0.0012506,
            -0.00050991,
            0.00193609,
            1222.49362201,
            -0.41897216,
            -0.28867794,
        ],
    ],
    [
        [
            19.18916464,
            0.04725744,
            0.77263783,
            313.23810451,
            170.9542763,
            74.01692503,
        ],
        [
            -0.00196176,
            -4.397e-05,
            -0.00242939,
            428.48202785,
            0.40805281,
            0.04240589,
        ],
    ],
    [
        [
            30.06992276,
            0.00859048,
            1.77004347,
            -55.12002969,
            44.96476227,
            131.78422574,
        ],
        [
            0.00026291,
            5.105e-05,
            0.00035372,
            218.45945325,
            -0.32241464,
            -0.00508664,
        ],
    ],
];
