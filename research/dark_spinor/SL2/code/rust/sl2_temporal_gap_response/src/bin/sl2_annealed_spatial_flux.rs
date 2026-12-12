//! Inverse coframe moments controlling the spatial Dirichlet form.

use std::f64::consts::PI;

use sl2_temporal_gap_response::quadrature::{gauss, half_line};

/// If the spatial determinant is positive, its last orthogonal
/// column component Z is a half-normal independent of the first
/// two columns' area A. Its truncated inverse first moment is the
/// annealed flux E[A/Z; Z>=eps].
fn truncated_flux(eps: f64) -> f64 {
    let mut integral: f64 = gauss(80, eps.ln(), 0.0)
        .into_iter()
        .map(|(u, w)| w * (-0.5 * (2.0 * u).exp()).exp())
        .sum();
    integral += half_line(36, &[1.0, 2.0, 4.0, 8.0])
        .into_iter()
        .map(|(z, w)| w * (-0.5 * z * z).exp() / z)
        .sum::<f64>();
    2.0 * (2.0 / PI).sqrt() * integral
}

/// The three- and two-dimensional chi densities give the area of the
/// first two Gaussian columns by Gram–Schmidt. Integrate independently
/// to check the closed area expectation E[A]=2.
fn chi_mean(dimension: i32) -> f64 {
    half_line(36, &[0.0, 1.0, 2.0, 4.0, 8.0])
        .into_iter()
        .map(|(r, w)| {
            let factor = if dimension == 3 {
                (2.0 / PI).sqrt()
            } else {
                1.0
            };
            w * factor * r.powi(dimension) * (-0.5 * r * r).exp()
        })
        .sum()
}

fn main() {
    let area = chi_mean(3) * chi_mean(2);
    assert!((area - 2.0).abs() < 1e-13);
    println!("First two-column area mean = {area:.12}");
    println!(
        "Flux coefficient of log(1/epsilon) = {:.12}",
        2.0 * (2.0 / PI).sqrt()
    );
    for eps in [0.1_f64, 0.01, 0.001, 1e-5] {
        let value = truncated_flux(eps);
        println!(
            "epsilon={eps:.0e}: truncated alpha={value:.12}, ratio={:.12}",
            value / (-eps.ln())
        );
    }
}
