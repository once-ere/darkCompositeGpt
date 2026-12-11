//! Gaussian quadrature on finite panels and mapped half-lines.

use std::f64::consts::PI;

/// Gauss–Legendre abscissae and weights for an interval. Newton iteration
/// is on Legendre polynomials, not on any model-dependent integrand.
pub fn gauss(n: usize, lo: f64, hi: f64) -> Vec<(f64, f64)> {
    (0..n)
        .map(|j| {
            let mut x = (PI * (j as f64 + 0.75) / (n as f64 + 0.5)).cos();
            let derivative = loop {
                let (mut prev, mut p) = (0.0, 1.0);
                for k in 1..=n {
                    (prev, p) = (
                        p,
                        ((2 * k - 1) as f64 * x * p - (k - 1) as f64 * prev) / k as f64,
                    );
                }
                let d = n as f64 * (prev - x * p) / (1.0 - x * x);
                let step = p / d;
                if step.abs() < 2e-15 {
                    break d;
                }
                x -= step;
            };
            (
                0.5 * (hi + lo + (hi - lo) * x),
                (hi - lo) / ((1.0 - x * x) * derivative * derivative),
            )
        })
        .collect()
}

/// Finite interval meshes plus a rationally mapped infinite tail.
/// The full loop is independent of the arbitrary interval boundaries.
pub fn half_line(n: usize, cuts: &[f64]) -> Vec<(f64, f64)> {
    let mut points = Vec::new();
    for w in cuts.windows(2) {
        points.extend(gauss(n, w[0], w[1]));
    }
    let end = *cuts.last().unwrap();
    points.extend(
        gauss(n, 0.0, 1.0)
            .into_iter()
            .map(|(t, w)| (end + t / (1.0 - t), w / (1.0 - t).powi(2))),
    );
    points
}
