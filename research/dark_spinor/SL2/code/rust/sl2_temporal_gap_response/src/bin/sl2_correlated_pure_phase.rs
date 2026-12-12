//! Gaussian moment bounds for the pure correlated Einstein–Cartan phase.

use std::f64::consts::PI;

/// Sum the pointwise field variance and one coordinate derivative
/// variance on a symmetric box of four Fourier labels.
fn fourier_variances(cut: i32) -> (f64, f64) {
    let a = 4.0 * PI * PI;
    let mut variance = 0.0;
    let mut derivative = 0.0;
    // Group equal squared radii before summing so that the nonzero
    // correction is accumulated prior to adding the constant mode.
    for i in -cut..=cut {
        for j in -cut..=cut {
            for k in -cut..=cut {
                for l in -cut..=cut {
                    let radius_sq = i * i + j * j + k * k + l * l;
                    if radius_sq == 0 {
                        continue;
                    }
                    let coefficient = (1.0 + a * f64::from(radius_sq)).powi(-8);
                    variance += coefficient;
                    derivative += a * f64::from(i * i) * coefficient;
                }
            }
        }
    }
    (variance, derivative)
}

/// Bound the mean integrated absolute scalar curvature by the positive
/// curvature action. v is the pointwise Gaussian variance and d the
/// variance of a coordinate derivative of one real component.
fn bounds(v: f64, d: f64) -> [f64; 4] {
    // Pauli coefficient Wick contractions for one coordinate plane.
    let f2 = 24.0 * d + 192.0 * v * v;
    let volume = (2.0 * v).exp();
    // Gaussian shift by the reciprocal determinant gives this fourth
    // moment of the squared coframe norm bound.
    let second_minors =
        (3.0 / 8.0) * volume * (36.0 + 13.0 * (4.0 * v).exp() + 84.0 * v + 60.0 * v * v);
    let i = f2 * second_minors;
    let r = 4.0 * 3.0_f64.sqrt() * (volume * i).sqrt();
    [volume, f2, i, r]
}

fn main() {
    let cut = 8;
    let (v, d) = fourier_variances(cut);
    let (v_coarse, d_coarse) = fourier_variances(cut / 2);
    println!("Nonzero-mode variance: {v:.16e}; derivative variance: {d:.16e}");
    assert!((v - v_coarse).abs() < 1e-17);
    assert!((d - d_coarse).abs() < 1e-16);
    let a = 4.0 * PI * PI;
    let v_tail = (80.0 / 12.0) * a.powi(-8) * f64::from(cut).powi(-12);
    let d_tail = 8.0 * a.powi(-7) * f64::from(cut).powi(-10);
    println!("Analytic infinite-mode tail bounds: {v_tail:.8e}, {d_tail:.8e}");
    let [volume, f2, i, r] = bounds(1.0 + v + v_tail, d + d_tail);
    println!("Moment bounds: V={volume:.12}, plane F2={f2:.10}, I={i:.8}, Rabs={r:.8}");
    assert!(volume < 7.390 && r < 15000.0);
}
