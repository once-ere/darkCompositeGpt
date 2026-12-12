//! Quadrature for the projected positive spectra in DS-B99q.
//! Channel order is amplitude, phase, transverse vector.

use crate::quadrature::gauss;
use std::f64::consts::PI;

/// Values defining the equal-mass reference before removing the
/// positive Euclidean poles. The amplitude curvature must exceed
/// four times the mass squared times the phase slope for this spectrum.
#[derive(Clone, Copy)]
pub struct SpectralMatch {
    pub mass_squared: f64,
    pub amplitude_curvature: f64,
    pub phase_slope: f64,
    pub vector_slope: f64,
}

pub const REFERENCE: SpectralMatch = SpectralMatch {
    mass_squared: 0.25,
    amplitude_curvature: 0.05,
    phase_slope: 0.02,
    vector_slope: 0.01,
};

impl SpectralMatch {
    /// Return (mass squared, spectral weights). Compactify the logarithm
    /// of the cut mass by ell=(u/(1-u))^2. The first node is the
    /// massless atom of the phase and vector spectra.
    pub fn quadrature(self, order: usize) -> Vec<(f64, [f64; 3])> {
        let mut nodes = vec![(0.0, [0.0, 1.0 / self.phase_slope, 1.0 / self.vector_slope])];
        nodes.extend(gauss(order, 0.0, 1.0).into_iter().map(|(u, w)| {
            let ell = (u / (1.0 - u)).powi(2);
            let beta = (-(-ell).exp_m1()).sqrt();
            let l = ell + 2.0 * beta.ln_1p();
            let k = beta - beta.powi(3) / 3.0;
            let re0 = (-2.0 + beta * l) / (8.0 * PI * PI);
            let ret = (-16.0 / 9.0 + 2.0 * beta * beta / 3.0 + k * l) / (8.0 * PI * PI);
            let re = [
                self.phase_slope
                    - self.amplitude_curvature * (-ell).exp() / (4.0 * self.mass_squared)
                    - beta * beta * re0,
                self.phase_slope - re0,
                self.vector_slope - ret,
            ];
            let im = [beta.powi(3) / (8.0 * PI), beta / (8.0 * PI), k / (8.0 * PI)];
            let jac = 2.0 * u / (1.0 - u).powi(3);
            (
                4.0 * self.mass_squared * ell.exp(),
                std::array::from_fn(|j| w * jac * im[j] / (PI * (re[j] * re[j] + im[j] * im[j]))),
            )
        }));
        nodes
    }
}
