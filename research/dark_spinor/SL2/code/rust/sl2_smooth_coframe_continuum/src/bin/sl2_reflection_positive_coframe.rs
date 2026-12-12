//! DS-G98d. Time-reflected correlations for the spatially regularized
//! Gaussian reference used before the interacting volume weight.

use std::f64::consts::PI;

const PERIOD: f64 = 8.0;
const FIRST: f64 = 0.25;

/// Each spatial Fourier mode is a periodic oscillator. This covariance
/// uses the pair of forward and backward decaying exponentials.
fn covariance(t: f64, omega: f64) -> f64 {
    ((-omega * t).exp() + (-omega * (PERIOD - t)).exp())
        / (2.0 * omega * (1.0 - (-omega * PERIOD).exp()))
}

fn direct_fourier(t: f64, omega: f64) -> f64 {
    // A finite Fourier sum for a cross-check only. The error is at
    // most (L/2 pi^2) times the tail of sum 1/n^2.
    (omega.powi(-2)
        + 2.0
            * (1..=16384)
                .map(|n| {
                    let wave = 2.0 * PI * f64::from(n) / PERIOD;
                    (wave * t).cos() / (wave * wave + omega * omega)
                })
                .sum::<f64>())
        / PERIOD
}

/// Stable determinant from the two-dimensional reflected Gram vectors.
/// This retains the small positive second direction at long period.
fn determinant(t: f64, omega: f64) -> f64 {
    let oriented_area =
        (-omega * (FIRST + PERIOD / 2.0 - t)).exp() - (-omega * (t + PERIOD / 2.0 - FIRST)).exp();
    (oriented_area / (2.0 * omega * (1.0 - (-omega * PERIOD).exp()))).powi(2)
}

fn main() {
    let t = 1.25;
    let value = determinant(t, 1.0);
    let direct = covariance(2.0 * FIRST, 1.0) * covariance(2.0 * t, 1.0)
        - covariance(FIRST + t, 1.0).powi(2);
    assert!((value - direct).abs() < 1e-15 && value > 0.0);
    assert!((direct_fourier(FIRST + t, 1.0) - covariance(FIRST + t, 1.0)).abs() < 2.5e-5);
    println!(
        "zero-mode covariance at 1.5: {:.12}; determinant at (0.25,1.25): {value:.12}",
        covariance(1.5, 1.0)
    );
    println!("second_time,determinant");
    for i in 0..=70 {
        let t = FIRST + f64::from(i) / 20.0;
        println!("{t:.6},{:.12}", determinant(t, 1.0));
    }
}
