//! Feedback of the quartic pair covariance derivative into one fermion exchange.

use std::f64::consts::TAU;

use sl2_temporal_gap_response::dirac_algebra::{Clifford, Momentum};
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

/// Massive Euclidean reference propagator in the real iγ basis.
fn propagator(p: Momentum, m: f64) -> Clifford {
    let norm: f64 = p.iter().map(|x| x * x).sum();
    (Clifford::basis(0, m) - Clifford::vector(p)) * (1.0 / (norm + m * m))
}

/// Check the full off-shell, fixed-internal-momentum Ward contraction.
/// The phase insertion is the same linear map on both sides.
fn check_ward() {
    let p = [0.3, -0.7, 0.9, 0.5];
    let q = [0.2, 0.5, -0.3, 1.0];
    let k = [0.5, 0.4, 0.1, -0.7];
    let a = propagator(std::array::from_fn(|j| p[j] - k[j]), 0.5);
    let b = propagator(std::array::from_fn(|j| p[j] + q[j] - k[j]), 0.5);
    let contraction = b * Clifford::vector(q) * a;
    for (lhs, rhs) in [
        (contraction, a - b),
        (contraction.pseudoscalar_pair(), (a - b).pseudoscalar_pair()),
    ] {
        assert!((lhs - rhs).max_norm() < 1e-14);
    }
    println!("Oblique Ward identity checked for both Dirac insertion maps.");
}

/// Count spatial modes by their integer square. Every retained shell
/// is invariant under cubic rotations, so its average K_1² is |K|²/3.
fn counts(bound: i32) -> Vec<usize> {
    let mut bins = vec![0; (3 * bound * bound + 1) as usize];
    for a in -bound..=bound {
        for b in -bound..=bound {
            for c in -bound..=bound {
                bins[(a * a + b * b + c * c) as usize] += 1;
            }
        }
    }
    bins[0] = 0;
    bins
}

fn main() {
    check_ward();
    let m: f64 = 0.5;
    let p: f64 = 0.5;
    // Reference variances are the outputs of the spatial heat refinement
    // replay. The derivative of the pair covariance carries 1/N twice.
    let [vs, vp] = [0.15949127698917784, 0.42308492237813516];
    let response = [12.0 * vs + 4.0 * vp, 12.0 * vp + 4.0 * vs];
    let spec = REFERENCE.quadrature(144);
    let bins = counts(12);
    for temporal in [24, 64, 128] {
        let mut result = [0.0; 5];
        for (sp, &count) in bins.iter().enumerate().filter(|(_, v)| **v > 0) {
            let sp = sp as f64;
            let h2 = (-0.5 * sp).exp();
            let weight = count as f64 / TAU.powi(4);
            for line in -temporal..=temporal {
                let k0 = f64::from(line);
                let s = sp + k0 * k0;
                let mut c = [0.0_f64; 2];
                for &(nu, w) in &spec {
                    for j in 0..2 {
                        c[j] += w[j] / (3.0 * (s + nu));
                    }
                }
                let a = -h2 * response[0] * c[0].powi(2);
                let b = -h2 * response[1] * c[1].powi(2);
                let plus = m * m + sp + (p - k0).powi(2);
                let minus = m * m + sp + (-p - k0).powi(2);
                let den = plus * minus;
                result[0] += -weight * m * (a - b) / plus;
                result[1] += weight * (a + b) * (m * m + s - p * p - 2.0 * sp / 3.0) / den;
                result[2] += weight * (a + b) * (m * m + s + p * p - 2.0 * k0 * k0) / den;
                result[3] += weight * (a - b) * 2.0 * m * p / den;
                result[4] += weight * (a + b) * ((p - k0) / plus - (-p - k0) / minus) / (2.0 * p);
            }
        }
        assert!((result[2] - result[4]).abs() < 1e-12);
        println!("K0 cutoff={temporal}: mass={:.12}, V1={:.12}, V4={:.12}, transverse bivector={:.12}, Ward difference={:.3e}",
            result[0],result[1],result[2],result[3],result[2]-result[4]);
    }
}
