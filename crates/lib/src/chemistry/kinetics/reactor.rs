//! Homogeneous adiabatic batch reactor, constant volume. Elementary mass-action
//! kinetics and constant species molar heat capacities. Concentrations: mol/m³.
use super::rates::rate_constant_arrhenius;
use crate::maths::linalg::pivoted::Factorization;
pub struct Species {
    pub name: String,
    /// J/(mol K), constant volume.
    pub molar_cv: f64,
    /// Internal energy in J/mol at the mechanism reference temperature.
    pub reference_energy: f64,
}
pub struct Reaction {
    /// Nonnegative integer stoichiometric coefficients in species order.
    pub reactants: Vec<u32>,
    pub products: Vec<u32>,
    /// Units such that A times the concentration product is mol/(m³ s).
    pub pre_exponential: f64,
    pub activation_j_mol: f64,
}
pub struct Mechanism {
    pub species: Vec<Species>,
    pub reactions: Vec<Reaction>,
    pub reference_temperature_k: f64,
}
#[derive(Clone, Debug)]
pub struct State {
    pub concentrations: Vec<f64>,
    pub temperature_k: f64,
}
impl Mechanism {
    fn validate(&self) -> Result<(), &'static str> {
        let n = self.species.len();
        if n == 0
            || !(self.reference_temperature_k > 0. && self.reference_temperature_k.is_finite())
            || self.species.iter().enumerate().any(|(i, s)| {
                s.name.is_empty()
                    || self.species[..i].iter().any(|o| o.name == s.name)
                    || !(s.molar_cv > 0.
                        && s.molar_cv.is_finite()
                        && s.reference_energy.is_finite())
            })
        {
            return Err("invalid species or reference temperature");
        }
        if self.reactions.iter().any(|r| {
            r.reactants.len() != n
                || r.products.len() != n
                || r.reactants.iter().any(|&v| v > i32::MAX as u32)
                || !(r.pre_exponential >= 0.
                    && r.pre_exponential.is_finite()
                    && r.activation_j_mol.is_finite())
        }) {
            return Err("invalid reaction");
        }
        Ok(())
    }
    fn energy(&self, c: &[f64], t: f64) -> f64 {
        self.species
            .iter()
            .zip(c)
            .map(|(s, v)| {
                v * (s.reference_energy + s.molar_cv * (t - self.reference_temperature_k))
            })
            .sum()
    }
    fn temperature(&self, c: &[f64], energy: f64) -> Result<f64, &'static str> {
        let capacity: f64 = self
            .species
            .iter()
            .zip(c)
            .map(|(s, v)| s.molar_cv * v)
            .sum();
        let t = self.reference_temperature_k
            + (energy - self.energy(c, self.reference_temperature_k)) / capacity;
        if capacity > 0. && t > 0. && t.is_finite() {
            Ok(t)
        } else {
            Err("undefined mixture temperature")
        }
    }
    fn production(&self, c: &[f64], energy: f64) -> Result<Vec<f64>, &'static str> {
        let t = self.temperature(c, energy)?;
        let mut rates = vec![0.; c.len()];
        for r in &self.reactions {
            let mut rate = rate_constant_arrhenius(r.pre_exponential, r.activation_j_mol, t);
            for (&v, &power) in c.iter().zip(&r.reactants) {
                rate *= v.powi(power as i32);
            }
            for (i, d) in rates.iter_mut().enumerate() {
                *d += (f64::from(r.products[i]) - f64::from(r.reactants[i])) * rate;
            }
        }
        if rates.iter().any(|x| !x.is_finite()) {
            return Err("nonfinite production rate");
        }
        Ok(rates)
    }
    fn implicit_step(
        &self,
        initial: &[f64],
        energy: f64,
        h: f64,
    ) -> Result<Vec<f64>, &'static str> {
        let n = initial.len();
        let mut c = initial.to_vec();
        for _ in 0..32 {
            let f = self.production(&c, energy)?;
            let residual: Vec<_> = (0..n).map(|i| initial[i] - c[i] + h * f[i]).collect();
            if residual
                .iter()
                .enumerate()
                .all(|(i, r)| r.abs() <= 1e-12 * (1. + initial[i].abs()))
            {
                return Ok(c);
            }
            let mut jac = vec![vec![0.; n]; n];
            for j in 0..n {
                let mut perturbed = c.clone();
                let eps = f64::EPSILON.sqrt() * c[j].abs().max(1.);
                perturbed[j] += eps;
                let shifted = self.production(&perturbed, energy)?;
                for i in 0..n {
                    jac[i][j] = if i == j { 1. } else { 0. };
                    jac[i][j] -= h * (shifted[i] - f[i]) / eps;
                }
            }
            let delta = Factorization::new(&jac)?.solve(&residual)?;
            let mut scale = 1.;
            let mut accepted = None;
            for _ in 0..30 {
                let next: Vec<_> = c.iter().zip(&delta).map(|(v, d)| v + scale * d).collect();
                if next.iter().all(|&v| v >= 0. && v.is_finite())
                    && self.temperature(&next, energy).is_ok()
                {
                    accepted = Some(next);
                    break;
                }
                scale *= 0.5;
            }
            c = accepted.ok_or("Newton iterate left physical domain")?;
        }
        Err("reaction solve did not converge; reduce maximum step")
    }
    /// The initial state corresponds to `times[0]`. The maximum step is in seconds.
    /// Reversible reactions may be entered as separate forward and reverse reactions.
    pub fn simulate(
        &self,
        initial: State,
        times: &[f64],
        max_step: f64,
    ) -> Result<Vec<State>, &'static str> {
        self.validate()?;
        if initial.concentrations.len() != self.species.len()
            || !initial
                .concentrations
                .iter()
                .all(|&v| v >= 0. && v.is_finite())
            || !(initial.temperature_k > 0.
                && initial.temperature_k.is_finite()
                && max_step > 0.
                && max_step.is_finite())
            || times.is_empty()
            || times.iter().any(|t| !t.is_finite())
            || times.windows(2).any(|t| t[0] >= t[1])
        {
            return Err("invalid initial state or time grid");
        }
        let mut c = initial.concentrations.clone();
        let energy = self.energy(&c, initial.temperature_k);
        self.temperature(&c, energy)?;
        let mut out = vec![initial];
        for t in times.windows(2) {
            let duration = t[1] - t[0];
            let count = (duration / max_step).ceil().max(1.);
            if !count.is_finite() || count >= usize::MAX as f64 {
                return Err("time grid too large");
            }
            for _ in 0..count as usize {
                c = self.implicit_step(&c, energy, duration / count)?;
            }
            out.push(State {
                concentrations: c.clone(),
                temperature_k: self.temperature(&c, energy)?,
            });
        }
        Ok(out)
    }
}
