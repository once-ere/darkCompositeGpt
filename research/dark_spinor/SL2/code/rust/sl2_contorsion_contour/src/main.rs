//! DS-G97v. Check the normalized Fresnel contour and a fluctuating-coframe
//! example. The physical Hessian spectrum and axial coefficient come from
//! DS-G97g. The numerical example integrates the auxiliary sector only.

use std::f64::consts::FRAC_1_SQRT_2;

/// Compute the complex contour covariance in one eigenmode of the
/// real symmetric contorsion Hessian, for unit cell volume.
fn covariance(lambda: f64) -> (f64, f64) {
    let re = FRAC_1_SQRT_2 / lambda.abs().sqrt();
    let im = lambda.signum() * re;
    (re * re - im * im, 2.0 * re * im)
}

/// Midpoint approximation on the time coordinate of the unit box.
/// The other three volume factors sum to one since the example is
/// spatially uniform. kappa=1 and the frame current is J^0=1+t.
fn phase_at_resolution(u: f64, cells: usize) -> f64 {
    (0..cells)
        .map(|i| {
            let t = (i as f64 + 0.5) / cells as f64;
            (1.0 + u * t).powi(4) * (1.0 + t).powi(2)
        })
        .sum::<f64>()
        * 3.0
        / (16.0 * cells as f64)
}

/// Integrate the same phase exactly in time by expanding the determinant
/// (1+u*t)^4 and multiplying by (1+t)^2 before integrating each monomial.
fn continuum_phase(u: f64) -> f64 {
    let binomial = [1.0, 4.0, 6.0, 4.0, 1.0];
    binomial
        .iter()
        .enumerate()
        .map(|(k, coeff)| {
            let z = k as f64;
            coeff * u.powi(k as i32) * (1.0 / (z + 1.0) + 2.0 / (z + 2.0) + 1.0 / (z + 3.0))
        })
        .sum::<f64>()
        * 3.0
        / 16.0
}

/// Average the unit-modulus axial-current phase over a uniform coframe
/// mode u in [-0.1,0.1]. This probability is a specified input.
fn average(phase: impl Fn(f64) -> f64) -> (f64, f64) {
    let cells = 16_384;
    let (mut re, mut im) = (0.0, 0.0);
    for i in 0..cells {
        let u = -0.1 + 0.2 * (i as f64 + 0.5) / cells as f64;
        let (sin, cos) = phase(u).sin_cos();
        re += cos;
        im += sin;
    }
    (re / cells as f64, im / cells as f64)
}

fn main() {
    for lambda in [-2.0, -1.0, 1.0, 2.0] {
        let (re, im) = covariance(lambda);
        assert_eq!(re, 0.0);
        assert!((im - 1.0 / lambda).abs() < 1e-14);
    }
    assert_eq!(continuum_phase(0.0), 7.0 / 16.0);
    let (re, im) = average(continuum_phase);
    println!("continuum real {re:.12}, imaginary {im:.12}");
    println!("cells,real,imaginary,absolute_error");
    for n in [4, 8, 16, 32, 64, 128] {
        let (rn, inm) = average(|u| phase_at_resolution(u, n));
        let err = (rn - re).hypot(inm - im);
        println!("{n},{rn:.12},{inm:.12},{err:.12e}");
    }
}
