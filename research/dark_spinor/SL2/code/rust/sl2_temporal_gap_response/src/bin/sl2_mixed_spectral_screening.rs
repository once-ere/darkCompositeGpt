//! Integrate the amplitude/vector part of the Gaussian correction to screening.

use std::f64::consts::PI;

use sl2_temporal_gap_response::mixed_triangle::amplitude_vector_triangle;
use sl2_temporal_gap_response::quadrature::gauss;
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

/// Only the entries T11, T14 and T22 are needed for the external transverse
/// trace when Q points along e4 and K is in the e1-e4 plane. The other
/// nonzero transverse entry is T33=T22. Subtract T(0,K)=0 inside the
/// integral, so the hard-momentum expression does not subtract large sums.
fn transverse_entries(q: f64, k: f64, theta: f64, nodes: &[(f64, f64)]) -> [f64; 3] {
    let mass_squared = REFERENCE.mass_squared;
    let kx = k * theta.sin();
    let qk = q * k * theta.cos();
    let k2 = k * k;
    let q2 = q * q;
    let l2 = kx * kx + (q + k * theta.cos()).powi(2);
    // Split at 1/2, then cluster the x nodes near 0 and 1 on the scale
    // m²/k², where the Feynman denominator changes most rapidly.
    let scale = mass_squared / (k2 + mass_squared);
    let extent = (0.5 / scale).sqrt().asinh();
    let mut result = [0.0; 3];
    for &(t, wt) in nodes {
        let v = extent * t;
        let edge = scale * v.sinh().powi(2);
        let wx = wt * scale * extent * (2.0 * v).sinh();
        for x in [edge, 1.0 - edge] {
            let d0 = mass_squared + x * (1.0 - x) * k2;
            let bare = x * (1.0 - 2.0 * x);
            let u0_11 = bare * (k2 - 2.0 * kx * kx);
            let u0_14 = -2.0 * bare * kx * k * theta.cos();
            let u0_22 = bare * k2;
            for &(u, wu) in nodes {
                let y = (1.0 - x) * u;
                let z = (1.0 - x) * (1.0 - u);
                let d = mass_squared + x * y * l2 + x * z * k2 + y * z * q2;
                let dh = y * ((1.0 - y) * q2 + 2.0 * x * qk);
                let du = y * (1.0 - 2.0 * y) * q2 + (4.0 * x * y - 1.0) * qk;
                let weight = wx * wu * (1.0 - x) / d;
                result[0] += weight * (du - u0_11 * dh / d0);
                result[1] += weight * ((1.0 - 4.0 * x * y) * kx * q - u0_14 * dh / d0);
                result[2] += weight * (du - u0_22 * dh / d0);
            }
        }
    }
    result.map(|entry| -mass_squared.sqrt() * entry / (2.0 * PI.powi(2)))
}

/// Return the scalar correction to the inverse transverse covariance.
/// Q has length q. The finite-ball option provides an independent replay
/// target for Wolfram alongside the two whole-domain refinement passes.
fn screening(q: f64, order: usize, whole_domain: bool) -> f64 {
    let spectral = REFERENCE.quadrature(3 * order);
    let inner = gauss(order, 0.0, 1.0);
    let angular = gauss(order, 0.0, PI);
    let radial = if whole_domain {
        let cuts = [0.0, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0, 128.0];
        let mut points: Vec<_> = cuts
            .windows(2)
            .flat_map(|pair| gauss(order, pair[0], pair[1]))
            .collect();
        // Use 1/k beyond the final panel with matching radial scale.
        let end = cuts[cuts.len() - 1];
        points.extend(
            gauss(order, 0.0, 1.0)
                .into_iter()
                .map(|(u, w)| (end / (1.0 - u), end * w / (1.0 - u).powi(2))),
        );
        points
    } else {
        gauss(2 * order, 0.0, 2.0)
    };

    let mut integral = 0.0;
    for (k, wk) in radial {
        let vector: f64 = spectral.iter().map(|(nu, w)| w[2] / (k * k + nu)).sum();
        for &(theta, wa) in &angular {
            let l2 = (k * theta.sin()).powi(2) + (q + k * theta.cos()).powi(2);
            let amplitude: f64 = spectral.iter().map(|(nu, w)| w[0] / (l2 + nu)).sum();
            let [t11, t14, t22] = transverse_entries(q, k, theta, &inner);
            let projected_norm = (t11 * t11 + t14 * t14 + 2.0 * t22 * t22) / 3.0;
            let volume = wk * wa * k.powi(3) * theta.sin().powi(2) / (4.0 * PI.powi(3));
            integral -= volume * amplitude * vector * projected_norm;
        }
    }
    integral
}

fn main() {
    // Compare the cancellation-resistant expression against the original
    // tensor with both orientations at oblique and soft-scalar momenta.
    let nodes = gauss(100, 0.0, 1.0);
    for (q, k, theta) in [(1.0, 1.3, 1.1_f64), (1.0, 1.0, PI), (2.0, 6.0, 2.3)] {
        let tensor = amplitude_vector_triangle(
            [0.0, 0.0, 0.0, q],
            [k * theta.sin(), 0.0, 0.0, k * theta.cos()],
            REFERENCE.mass_squared.sqrt(),
            &nodes,
        );
        let stable = transverse_entries(q, k, theta, &nodes);
        let reference = [tensor[0][0], tensor[0][3], tensor[1][1]];
        println!("Triangle check at q={q}, k={k}: {stable:?} versus {reference:?}");
        assert!(stable
            .iter()
            .zip(reference)
            .all(|(a, b)| (a - b).abs() < 2e-13));
    }
    println!("Original and subtracted triangle entries agree at all three test points.");
    for order in [24, 40, 64] {
        for q in [1.0, 2.0] {
            let ball = screening(q, order, false);
            let whole = screening(q, order, true);
            assert!(whole < ball && ball < 0.0);
            println!("q={q} order={order} ball(k<2)={ball:.12} full={whole:.12}");
        }
    }
}
