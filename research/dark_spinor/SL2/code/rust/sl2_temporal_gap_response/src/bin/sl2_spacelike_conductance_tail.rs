//! Product tail of a conditioned spacelike diagonal Dirichlet coefficient.

use std::f64::consts::PI;

use sl2_temporal_gap_response::quadrature::{gauss, half_line};

/// Conditional survival of the area divided by the perpendicular
/// Gaussian length. The first column squared length has gamma shape
/// two and scale two. Its Laplace transform produces 1-(1+b)^-2.
fn inverse_euclidean_survival(scale: f64, chi3_rule: &[(f64, f64)]) -> f64 {
    chi3_rule
        .iter()
        .map(|&(r, w)| {
            let b = (r * scale).powi(2);
            let inverse = 1.0 / (1.0 + b);
            w * b * inverse * (1.0 + inverse)
        })
        .sum()
}

fn survival(threshold: f64, p: f64) -> f64 {
    let unit = gauss(44, 0.0, 1.0);
    let chi3: Vec<_> = half_line(40, &[0.0, 0.5, 1.0, 2.0, 4.0, 8.0])
        .into_iter()
        .map(|(r, w)| {
            // Density of the length of a three-dimensional standard Gaussian.
            (r, w * (2.0 / PI).sqrt() * r * r * (-r * r / 2.0).exp())
        })
        .collect();
    // lambda=exp(-z²) expands the boundary layer at lambda=0.
    // The omitted maximum interval in lambda is at most
    // threshold^-2 exp(-36), and the conditional density is bounded.
    let z_end = (2.0 * threshold.ln() + 36.0).sqrt();
    let mut value = 0.0;
    for (z, wz) in gauss(100, 0.0, z_end) {
        let lambda = (-z * z).exp();
        let root = lambda.sqrt();
        let density = (2.0 * z * lambda) / (PI * p) * ((1.0 - lambda) / (1.0 + lambda)).sqrt();
        for &(v, wv) in &unit {
            // The direction cosine v is uniform in [0,1] after
            // taking its absolute value. The relevant projection is v².
            let t = v * v;
            let angular = (1.0 - t) * root + t / root;
            value += wz * wv * density * inverse_euclidean_survival(angular / threshold, &chi3);
        }
    }
    value
}

fn main() {
    let p = 0.5 - 1.0 / PI;
    let euclidean = 6.0;
    let angular = 1.0 / (5.0 * PI * p);
    let coefficient = 2.0 * euclidean * angular;
    println!("Product-tail coefficient (x²/log x) = {coefficient:.12}");
    println!(
        "Variance with normalization sqrt(M) log(M) = {:.12}",
        coefficient / 4.0
    );
    for x in [10.0_f64, 100.0, 1000.0, 10000.0] {
        let tail = survival(x, p);
        println!(
            "x={x:.0}: survival={tail:.12e}, scaled={:.12}",
            x * x * tail / x.ln()
        );
    }
}
