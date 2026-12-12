//! First quartic pair counterterms for removing the spatial heat time.

use std::f64::consts::PI;

use crate::quadrature::half_line;

/// Spatially heat-smoothed site variance multiplied by the heat time.
/// The variable x=sqrt(2 tau)|k_sp| leaves a fixed quadrature domain
/// as tau tends to zero. The two channels are amplitude and phase.
pub fn scaled_site_variances(spectrum: &[(f64, [f64; 3])], tau: f64, components: f64) -> [f64; 2] {
    let mut scaled = [0.0; 2];
    for (x, w) in half_line(64, &[0.0, 0.125, 0.5, 1.0, 2.0, 4.0, 8.0]) {
        let x2 = x * x;
        let measure = w * x2 * (-x2).exp() / (8.0 * PI.powi(2) * components);
        for &(nu, weights) in spectrum {
            let denominator = (x2 + 2.0 * tau * nu).sqrt();
            for j in 0..2 {
                scaled[j] += measure * weights[j] / denominator;
            }
        }
    }
    scaled
}

/// Convert the two site variances (already multiplied by tau) to the
/// scaled slopes of the two inverse responses.
pub fn scaled_slopes([amplitude, phase]: [f64; 2]) -> [f64; 2] {
    [
        12.0 * amplitude + 4.0 * phase,
        12.0 * phase + 4.0 * amplitude,
    ]
}

/// Inverse response derivative after the constant condition, and
/// after both the constant and the spatial kinetic condition.
pub fn matched_inverse(scaled_slope: f64, tau: f64, spatial_squared: f64) -> [f64; 2] {
    let x = 2.0 * tau * spatial_squared;
    let one = (-x).exp_m1();
    // Near zero the expression x+expm1(-x) can lose digits by cancellation.
    // The fourth-degree Taylor form has relative error O(x³) here.
    let both = if x < 1e-4 {
        x * x * (0.5 - x / 6.0 + x * x / 24.0)
    } else {
        x + one
    };
    [scaled_slope * (one / tau), scaled_slope * (both / tau)]
}
