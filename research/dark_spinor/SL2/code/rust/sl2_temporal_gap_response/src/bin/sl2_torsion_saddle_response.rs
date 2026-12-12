//! DS-B99n. Pair amplitude, phase, and gauge response about the same
//! torsion-derived chiral saddle, per Dirac component.

use sl2_temporal_gap_response::{
    quadrature::gauss,
    torsion_gap::{gap, loop_shape},
};
use std::f64::consts::PI;

/// The PV logarithm after the common radial momentum integration.
/// log1p avoids cancellation when the transfer is large.
fn moments(s: f64, m2: f64, cutoff: f64, mesh: &[(f64, f64)]) -> [f64; 2] {
    let l2 = cutoff * cutoff;
    let mut sums = [0.; 2];
    for &(x, w) in mesh {
        let t = x * (1. - x);
        let a = m2 + t * s;
        let kernel = (l2 * l2 / (a * (a + 2. * l2))).ln_1p() / (16. * PI * PI);
        sums[0] += w * kernel;
        sums[1] += w * t * kernel;
    }
    sums
}

/// The scalar-vector trace is proportional to p·A. The two fermion
/// denominators exchange under p -> -p, so the paired integrand is zero.
fn check_mixed(m: f64) {
    let q = [0.5, -0.2, 0.3, 0.1];
    let p = [0.7, 0.1, -0.3, 0.4];
    let a = [0.3, 0.2, -0.6, 0.4];
    let at = |sign: f64| -> f64 {
        let mass2 = m * m;
        let mut plus = mass2;
        let mut minus = mass2;
        let mut dot = 0.0;
        for j in 0..4 {
            plus += (sign * p[j] + q[j] / 2.0_f64).powi(2);
            minus += (sign * p[j] - q[j] / 2.0_f64).powi(2);
            dot += sign * p[j] * a[j];
        }
        16.0 * m * dot / (plus * minus)
    };
    assert!((at(1.0) + at(-1.0)).abs() < 1e-14);
}

fn main() {
    let mesh = gauss(96, 0., 1.);
    let m = gap(1.5);
    let m2 = m * m;
    check_mixed(m);
    let kappa = 1.5 * 16. * PI * PI / (3. * 2.0_f64.ln());
    let saddle_residual = 8. / (3. * kappa) - loop_shape(m2) / (4. * PI * PI);
    assert!(saddle_residual.abs() < 1e-13);
    println!(" gap {m:.12}; curvature cancellation {saddle_residual:.2e}");
    for s in [0., 0.1, 1., 4., 16.] {
        let [i, j] = moments(s, m2, 1., &mesh);
        println!(
            "s {s:5}: amplitude {:.12}, phase {:.12}, gauge inverse/s {:.12}",
            2. * (s + 4. * m2) * i,
            2. * s * i,
            1. + 8. * j
        );
    }
    println!("cutoff,amplitude_inverse,phase_inverse_over_s,vector_loop_inverse_over_s");
    // Tune the quadratic coupling to keep the same gap; report the
    // residual regulator dependence of three independent responses.
    for i in 0..=24 {
        let cutoff = 2.0_f64.powf(f64::from(i) / 4.);
        let [a, b] = moments(0., m2, cutoff, &mesh);
        println!(
            "{cutoff:.8},{:.12},{:.12},{:.12}",
            8. * m2 * a,
            2. * a,
            8. * b
        );
    }
}
