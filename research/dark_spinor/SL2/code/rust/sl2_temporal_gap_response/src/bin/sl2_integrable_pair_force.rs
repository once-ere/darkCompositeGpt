//! Finite phase contribution from a symmetry-preserving third-order match.

use std::f64::consts::PI;

use sl2_temporal_gap_response::quadrature::gauss;
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

/// Integrate s/[(s+nu)(s+a)^2] on the nonnegative real line.
/// The reference has either a massless atom or nu at least 4a, so the
/// removable singularity at nu=a need not be evaluated numerically.
fn radial_mass_integral(nu: f64, a: f64) -> f64 {
    if nu == 0.0 {
        return 1.0 / a;
    }
    if !nu.is_finite() {
        return 0.0;
    }
    let t = a / nu;
    // Divide numerator and denominator by powers of nu first, so that
    // the squared large spectral mass cannot cause machine overflow.
    (t - 1.0 + (nu.ln() - a.ln())) / (nu * (t - 1.0).powi(2))
}

fn main() {
    // A three-site symmetric stencil with X=x_mode on the mean-zero
    // subspace gives B_X(p)=(x_mode/6) sum_{i,j} (p_i-p_j)^2.
    let m = REFERENCE.mass_squared.sqrt();
    let x_mode = 0.21;
    let p = [0.3_f64, -0.1, -0.2];
    let pairs: f64 = p
        .iter()
        .flat_map(|&a| p.iter().map(move |&b| (a - b).powi(2)))
        .sum();
    let derivative = x_mode * pairs / 6.0;
    let expected = x_mode * p.iter().map(|d| d * d).sum::<f64>();
    assert!((derivative - expected).abs() < 1e-14);
    println!("Kinetic cubic Hessian derivative = {derivative:.12}");

    // Calibrate the radial Fourier multiplier so that its two-input
    // and its constant-mode contributions cancel the amplitude slope.
    let a0 = 0.31;
    let a1 = -0.17;
    let f0 = m * a0 / 3.0;
    let f1 = m * (0.5 * a1 - a0 / 6.0);
    assert!((a0 - 3.0 * f0 / m).abs() < 1e-14);
    assert!((a1 - (2.0 * f1 + f0) / m).abs() < 1e-14);
    println!("Amplitude slope cancellation at both stencil eigenvalues: passed");

    let a = m * m;
    let nodes = REFERENCE.quadrature(160);
    let amp_zero: f64 = nodes
        .iter()
        .filter(|(nu, _)| *nu > 0.0)
        .map(|(nu, w)| w[0] / nu)
        .sum();
    let delta0 = 1.0 / amp_zero;
    let spectral_first: f64 = nodes
        .iter()
        .map(|(nu, w)| w[1] * radial_mass_integral(*nu, a))
        .sum();
    let prefactor = delta0 * a * a / (32.0 * PI.powi(2) * m);
    let by_spectrum = prefactor * spectral_first;
    let radial_first: f64 = [0.0, 0.5, 0.9, 0.99, 0.999, 1.0]
        .windows(2)
        .flat_map(|ends| gauss(128, ends[0], ends[1]))
        .map(|(u, w)| {
            let s = a * u / (1.0 - u);
            let phase: f64 = nodes.iter().map(|(nu, w)| w[1] / (s + nu)).sum();
            w * s * phase / a
        })
        .sum();
    let by_radius = prefactor * radial_first;
    println!("Amplitude curvature at zero transfer = {delta0:.12}");
    println!("Finite phase force: spectral-first={by_spectrum:.12} radial-first={by_radius:.12}");
    assert!((by_spectrum - by_radius).abs() < 2e-10);
}
