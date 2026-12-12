//! Volume, homogeneous gap and quartic coefficients of the SL2 PV determinant.

use std::f64::consts::PI;

/// Flat radial integrals in units of the PV scale squared. The four
/// mass coefficients cancel polynomial terms through degree two.
fn flat_coefficients(t: f64, scale: f64) -> [f64; 3] {
    let eps = t / scale.powi(2);
    let masses = [eps, eps + 1.0, eps + 2.0, eps + 3.0];
    let coeff = [1.0, -3.0, 3.0, -1.0];
    let moment = |degree: i32| -> f64 {
        masses
            .into_iter()
            .zip(coeff)
            .map(|(a, c)| c * a.powi(degree) * a.ln())
            .sum()
    };
    [
        -moment(2) / (16.0 * PI.powi(2)),
        moment(1) / (8.0 * PI.powi(2)),
        -moment(0) / (8.0 * PI.powi(2) * scale.powi(2).ln()),
    ]
}

fn main() {
    let volume = (9.0 * 3.0_f64.ln() - 12.0 * 2.0_f64.ln()) / (16.0 * PI.powi(2));
    let gap = (6.0 * 2.0_f64.ln() - 3.0 * 3.0_f64.ln()) / (8.0 * PI.powi(2));
    println!(
        "Limits: volume={volume:.14}, gap={gap:.14}, quartic={:.14}",
        1.0 / (8.0 * PI.powi(2))
    );
    for scale in [10.0, 100.0, 1000.0] {
        let a = flat_coefficients(0.49, scale);
        println!(
            "M={scale}: volume={:.12}, gap={:.12}, quartic={:.12}",
            a[0], a[1], a[2]
        );
        if scale == 1000.0 {
            assert!((a[0] - volume).abs() < 1e-8);
            assert!((a[1] - gap).abs() < 1e-7);
        }
    }
}
