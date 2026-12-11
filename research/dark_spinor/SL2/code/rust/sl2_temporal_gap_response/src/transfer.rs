//! DS-B99. Exact polar-angle integration, with only the loop frequency
//! integrated numerically. A frequency slice can be reused for many q.

use crate::Profile;
use std::f64::consts::PI;

pub const VELOCITY: f64 = 2.0 / 3.0;
pub const DOS: f64 = 3.0 / (PI * PI);

/// A bounded, positive, even gap and the divided difference required
/// by the temporal Ward vertex at internal frequency nu.
pub trait FrequencyGap {
    fn low(&self) -> f64;
    fn integration_scale(&self) -> f64;
    fn gap_at(&self, nu: f64) -> f64;
    fn divided_gap(&self, nu: f64, eta: f64) -> f64;
}

impl FrequencyGap for Profile {
    fn low(&self) -> f64 {
        self.low
    }
    fn integration_scale(&self) -> f64 {
        self.scale
    }
    fn gap_at(&self, nu: f64) -> f64 {
        self.gap(nu)
    }
    fn divided_gap(&self, nu: f64, eta: f64) -> f64 {
        let scale2 = self.scale * self.scale;
        let (p, m) = (nu + eta / 2.0, nu - eta / 2.0);
        self.low * self.shape * scale2 * (2.0 * nu) / ((scale2 + p * p) * (scale2 + m * m))
    }
}

/// Moments of 1/(1+z^2*x^2) and x^2/(1+z^2*x^2) on x in [0,1].
pub fn angular_moments(z: f64) -> (f64, f64) {
    let z2 = z * z;
    if z < 0.018 {
        // Evaluate the alternating Taylor series near zero to avoid
        // subtracting two floating-point numbers near one.
        (
            1.0 + z2 * (-1.0 / 3.0 + z2 * (1.0 / 5.0 - z2 / 7.0)),
            1.0 / 3.0 + z2 * (-1.0 / 5.0 + z2 * (1.0 / 7.0 - z2 / 9.0)),
        )
    } else {
        let a0 = z.atan() / z;
        (a0, (1.0 - a0) / z2)
    }
}

/// Loop weights independent of transferred momentum magnitude q.
pub struct Transfer {
    eta: f64,
    samples: Vec<(f64, f64)>,
}

impl Transfer {
    /// Prepare the phase-space weights for a whole spatial transfer
    /// integral. Break the internal frequency half-line at eta/2, then
    /// use a hyperbolic mesh in the distance to that point and a mapped tail.
    pub fn new(eta: f64, profile: Profile, panels: usize) -> Self {
        Self::from_gap(eta, &profile, panels)
    }

    /// Prepare a transfer for any even profile with a stable divided gap.
    pub fn from_gap<G: FrequencyGap>(eta: f64, profile: &G, panels: usize) -> Self {
        let eta = eta.abs();
        let center = eta / 2.0;
        let tail = eta
            .max(profile.integration_scale())
            .max(16.0 * profile.low());
        let mut samples = Vec::with_capacity(3 * panels);
        let mut add = |nu: f64, weight: f64| {
            let (p, m) = (nu + center, nu - center);
            let (gp, gm) = (profile.gap_at(p), profile.gap_at(m));
            let (a, b) = (p.hypot(gp), m.hypot(gm));
            let product = a * b;
            let dot = p * m + gp * gm;
            let divided = if dot >= 0.0 {
                // Use the cross product identity and the exact divided
                // difference of the rational gap. This includes eta=0.
                let diff = profile.divided_gap(nu, eta);
                let cross = (gp + gm) / 2.0 - nu * diff;
                cross * cross / (product * (product + dot))
            } else {
                // Opposite directions have no near-one subtraction.
                (1.0 - dot / product) / (eta * eta)
            };
            let sum = a + b;
            samples.push((sum, weight * divided / sum));
        };
        // Use exact cell widths rather than a midpoint Jacobian. This
        // preserves the length of the almost constant normal-state region.
        for (direction, length) in [(-1.0, center), (1.0, tail)] {
            if length > 0.0 {
                let dx = (length / profile.low()).asinh() / panels as f64;
                let mut left = 0.0;
                for i in 0..panels {
                    let right = profile.low() * ((i + 1) as f64 * dx).sinh();
                    let mid = profile.low() * ((i as f64 + 0.5) * dx).sinh();
                    add(center + direction * mid, right - left);
                    left = right;
                }
            }
        }
        // The last quadrature covers infinity for every mesh. The map
        // t=tail/(nu-center) gives t in [0,1], with an integrable endpoint.
        let dt = 1.0 / panels as f64;
        for i in 0..panels {
            let t = (i as f64 + 0.5) * dt;
            add(center + tail / t, tail * dt / (t * t));
        }
        Self { eta, samples }
    }

    /// Physical density susceptibility and transverse current response.
    pub fn coefficients(&self, q: f64, charge2: f64) -> (f64, f64) {
        let vq = VELOCITY * q;
        let chi_normal = 2.0 * charge2 * DOS;
        let (mut density, mut transverse) = (0.0, 0.0);
        for (sum, weight) in &self.samples {
            let (a0, a2) = angular_moments(vq / sum);
            density += weight * a2;
            transverse += weight * (a0 - a2);
        }
        (
            chi_normal * vq * vq * density,
            0.5 * chi_normal * (VELOCITY * self.eta).powi(2) * transverse,
        )
    }

    /// Density covariance, total transverse covariance, and conditional
    /// transverse vertex multiplier for the specified auxiliary covariance.
    pub fn screened(&self, q: f64, charge2: f64) -> (f64, f64, f64) {
        let (chi, k) = self.coefficients(q, charge2);
        let f = 0.7 / (1.0 + (self.eta / 0.15).powi(2));
        let free = 1.0 / (q * q + self.eta * self.eta) + f;
        (
            1.0 / (q * q + chi),
            free / (1.0 + k * free),
            1.0 / (1.0 + f * k),
        )
    }
}
