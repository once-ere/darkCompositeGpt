//! Uniform Gaussian gap force of the rotation-invariant spectral action.

use std::f64::consts::PI;

use sl2_temporal_gap_response::quadrature::gauss;
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

type SpectralRule = [(f64, [f64; 3])];

/// Evaluate all three prescribed Stieltjes covariances at positive s.
/// The amplitude covariance is also regular at zero.
fn covariances(s: f64, rule: &SpectralRule) -> [f64; 3] {
    let mut values = [0.0; 3];
    for &(nu, weights) in rule {
        for j in 0..3 {
            if weights[j] != 0.0 {
                values[j] += weights[j] / (s + nu);
            }
        }
    }
    values
}

/// Integral of the squared fermion denominator and, separately, the
/// common divided difference of inverse masses weighted by 1 and by t.
fn loop_integrals(s: f64, r: f64, lambda: f64, nodes: &[(f64, f64)]) -> [f64; 3] {
    let m2 = r * r;
    let l2 = lambda * lambda;
    let scale = m2 / (m2 + s);
    let extent = (0.5 / scale).sqrt().asinh();
    let mut integrals = [0.0; 3];
    for &(u, w) in nodes {
        let z = extent * u;
        let x = scale * z.sinh().powi(2);
        let t = x * (1.0 - x);
        let a = m2 + t * s;
        let weight = 2.0 * w * scale * extent * (2.0 * z).sinh();
        let pv = 2.0 * l2 * l2 / (a * (a + l2) * (a + 2.0 * l2));
        integrals[0] += weight * (l2 * l2 / (a * (a + 2.0 * l2))).ln_1p() / (16.0 * PI.powi(2));
        integrals[1] += weight * pv;
        integrals[2] += weight * t * pv;
    }
    integrals
}

/// First integral of the regulated one-loop propagator at constant mass.
fn tadpole(r: f64, lambda: f64) -> f64 {
    let m2 = r * r;
    let l2 = lambda * lambda;
    [m2, m2 + l2, m2 + 2.0 * l2]
        .into_iter()
        .zip([1.0, -2.0, 1.0])
        .map(|(a, c)| c * a * a.ln())
        .sum::<f64>()
        / (16.0 * PI.powi(2))
}

/// Derivatives after cancellation of the matching logarithms.
/// delta is the difference of the two target inverses at transfer s.
fn derivatives(s: f64, m: f64, delta: f64, delta0: f64, pv: f64, weighted_pv: f64) -> [f64; 3] {
    let common = -m * pv / (4.0 * PI.powi(2));
    [
        (2.0 * delta + delta0) / m + (s + 4.0 * m * m) * common,
        delta0 / m + s * common,
        -m * s * weighted_pv / PI.powi(2),
    ]
}

fn main() {
    let m = REFERENCE.mass_squared.sqrt();
    let spectral = REFERENCE.quadrature(192);
    let nodes = gauss(64, 0.0, 1.0);
    let delta0 = 1.0 / covariances(0.0, &spectral)[0];

    // Differentiate the original pair Hessians numerically while keeping
    // all bare functions fixed at the chosen reference m.
    let s = 1.35_f64.powi(2);
    let [ds, dp, _] = covariances(s, &spectral);
    let delta = 1.0 / ds - 1.0 / dp;
    for lambda in [4.0, 32.0] {
        let [j, pv, weighted] = loop_integrals(s, m, lambda, &nodes);
        let r0 = delta0 - 8.0 * m * m * loop_integrals(0.0, m, lambda, &nodes)[0];
        let rk = delta - 8.0 * m * m * j;
        let hessian = |r: f64| {
            let j_r = loop_integrals(s, r, lambda, &nodes)[0];
            let contact = 4.0 * (tadpole(m, lambda) - tadpole(r, lambda));
            let match_contact = (r * r - m * m) * r0 / (2.0 * m * m);
            [
                contact + 2.0 * (s + 4.0 * r * r) * j_r + r * r * rk / (m * m) + match_contact,
                contact + 2.0 * s * j_r + match_contact,
            ]
        };
        let epsilon = 1e-4;
        let plus = hessian(m + epsilon);
        let minus = hessian(m - epsilon);
        let corrected = derivatives(s, m, delta, delta0, pv, weighted);
        for j in 0..2 {
            let difference = (plus[j] - minus[j]) / (2.0 * epsilon);
            assert!((corrected[j] - difference).abs() < 5e-8);
        }
        println!(
            "Lambda={lambda}: matched derivatives (amplitude, phase) = {:.12}, {:.12}",
            corrected[0], corrected[1]
        );
    }

    let sa: f64 = spectral.iter().map(|(_, w)| w[0]).sum();
    let sp: f64 = spectral.iter().map(|(_, w)| w[1]).sum();
    let limit = (1.0 - sa / sp) / (32.0 * PI.powi(2) * m);
    println!("Spectral masses: amplitude={sa:.12} phase={sp:.12}");
    println!("Analytic L^4 coefficient of the total gap force = {limit:.12}");

    // Use fixed Lambda/L=1 and integrate the three terms after rescaling
    // radius to k=L u. The expression stays within range at large L.
    for limit_scale in [32.0_f64, 256.0, 2048.0] {
        let mut result = [0.0; 3];
        for &(u, w) in &nodes {
            let s = (limit_scale * u).powi(2);
            let covariance = covariances(s, &spectral);
            let [_, pv, weighted] = loop_integrals(s, m, limit_scale, &nodes);
            let delta = 1.0 / covariance[0] - 1.0 / covariance[1];
            let slope = derivatives(s, m, delta, delta0, pv, weighted);
            let volume = w * u.powi(3) / (16.0 * PI.powi(2));
            for j in 0..3 {
                let multiplicity = if j == 2 { 3.0 } else { 1.0 };
                result[j] += volume * multiplicity * covariance[j] * slope[j];
            }
        }
        println!(
            "L={limit_scale:.0}: amplitude={:.12} phase={:.12} vector={:.12} total={:.12}",
            result[0],
            result[1],
            result[2],
            result.iter().sum::<f64>()
        );
    }
}
