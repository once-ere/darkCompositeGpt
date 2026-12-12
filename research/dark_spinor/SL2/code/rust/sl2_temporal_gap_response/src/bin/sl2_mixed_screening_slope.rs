//! Zero-momentum vector kinetic correction from two mixed triangles.

use std::f64::consts::PI;

use sl2_temporal_gap_response::mixed_triangle::amplitude_vector_triangle;
use sl2_temporal_gap_response::quadrature::gauss;
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

/// Coefficient of (Q·K) I - K Q^T in the small-Q triangle.
/// At small k integrate the smooth parameter form to avoid the
/// cancellation between the two 1/k² terms in its closed form.
fn coefficient(k: f64, mass: f64, rule: &[(f64, f64)]) -> f64 {
    let m2 = mass * mass;
    let k2 = k * k;
    let parameter = if k < mass {
        rule.iter()
            .map(|&(x, w)| {
                let t = x * (1.0 - x);
                w * (1.0 - 2.0 * t) / (m2 + t * k2)
            })
            .sum()
    } else {
        let i0 = 4.0 * (k / (2.0 * mass)).asinh() / (k * (k2 + 4.0 * m2).sqrt());
        (1.0 + 2.0 * m2 / k2) * i0 - 2.0 / k2
    };
    mass * parameter / (4.0 * PI.powi(2))
}

/// Map the radial half-line using k=2m u/(1-u). The angular average
/// has already been performed and gives 1/(16 π²).
fn slope(order: usize, mass: f64) -> f64 {
    let spectral = REFERENCE.quadrature(3 * order);
    let parameter = gauss(24, 0.0, 1.0);
    let mut value = 0.0;
    for (u, w) in gauss(order, 0.0, 1.0) {
        let k = 2.0 * mass * u / (1.0 - u);
        let k2 = k * k;
        let jacobian = 2.0 * mass / (1.0 - u).powi(2);
        let amplitude: f64 = spectral.iter().map(|(nu, a)| a[0] / (k2 + nu)).sum();
        let vector: f64 = spectral.iter().map(|(nu, a)| a[2] / (k2 + nu)).sum();
        value -= w
            * jacobian
            * k.powi(5)
            * amplitude
            * vector
            * coefficient(k, mass, &parameter).powi(2)
            / (16.0 * PI.powi(2));
    }
    value
}

fn main() {
    let mass = REFERENCE.mass_squared.sqrt();
    let nodes = gauss(64, 0.0, 1.0);
    // Check the derivative using the full original triangle at opposite
    // signed probe momenta, preserving the fixed vector momentum K.
    let h = 1e-4;
    let k = [0.5, 0.0, 0.0, 0.75];
    let plus = amplitude_vector_triangle([0.0, 0.0, 0.0, h], k, mass, &nodes);
    let minus = amplitude_vector_triangle([0.0, 0.0, 0.0, -h], k, mass, &nodes);
    let closed = -k[0] * coefficient(k[0].hypot(k[3]), mass, &nodes);
    let difference = (plus[0][3] - minus[0][3]) / (2.0 * h);
    assert!((closed - difference).abs() < 1e-8);
    println!("Triangle slope T14 closed={closed:.12} symmetric difference={difference:.12}");
    for order in [32, 64, 96, 144] {
        let result = slope(order, mass);
        assert!(result < 0.0);
        println!("order={order} slope={result:.12}");
    }
}
