//! DS-G98g. Test joint shift–lapse regularity with an integer rank
//! certificate, and replay the oriented half-line lapse distribution.

use sl2_shift_constraint::{joint_derivative, rank_mod};
use std::f64::consts::PI;

/// Fourier transform the lapse test exp(-y^2/2)*(1+y/4) first,
/// then integrate the half-line. At s=14 the Gaussian tail is tiny.
fn lapse_test(delta: f64) -> (f64, f64) {
    let dx = 14.0 / 32_768.0;
    let (mut real, mut imag) = (0.0, 0.0);
    for i in 0..32_768 {
        let s = (f64::from(i) + 0.5) * dx;
        let w = (2.0 * PI).sqrt() * dx * s.powi(3) * (-delta * s - s * s / 2.0).exp();
        real += w;
        imag += w * s / 4.0;
    }
    (real, imag)
}

fn main() {
    for n in [2_usize, 3, 4] {
        let flat = rank_mod(joint_derivative(n, false, 26));
        let varying = rank_mod(joint_derivative(n, true, 26));
        assert_eq!(flat, 3 * (n.pow(4) - 1));
        assert_eq!(varying, 4 * n.pow(4));
        println!("N={n}, constant rank={flat}, varying rank={varying}");
    }
    let (a, b) = lapse_test(0.0);
    assert!((a - 2.0 * (2.0 * PI).sqrt()).abs() < 1e-11);
    assert!((b - 0.75 * PI).abs() < 1e-11);
    println!("lapse_damping,real,imaginary");
    for i in 0..=20 {
        let delta = f64::from(i) / 40.0;
        let (a, b) = lapse_test(delta);
        println!("{delta:.8},{a:.12},{b:.12}");
    }
}
