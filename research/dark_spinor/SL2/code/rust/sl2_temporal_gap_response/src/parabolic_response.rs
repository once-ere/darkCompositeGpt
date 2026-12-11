//! DS-B99f. Absolute zero-temperature reference polarization for a
//! neutral paired block with parabolic dispersion and constant gap.

use crate::quadrature::{gauss, half_line};
use std::f64::consts::PI;

pub const MASS: f64 = 3.0;
pub const KF: f64 = 2.0;

/// Charge-one density, longitudinal and one-polarization transverse
/// response. The matched spatial contact is included.
pub fn response(gap: f64, eta: f64, q: f64, n: usize) -> [f64; 3] {
    assert!(gap > 0.0 && q >= 0.0);
    // These panels separate the radii where a shifted momentum can
    // first intersect the Fermi sphere. The last panel reaches infinity.
    let mut breaks = [0.0, (KF - q / 2.0).abs(), KF, KF + q / 2.0, KF + q + 0.8];
    breaks.sort_unstable_by(f64::total_cmp);
    let radial = half_line(n, &breaks);
    let polar = gauss(n, 0.0, 1.0);
    let mut result = [0.0; 3];
    for (p, wr) in radial {
        let xi = (p * p - KF * KF) / (2.0 * MASS);
        let e = xi.hypot(gap);
        let contact = gap * gap / e.powi(3);
        let shifted = xi + q * q / (8.0 * MASS);
        for &(x, wx) in &polar {
            let offset = p * q * x / (2.0 * MASS);
            let a = shifted + offset;
            let b = shifted - offset;
            let ea = a.hypot(gap);
            let eb = b.hypot(gap);
            let sum = ea + eb;
            let kernel = sum / (eta * eta + sum * sum);
            let product = ea * eb;
            let density_dot = a * b + gap * gap;
            let current_dot = a * b - gap * gap;
            // Use the squared vector cross product if subtracting
            // nearly parallel unit vectors would lose precision.
            let density = if density_dot > 0.0 {
                (gap * (a - b)).powi(2) / (product * (product + density_dot))
            } else {
                1.0 - density_dot / product
            };
            let current = if current_dot > 0.0 {
                (gap * (a + b)).powi(2) / (product * (product + current_dot))
            } else {
                1.0 - current_dot / product
            };
            let spinorial_trace = contact - kernel * current;
            let weight = wr * wx * p * p / (2.0 * PI * PI);
            let speed2 = (p / MASS).powi(2);
            result[0] += weight * kernel * density;
            result[1] += weight * speed2 * x * x * spinorial_trace;
            result[2] += weight * speed2 * (1.0 - x * x) * spinorial_trace / 2.0;
        }
    }
    result
}

/// Independent radial integral of the reference contact n/m.
/// Stable at large momentum, where 1-xi/E would otherwise cancel.
pub fn contact(gap: f64, n: usize) -> f64 {
    half_line(n, &[0.0, KF, 2.8, 4.0])
        .into_iter()
        .map(|(p, w)| {
            let xi = (p * p - KF * KF) / (2.0 * MASS);
            let e = xi.hypot(gap);
            let n = if xi >= 0.0 {
                gap * gap / (e * (e + xi))
            } else {
                1.0 - xi / e
            };
            w * p * p / (2.0 * PI * PI) * n / MASS
        })
        .sum()
}
