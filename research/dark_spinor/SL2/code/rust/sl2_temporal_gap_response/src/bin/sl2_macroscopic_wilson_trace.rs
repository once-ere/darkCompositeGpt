//! Drift and variance of the logarithmic Wilson trace in the spacelike phase.

use sl2_temporal_gap_response::quadrature::half_line;

/// Antiderivatives of log(x) and log(x)^2, including their limits at zero.
fn primitive(x: f64) -> [f64; 2] {
    if x == 0.0 {
        return [0.0, 0.0];
    }
    let ln = x.ln();
    [x * (ln - 1.0), x * ((ln - 1.0).powi(2) + 1.0)]
}

/// The squared norm of a uniform spinor lies uniformly between the
/// squared singular values. Integrate its two log moments exactly.
fn angular_moments(y: f64, eps: f64) -> [f64; 2] {
    let split = ((y - eps) * (y + eps)).sqrt();
    let upper = y + split;
    let lower = eps * eps / upper;
    if split <= 1e-6 * y {
        // The symmetric interval has a quadratic midpoint error.
        let logarithm = y.ln();
        return [logarithm, logarithm * logarithm];
    }
    let high = primitive(upper);
    let low = primitive(lower);
    [
        (high[0] - low[0]) / (2.0 * split),
        (high[1] - low[1]) / (2.0 * split),
    ]
}

/// Average over the Cartan density after y = eps + u^2. The change
/// of variables removes the square-root behavior at the lower end.
fn radial_moments(eps: f64, order: usize) -> [f64; 2] {
    let mut normalizer = 0.0;
    let mut sums = [0.0; 2];
    for (u, weight) in half_line(order, &[0.0, 0.015625, 0.0625, 0.25, 1.0, 2.0, 4.0, 8.0]) {
        let y = eps + u * u;
        let density = weight * 2.0 * u * u * (2.0 * eps + u * u).sqrt() * (-y).exp();
        let moments = angular_moments(y, eps);
        normalizer += density;
        sums[0] += density * moments[0];
        sums[1] += density * moments[1];
    }
    let mean = sums[0] / normalizer;
    [mean, sums[1] / normalizer - mean * mean]
}

fn main() {
    for eps in [0.1, 0.01, 0.001, 0.0] {
        let fine = radial_moments(eps, 48);
        let coarse = radial_moments(eps, 28);
        assert!((fine[0] - coarse[0]).abs() < 1e-9);
        assert!((fine[1] - coarse[1]).abs() < 1e-9);
        println!("eps={eps}: mean={:.12}, variance={:.12}", fine[0], fine[1]);
        if eps == 0.0 {
            let euler_gamma = 0.577_215_664_901_532_9;
            assert!((fine[0] - (2.0_f64.ln() - euler_gamma)).abs() < 1e-10);
            assert!((fine[1] - std::f64::consts::PI.powi(2) / 6.0).abs() < 1e-10);
        }
    }
}
