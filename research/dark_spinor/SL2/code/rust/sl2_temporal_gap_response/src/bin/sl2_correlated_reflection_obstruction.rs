//! Reflected difference quotient for the spatial log-volume average.

use std::f64::consts::TAU;

/// Use the stable identity cos(4x)-2cos(3x)+cos(2x)
/// = -4 cos(3x) sin(x/2)^2. The Fourier constant cancels.
fn reflected(h: f64, cut: usize) -> (f64, f64) {
    let mut value = 0.0;
    let mut derivative = 0.0;
    for n in 1..=cut {
        let w = TAU * n as f64;
        let variance = 8.0 * (1.0 + w * w).powi(-8);
        let x = w * h;
        value -= 4.0 * variance * (3.0 * x).cos() * ((0.5 * x).sin() / h).powi(2);
        derivative += variance * w * w;
    }
    (value, derivative)
}

fn main() {
    for h in [0.05, 0.025, 0.01, 0.005] {
        let (value, derivative) = reflected(h, 64);
        let coarse = reflected(h, 32).0;
        assert!((value - coarse).abs() < 1e-25);
        assert!(value < 0.0);
        println!(
            "h={h}: reflected={value:.15e}, derivative variance={derivative:.15e}, ratio={:.12}",
            value / derivative
        );
    }
}
