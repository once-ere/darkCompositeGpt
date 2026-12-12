//! Temporal Dirac spectrum and subtracted determinant for a cusp lapse.

use std::f64::consts::{PI, TAU};

/// Resolve each smooth quarter of the unit circle independently.
/// The lapse is continuous and has a cusp at the two zeros of sin.
fn lapse_length() -> f64 {
    let rule = sl2_temporal_gap_response::quadrature::gauss(20, 0.0, 0.25);
    4.0 * rule
        .into_iter()
        .map(|(t, w)| w * (1.0 + (TAU * t).sin()))
        .sum::<f64>()
}

/// The exact time change gives eigenvalue squares (2*pi*n/L)^2.
/// At each Fourier label spin degeneracy is four. Combine four
/// Pauli–Villars logarithms using a stable rational deficit.
fn determinant(length: f64, cut: usize) -> f64 {
    let a: f64 = 6.25;
    let mut value = 0.0;
    for n in 0..=cut {
        let t = 0.49 + (TAU * n as f64 / length).powi(2);
        let deficit = a.powi(3) * (2.0 * t + 3.0 * a) / ((t + a).powi(3) * (t + 3.0 * a));
        let multiplicity = if n == 0 { 2.0 } else { 4.0 };
        value += multiplicity * (-deficit).ln_1p();
    }
    value
}

fn main() {
    let length = lapse_length();
    assert!((length - 1.0 - 2.0 / PI).abs() < 1e-14);
    let log_det = determinant(length, 160);
    assert!((log_det - determinant(length, 80)).abs() < 1e-9);
    println!("Proper time period: {length:.12}");
    println!("First nonzero temporal frequency: {:.12}", TAU / length);
    println!("Zero-spatial-mode subtracted log determinant: {log_det:.12}");
}
