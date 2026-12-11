//! Continuous gap map on a finite energy shell and the entire frequency line.

use crate::transfer::{FrequencyGap, Transfer, DOS, VELOCITY};
use std::f64::consts::PI;

const KF: f64 = 2.0;
const MASS: f64 = 3.0;
pub const SHELL: f64 = 0.1;
const CHARGE2: f64 = 0.16;

#[derive(Clone, Copy)]
pub struct Mesh {
    pub radial: usize,
    pub frequency: usize,
    pub momentum: usize,
    pub response: usize,
}

#[derive(Clone, Copy)]
struct ShellSide {
    log_min: f64,
    log_max: f64,
    factor: f64,
}

impl ShellSide {
    fn new(xi: f64) -> Self {
        let p = (KF * KF + 2.0 * MASS * xi).sqrt();
        let q_max = KF + p;
        // Compute the forward endpoint without subtracting close momenta.
        let q_min = 2.0 * MASS * xi.abs() / q_max;
        Self {
            log_min: 2.0 * q_min.ln(),
            log_max: 2.0 * q_max.ln(),
            factor: CHARGE2 * DOS / (4.0 * KF * p),
        }
    }

    /// Evaluate the full solid-angle average. The variable s=q^2 and the
    /// use of log(s) absorb the Coulomb factor at small transfer.
    fn exchange(self, transfer: &Transfer, panels: usize) -> f64 {
        let step = (self.log_max - self.log_min) / panels as f64;
        let mut result = 0.0;
        for i in 0..panels {
            let s = (self.log_min + (i as f64 + 0.5) * step).exp();
            let (d00, wt, _) = transfer.screened(s.sqrt(), CHARGE2);
            result += s * (d00 + 0.5 * VELOCITY * VELOCITY * wt);
        }
        self.factor * step * result
    }

    /// At infinite outgoing frequency only the bare Coulomb term remains.
    fn instant(self) -> f64 {
        self.factor * (self.log_max - self.log_min)
    }
}

/// Gap-map output divided by a=Delta(0). None denotes the exact
/// large-outgoing-frequency limit of this map, not a frequency cutoff.
pub fn map<G: FrequencyGap>(profile: &G, outgoing: Option<f64>, mesh: Mesh) -> f64 {
    let span = (SHELL / profile.low()).asinh();
    let dt = 1.0 / mesh.radial as f64;
    let dtheta = PI / (2.0 * mesh.frequency as f64);
    let mut result = 0.0;
    for i in 0..mesh.radial {
        let t = (i as f64 + 0.5) * dt;
        let u = span * t * t;
        let xi = profile.low() * u.sinh();
        let energy = profile.low() * u.cosh();
        let legs = [ShellSide::new(xi), ShellSide::new(-xi)];
        let du = 2.0 * span * t * dt;
        for j in 0..mesh.frequency {
            // The substitutions for u and theta integrate all frequencies
            // and cancel the constant-a anomalous weight analytically.
            let nu = energy * ((j as f64 + 0.5) * dtheta).tan();
            let g = profile.gap_at(nu);
            let weight =
                g / profile.low() * (nu * nu + energy * energy) / (nu * nu + xi * xi + g * g);
            let exchange = match outgoing {
                None => legs[0].instant() + legs[1].instant(),
                Some(0.0) => {
                    let response = Transfer::from_gap(nu, profile, mesh.response);
                    legs.iter()
                        .map(|side| side.exchange(&response, mesh.momentum))
                        .sum()
                }
                Some(omega) => {
                    let mut sum = 0.0;
                    for eta in [nu - omega, nu + omega] {
                        let response = Transfer::from_gap(eta, profile, mesh.response);
                        sum += legs
                            .iter()
                            .map(|side| side.exchange(&response, mesh.momentum))
                            .sum::<f64>();
                    }
                    0.5 * sum
                }
            };
            result += du * weight * exchange;
        }
    }
    result / (2.0 * mesh.frequency as f64)
}
