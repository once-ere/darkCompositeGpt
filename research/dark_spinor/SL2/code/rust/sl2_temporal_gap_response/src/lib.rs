//! Conserving temporal-gap patch and Gaussian transverse covariance.

use std::f64::consts::PI;

pub mod all_transfer;
pub mod dirac_algebra;
pub mod filtered_composite;
pub mod flat_pair;
pub mod heat_counterterms;
pub mod matched_response;
pub mod mixed_triangle;
pub mod parabolic_response;
pub mod profile_grid;
pub mod quadrature;
pub mod screening_exchange;
pub mod spectral_exchange;
pub mod transfer;
pub mod torsion_gap;

const V: f64 = 2.0 / 3.0;

/// Prescribed frequency profile Delta(nu)=low*(1+shape*P(nu)),
/// where P(nu)=nu^2/(scale^2+nu^2). All values use model units.
#[derive(Clone, Copy)]
pub struct Profile {
    pub low: f64,
    pub scale: f64,
    pub shape: f64,
}

impl Profile {
    /// Frequency basis that interpolates between zero and one.
    pub fn basis(self, nu: f64) -> f64 {
        nu * nu / (self.scale * self.scale + nu * nu)
    }

    /// Anomalous self-energy before inserting its temporal Wilson line.
    pub fn gap(self, nu: f64) -> f64 {
        self.low * (1.0 + self.shape * self.basis(nu))
    }

    fn slope(self, nu: f64) -> f64 {
        2.0 * self.low * self.shape * nu * self.scale.powi(2)
            / (self.scale.powi(2) + nu * nu).powi(2)
    }
}

/// Return J(eta,delta)/eta^2, extended continuously to eta=0.
/// The static branch uses the exact derivative of the normalized two-vector
/// (nu, gap(nu)). At finite eta use its squared difference to avoid subtracting
/// two nearly equal dot products.
pub fn divided_patch(eta: f64, delta: f64, profile: Profile, panels: u32) -> f64 {
    let step = PI / (2.0 * f64::from(panels));
    let mut sum = 0.0;
    for i in 0..panels {
        let theta = (f64::from(i) + 0.5) * step;
        let nu = profile.low * theta.tan();
        let jacobian = profile.low / theta.cos().powi(2);
        let value = if eta == 0.0 {
            let g = profile.gap(nu);
            let a = nu.hypot(g);
            (g - nu * profile.slope(nu)).powi(2) / (8.0 * a.powi(3) * (a * a + delta * delta))
        } else {
            let plus = nu + eta / 2.0;
            let minus = nu - eta / 2.0;
            let gap_plus = profile.gap(plus);
            let gap_minus = profile.gap(minus);
            let a = plus.hypot(gap_plus);
            let b = minus.hypot(gap_minus);
            let ratio2 = ((plus / a - minus / b) / eta).powi(2)
                + ((gap_plus / a - gap_minus / b) / eta).powi(2);
            (a + b) * ratio2 / (4.0 * ((a + b).powi(2) + 4.0 * delta * delta))
        };
        sum += jacobian * value;
    }
    // The prescribed gap is even, so both frequency half-lines agree.
    2.0 * step * sum
}

/// Integrate the positive Fermi-surface polar cosine. The density response
/// is obtained from the longitudinal Ward identity, using the frequency
/// divided patch response at eta=0 instead of a division by zero.
pub fn response(eta: f64, q: f64, profile: Profile, angular: u32, panels: u32) -> [f64; 5] {
    let chi_normal = 0.32 * 3.0 / PI.powi(2);
    let diamagnetic = chi_normal * V * V / 3.0;
    let mut chi = 0.0;
    let mut current = 0.0;
    for i in 0..angular {
        let x = (f64::from(i) + 0.5) / f64::from(angular);
        let shifted_energy = V * q * x;
        let divided = divided_patch(eta, shifted_energy / 2.0, profile, panels);
        chi += chi_normal * shifted_energy.powi(2) * divided;
        current += 1.5 * diamagnetic * (1.0 - x * x) * eta * eta * divided;
    }
    chi /= f64::from(angular);
    current /= f64::from(angular);
    let auxiliary = 0.7 / (1.0 + (eta / 0.15).powi(2));
    let free = 1.0 / (q * q + eta * eta) + auxiliary;
    [
        chi,
        current,
        1.0 / (q * q + chi),
        free / (1.0 + free * current),
        1.0 / (1.0 + auxiliary * current),
    ]
}
