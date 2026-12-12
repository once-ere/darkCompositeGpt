//! Quantify compact raw-geometry probabilities for the damped product reference.

use sl2_temporal_gap_response::quadrature::{gauss, half_line};

/// The positive lapse with s³ density is the length of a four-dimensional
/// Gaussian. Twelve other entries give total squared norm chi-square 16.
/// Evaluate the chi-square lower tail without subtracting nearly equal sums.
fn coframe_probability(delta: f64, radius: f64) -> f64 {
    let x = 0.5 * delta * radius * radius;
    let integral: f64 = gauss(32, 0.0, 1.0)
        .into_iter()
        .map(|(u, w)| w * u.powi(7) * (-x * u).exp())
        .sum();
    x.powi(8) * integral / 5040.0
}

/// The SL(2,C) radial Haar density is proportional to sinh² r.
/// Work in y=eps cosh r for the normalization and remove its square-root
/// endpoint by y=eps+w². This returns eps² times the radial normalizer.
fn scaled_haar_normalizer(eps: f64) -> f64 {
    half_line(36, &[0.0, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0])
        .into_iter()
        .map(|(r, w)| {
            let r2 = r * r;
            2.0 * w * r2 * (r2 + 2.0 * eps).sqrt() * (-(r2 + eps)).exp()
        })
        .sum()
}

fn link_probability(eps: f64, radius: f64) -> f64 {
    let numerator: f64 = gauss(40, 0.0, radius)
        .into_iter()
        .map(|(r, w)| w * r.sinh().powi(2) * (-eps * r.cosh()).exp())
        .sum();
    eps * eps * numerator / scaled_haar_normalizer(eps)
}

fn main() {
    let radius = 1.0_f64;
    let constant = (0.5_f64).powi(8) / 40320.0 * ((2.0 * radius).sinh() / 4.0 - radius / 2.0);
    println!("Leading coefficient of joint compact probability divided by delta^8 eps^2 = {constant:.12e}");
    for cutoff in [0.25_f64, 0.125, 0.0625, 0.03125, 0.001] {
        let coframe = coframe_probability(cutoff, radius);
        let link = link_probability(cutoff, radius);
        let coefficient = coframe * link / cutoff.powi(10);
        assert!(coframe > 0.0 && link > 0.0);
        println!("delta=epsilon={cutoff}: Pcoframe={coframe:.12e}, Plink={link:.12e}, joint coefficient={coefficient:.12e}");
    }
}
