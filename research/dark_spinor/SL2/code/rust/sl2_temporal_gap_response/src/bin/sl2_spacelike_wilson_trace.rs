//! Gauge-invariant four-link trace diagnostics in the scaled Haar reference.

use sl2_temporal_gap_response::quadrature::half_line;

/// Probability that 16 E1 E2 E3 E4 exceeds z, with each E exponential.
/// Integrate the fourth variable analytically and the remaining three
/// on the positive octant. The transformed panels resolve small factors.
fn survival(z: f64, n: usize) -> f64 {
    let rule: Vec<_> = half_line(n, &[0.0, 0.0625, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0])
        .into_iter()
        .map(|(r, w)| (r, w * (-r).exp()))
        .collect();
    let mut value = 0.0;
    for &(x, wx) in &rule {
        for &(y, wy) in &rule {
            for &(u, wu) in &rule {
                value += wx * wy * wu * (-z / (16.0 * x * y * u)).exp();
            }
        }
    }
    value
}

/// For finite damping the independent link trace moment follows from
/// the Haar second-moment contraction, and is (E[y])^4 for the plaquette.
fn radial_mean(eps: f64) -> f64 {
    let mut weight = 0.0;
    let mut moment = 0.0;
    for (u, w) in half_line(48, &[0.0, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0]) {
        let y = eps + u * u;
        let measure = 2.0 * u * u * (2.0 * eps + u * u).sqrt() * (-y).exp() * w;
        weight += measure;
        moment += measure * y;
    }
    moment / weight
}

fn main() {
    println!("Limiting mean and second moment of squared scaled plaquette trace: 16, 4096");
    for z in [1.0, 16.0, 100.0] {
        let fine = survival(z, 34);
        let coarse = survival(z, 24);
        assert!((fine - coarse).abs() < 1e-8);
        println!("z={z}: survival={fine:.12}");
    }
    for eps in [0.1, 0.01, 0.001] {
        println!(
            "eps={eps}: independent Haar scaled squared-trace mean={:.12}",
            radial_mean(eps).powi(4)
        );
    }
}
