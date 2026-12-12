//! Gaussian temporal-curvature pairing checks on a unit time circle.

use std::f64::consts::{PI, TAU};

/// For the half-circle indicator, Fourier coefficients vanish at
/// even n and remove the derivative numerator at odd n.
fn half_variance(omega: f64, cutoff: usize) -> f64 {
    (1..=cutoff)
        .step_by(2)
        .map(|n| 8.0 / (omega * omega + (TAU * n as f64).powi(2)))
        .sum()
}

fn main() {
    let n = 200_000;
    let bound = 2.0 / (PI * PI * n as f64);
    for omega in [1.0_f64, 4.0_f64] {
        let from_increments = (omega / 4.0).tanh() / omega;
        let sum = half_variance(omega, n);
        assert!(sum <= from_increments && from_increments - sum < bound);
        // A cosine test has exactly two nonzero Fourier coefficients,
        // one half at n=+/-1. The curvature pairing is Gaussian.
        let var = 0.5 * TAU.powi(2) / (TAU.powi(2) + omega * omega);
        let alpha: f64 = 0.3;
        let normalizer = (-0.5 * alpha.powi(2) * var).exp();
        println!("omega={omega}: half variance={from_increments:.12}, cosine variance={var:.12}, cosine phase norm={normalizer:.12}");
        println!(
            "  Fourier half-sum error={:.5e}; bound={bound:.5e}",
            from_increments - sum
        );
    }
}
