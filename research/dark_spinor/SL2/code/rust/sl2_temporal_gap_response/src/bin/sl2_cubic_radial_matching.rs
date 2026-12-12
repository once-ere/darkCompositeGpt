//! Test an invariant cubic correction that holds the spectral Hessians fixed.

use std::f64::consts::PI;

use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

/// Apply a three-site real circulant multiplier. Its constant eigenvalue
/// is d0 and its eigenvalue on both mean-zero modes is d1.
fn delta(v: [f64; 3], d0: f64, d1: f64) -> [f64; 3] {
    let mean = v.iter().sum::<f64>() / 3.0;
    v.map(|x| d0 * mean + d1 * (x - mean))
}

/// We expand about a homogeneous radius r in direction (amplitude, phase).
/// These are the coefficients of the polynomial chi(t), and the t²
/// coefficient in chi(t)² * Delta chi(t) gives half the Hessian.
fn directional_hessian(r: f64, m: f64, a: [f64; 3], p: [f64; 3], d0: f64, d1: f64) -> f64 {
    let c0 = [r * r - m * m; 3];
    let c1 = a.map(|v| 2.0 * r * v);
    let c2: [f64; 3] = std::array::from_fn(|j| a[j] * a[j] + p[j] * p[j]);
    let d0c = delta(c0, d0, d1);
    let d1c = delta(c1, d0, d1);
    let d2c = delta(c2, d0, d1);
    let quadratic: f64 = (0..3)
        .map(|j| {
            c0[j].powi(2) * d2c[j]
                + 2.0 * c0[j] * c1[j] * d1c[j]
                + (c1[j].powi(2) + 2.0 * c0[j] * c2[j]) * d0c[j]
        })
        .sum();
    -quadratic / (8.0 * m.powi(4))
}

fn main() {
    let m = REFERENCE.mass_squared.sqrt();
    let d0 = 0.08;
    let d1 = 0.17;
    let a = [0.2, -0.4, 0.2];
    let p = [0.3, 0.1, -0.2];
    let h = 1e-5;
    let at_center = directional_hessian(m, m, a, p, d0, d1);
    let derivative = (directional_hessian(m + h, m, a, p, d0, d1)
        - directional_hessian(m - h, m, a, p, d0, d1))
        / (2.0 * h);
    let expected = -(2.0 * d1 + d0) / m * a.iter().map(|v| v * v).sum::<f64>();
    let phase_slope = (directional_hessian(m + h, m, [0.0; 3], p, d0, d1)
        - directional_hessian(m - h, m, [0.0; 3], p, d0, d1))
        / (2.0 * h);
    assert_eq!(at_center, 0.0);
    assert!(phase_slope.abs() < 1e-8 && (derivative - expected).abs() < 1e-8);
    println!("Matched Hessian contribution at the selected radius = {at_center:.12}");
    println!("Directional derivative: computed={derivative:.12} formula={expected:.12}");
    println!("Phase-only directional derivative = {phase_slope:.4e}");

    // The vector force grows no faster than L². Only the two pair
    // channels enter the coefficient of L² log L after the cubic match.
    let nodes = REFERENCE.quadrature(192);
    let total: f64 = nodes.iter().map(|(_, w)| w[0] + w[1]).sum();
    let asymptotic = -m * total / (32.0 * PI.powi(4));
    println!("Amplitude and phase total spectral weight = {total:.12}");
    println!("After cubic matching, L² log L coefficient = {asymptotic:.12}");
}
