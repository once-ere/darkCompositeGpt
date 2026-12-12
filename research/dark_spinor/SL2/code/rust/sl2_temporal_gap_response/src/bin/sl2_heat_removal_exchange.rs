//! Common heat-removal insertion in the inverse, vertex and mixed screening.

use std::f64::consts::PI;

use sl2_temporal_gap_response::heat_counterterms::{
    matched_inverse, scaled_site_variances, scaled_slopes,
};
use sl2_temporal_gap_response::mixed_triangle::transverse_entries;
use sl2_temporal_gap_response::quadrature::gauss;
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

type Spectrum = [(f64, [f64; 3])];

/// Return the derivative of the two covariances after the two matching
/// choices. At tau=0 use their analytic zero-heat limits.
fn changes(s2: f64, sp2: f64, tau: f64, beta: [f64; 2], spec: &Spectrum) -> [[f64; 2]; 2] {
    std::array::from_fn(|j| {
        let covariance: f64 = spec.iter().map(|(nu, w)| w[j] / (s2 + nu)).sum::<f64>() / 3.0;
        let shift = if tau == 0.0 {
            [-2.0 * beta[j] * sp2, 0.0]
        } else {
            matched_inverse(beta[j], tau, sp2)
        };
        shift.map(|inverse| -inverse * covariance * covariance)
    })
}

/// Symmetric temporal external fermion momenta ±p e4 and temporal
/// screening probe Q=2p e4. The first four outputs are the scalar
/// inverse, two Dirac vertex traces and transverse bivector; the last
/// output is the mixed two-triangle screening coefficient.
fn integrate(
    tau: f64,
    p: f64,
    beta: [f64; 2],
    spec: &Spectrum,
    n: usize,
    ball: bool,
) -> [[f64; 5]; 2] {
    let rule = gauss(n, 0.0, 1.0);
    let angular = gauss(n, 0.0, PI);
    let radial = if ball {
        gauss(n * 2, 0.0, 2.0)
    } else {
        let cuts = [0.0, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0, 128.0];
        let mut nodes: Vec<_> = cuts.windows(2).flat_map(|p| gauss(n, p[0], p[1])).collect();
        // Match the inverse-radius map to the last panel's physical scale.
        // The screening tail converges more slowly than the two fermion
        // traces, so shrinking this scale to one loses significant digits.
        let end = cuts[cuts.len() - 1];
        nodes.extend(
            gauss(n, 0.0, 1.0)
                .into_iter()
                .map(|(u, w)| (end / (1.0 - u), end * w / (1.0 - u).powi(2))),
        );
        nodes
    };
    let m2 = REFERENCE.mass_squared;
    let p2 = p * p;
    let mut out = [[0.0; 5]; 2];
    for (k, wk) in radial {
        let s = k * k;
        let a = m2 + s;
        let dv: f64 = spec.iter().map(|(nu, w)| w[2] / (s + nu)).sum();
        for &(theta, wa) in &angular {
            let sp = (k * theta.sin()).powi(2);
            let k0 = k * theta.cos();
            let den_delta = p2 * (2.0 * a + p2 - 4.0 * k0 * k0);
            let den = a * a + den_delta;
            // Rearrange each subtraction algebraically before quadrature.
            // The averaged scalar projection already cancels its odd
            // term in the time momentum.
            let scalar = (a * p2 - den_delta) / (den * a);
            let v1 = (-p2 - (a - 2.0 * sp / 3.0) * den_delta / (a * a)) / den;
            let v4 = (p2 - (a - 2.0 * k0 * k0) * den_delta / (a * a)) / den;
            let [sigma, phase] = changes(s, sp, tau, beta, spec);
            let [t11, t14, t22] = transverse_entries(2.0 * p, k, theta, m2, &rule);
            let trace = (t11 * t11 + t14 * t14 + 2.0 * t22 * t22) / 3.0;
            let [screen_amp, _] = changes(sp + (k0 + 2.0 * p).powi(2), sp, tau, beta, spec);
            let volume = wk * wa * k.powi(3) * theta.sin().powi(2) / (4.0 * PI.powi(3));
            for j in 0..2 {
                let sum = sigma[j] + phase[j];
                let dif = sigma[j] - phase[j];
                out[j][0] += -volume * m2.sqrt() * dif * scalar;
                out[j][1] += volume * sum * v1;
                out[j][2] += volume * sum * v4;
                out[j][3] += volume * dif * (2.0 * m2.sqrt() * p) / den;
                out[j][4] += -volume * screen_amp[j] * dv * trace;
            }
        }
    }
    out
}

fn main() {
    let spec = REFERENCE.quadrature(256);
    let b0 = scaled_slopes(std::array::from_fn(|j| {
        spec.iter().map(|(_, w)| w[j]).sum::<f64>() / (48.0 * PI.powi(2))
    }));
    let p = 0.5;
    let ball = integrate(0.0, p, b0, &spec, 40, true);
    let coarse = integrate(0.0, p, b0, &spec, 56, false);
    let infinite = integrate(0.0, p, b0, &spec, 88, false);
    assert!((infinite[0][4] - coarse[0][4]).abs() < 3e-8);
    assert_eq!(infinite[1], [0.0; 5]);
    println!("Order of projections: scalar inverse, V1, V4, bivector, mixed screening.");
    println!("Zero heat, |K|<2, constant matched: {:.12?}", ball[0]);
    println!(
        "Zero heat, full integral, constant matched: {:.12?}",
        infinite[0]
    );
    println!(
        "Zero heat, full integral, constant and kinetic matched: {:.12?}",
        infinite[1]
    );
    for tau in [0.01, 0.0001] {
        let beta = scaled_slopes(scaled_site_variances(&spec, tau, 3.0));
        let values = integrate(tau, p, beta, &spec, 32, false);
        println!("tau={tau}, constant matched: {:.12?}", values[0]);
        println!(
            "tau={tau}, constant and kinetic matched: {:.12?}",
            values[1]
        );
    }
}
