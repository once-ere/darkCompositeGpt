//! Recalculate the local-square contact term from the two-particle spectrum.

use std::f64::consts::PI;

use sl2_temporal_gap_response::quadrature::gauss;
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

/// Width of the Feynman-parameter interval for which both internal
/// squared spectral masses can contribute below squared mass z.
fn phase_space(z: f64, a: f64, b: f64) -> f64 {
    if z <= (a + b).powi(2) {
        return 0.0;
    }
    ((1.0 - (a + b).powi(2) / z) * (1.0 - (a - b).powi(2) / z)).sqrt()
}

/// Amplitude density in log squared mass for the reference m=1/2.
/// The logarithmic coordinate is important at large pair mass.
fn measure_per_log(ell: f64) -> f64 {
    let beta = (-(-ell).exp_m1()).sqrt();
    let log = ell + 2.0 * beta.ln_1p();
    let re = 0.02 - 0.05 * (-ell).exp() - beta.powi(2) * (-2.0 + beta * log) / (8.0 * PI.powi(2));
    let im = beta.powi(3) / (8.0 * PI);
    im / (PI * (re * re + im * im))
}

/// Integrate the strictly positive two-particle density at a finite z.
/// The triangular domain in masses is treated exactly. Substitution
/// y=1-v² in the inner panel resolves its square-root endpoint.
fn density(z: f64, order: usize) -> f64 {
    let limit = z.sqrt();
    if limit <= 2.0 {
        return 0.0;
    }
    let nodes = gauss(order, 0.0, 1.0);
    let max_a = (limit - 1.0).ln();
    let mut value = 0.0;
    for &(x, wx) in &nodes {
        let log_a = max_a * x;
        let a = log_a.exp();
        let max_b = (limit - a).ln();
        for &(v, wv) in &nodes {
            let log_b = max_b * (1.0 - v * v);
            let b = log_b.exp();
            value += 8.0
                * wx
                * wv
                * v
                * max_a
                * max_b
                * measure_per_log(2.0 * log_a)
                * measure_per_log(2.0 * log_b)
                * phase_space(z, a, b);
        }
    }
    value / (72.0 * PI.powi(2))
}

fn main() {
    let total: f64 = REFERENCE.quadrature(192).iter().map(|(_, w)| w[0]).sum();
    println!(
        "Asymptotic density per squared mass = {:.12}",
        total * total / (72.0 * PI.powi(2))
    );
    assert_eq!(density(4.0, 64), 0.0);
    for z in [16.0, 100.0, 10000.0, 1e8] {
        let low = density(z, 192);
        let check = density(z, 320);
        println!(
            "z={z:.0}, pair-density = {check:.12}, refinement difference = {:.3e}",
            (low - check).abs()
        );
        assert!((low - check).abs() < 3e-6);
    }

    // Test the dispersive identity independently with two fixed masses
    // 1 and 2. Suppress the common 1/(8π²N²) factor on both sides.
    let s = 3.0;
    let direct: f64 = gauss(80, 0.0, 1.0)
        .iter()
        .map(|&(x, w)| -w * (x * (1.0 - x) * s / (x + 4.0 * (1.0 - x))).ln_1p())
        .sum();
    let dispersion: f64 = gauss(100, 0.0, 1.0)
        .iter()
        .map(|&(u, w)| {
            let z = 9.0 / (1.0 - u * u);
            let jac = 18.0 * u / (1.0 - u * u).powi(2);
            -w * jac * phase_space(z, 1.0, 2.0) * s / (z * (s + z))
        })
        .sum();
    assert!((direct - dispersion).abs() < 1e-13);
    println!("Two-mass subtraction: parameter={direct:.12}, dispersion={dispersion:.12}");
}
