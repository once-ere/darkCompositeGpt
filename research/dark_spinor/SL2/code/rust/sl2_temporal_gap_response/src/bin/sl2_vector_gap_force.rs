//! Cutoff coefficients of the vector block of the fluctuation gap force.

use std::f64::consts::PI;

use sl2_temporal_gap_response::quadrature::gauss;
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

/// Differentiate the one-loop vector Hessian with respect to the
/// uniform fermion mass while the bare matching kernel stays fixed.
/// Map the smaller Feynman parameter half to resolve its narrow layer
/// at hard vector momentum, and use symmetry for the other half.
fn pv_triangle(k: f64, m: f64, lambda: f64, rule: &[(f64, f64)]) -> f64 {
    let k2 = k * k;
    let lambda2 = lambda * lambda;
    let scale = m * m / (m * m + k2);
    let extent = (0.5 / scale).sqrt().asinh();
    let integral: f64 = rule
        .iter()
        .map(|&(u, w)| {
            let z = extent * u;
            let x = scale * z.sinh().powi(2);
            let jacobian = scale * extent * (2.0 * z).sinh();
            let t = x * (1.0 - x) * k2;
            let a = m * m + t;
            // The rational divided difference avoids cancellation between
            // the three Pauli–Villars masses at large transfer.
            let pv = 2.0 * lambda2 * lambda2 / (a * (a + lambda2) * (a + 2.0 * lambda2));
            2.0 * w * jacobian * t * pv
        })
        .sum();
    -m * integral / PI.powi(2)
}

fn main() {
    let mass = REFERENCE.mass_squared.sqrt();
    let lambda = 2.0;
    let nodes = gauss(96, 0.0, 1.0);
    let vector_weight: f64 = REFERENCE.quadrature(160).iter().map(|(_, w)| w[2]).sum();
    println!("Total vector spectral weight = {vector_weight:.12}");

    // The integrated Pauli–Villars difference is a second difference
    // of a log(a) times a, with the three squared regulator masses a.
    let squared_masses = [
        mass * mass,
        mass * mass + lambda * lambda,
        mass * mass + 2.0 * lambda * lambda,
    ];
    let j: f64 = squared_masses
        .into_iter()
        .zip([1.0, -2.0, 1.0])
        .map(|(a, c)| c * a * a.ln())
        .sum();
    let hard_triangle = -2.0 * mass * j / PI.powi(2);
    let log_coefficient = 3.0 * vector_weight * hard_triangle / (16.0 * PI.powi(2));
    println!("Fixed Λ={lambda}: J={j:.12} hard k²T={hard_triangle:.12} gap log coefficient={log_coefficient:.12}");
    for k in [100.0_f64, 1000.0, 10000.0] {
        let scaled = k * k * pv_triangle(k, mass, lambda, &nodes);
        println!("k={k:.0}: k²T={scaled:.12}");
        if k >= 10000.0 {
            assert!((scaled - hard_triangle).abs() < 3e-6);
        }
    }

    let prefactor = -3.0 * mass * vector_weight / (16.0 * PI.powi(4));
    for eta in [0.5_f64, 1.0, 2.0] {
        // Integrate the scaled radial fraction analytically first and
        // evaluate only the remaining Feynman-parameter integral here.
        let e = eta * eta;
        let ratio: f64 = nodes
            .iter()
            .map(|&(x, w)| {
                let t = x * (1.0 - x);
                w * e * ((t / e).ln_1p() - (t / (2.0 * e)).ln_1p()) / t
            })
            .sum();
        assert!((0.0..0.5).contains(&ratio));
        println!("Λ/L={eta}: gap L² coefficient = {:.12}", prefactor * ratio);
    }
    println!(
        "Unregulated triangle first: gap L² coefficient = {:.12}",
        prefactor / 2.0
    );
}
