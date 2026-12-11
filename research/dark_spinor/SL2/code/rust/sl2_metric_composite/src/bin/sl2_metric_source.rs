//! DS-G98b. Evaluate the logarithmically renormalized source functional
//! for a constant probe of the centered Gaussian amplitude squared.

use sl2_metric_composite::{counts_three, covariance};
use std::f64::consts::PI;

/// Real and imaginary parts of the log characteristic function with
/// both its linear and quadratic Taylor terms removed, for u=2t*c.
fn log_remainder(u: f64) -> (f64, f64) {
    let u2 = u * u;
    if u.abs() < 0.001 {
        // Avoid subtracting nearly equal numbers at large Fourier radii.
        (
            u2 * u2 * (1.0 / 8.0 - u2 / 12.0),
            u * u2 * (-1.0 / 6.0 + u2 / 10.0),
        )
    } else {
        ((u2 - u2.ln_1p()) / 4.0, (u.atan() - u) / 2.0)
    }
}

fn sums(radius: i32, source: f64) -> (f64, f64, f64) {
    let counts = counts_three(radius);
    let (mut square, mut re, mut im) = (0.0, 0.0, 0.0);
    for n in -radius..=radius {
        let max = (radius * radius - n * n) as usize;
        for (r, &count) in counts.iter().enumerate().take(max + 1) {
            let c = covariance(n * n + r as i32);
            let (real, imag) = log_remainder(2.0 * source * c);
            square += count as f64 * c * c;
            re += count as f64 * real;
            im += count as f64 * imag;
        }
    }
    (square, re, im)
}

fn main() {
    let source = 12.0;
    println!("N,contact_constant,local_real_log,imaginary_log,quadratic_removed_real_log");
    for n in [3, 6, 12, 24, 48, 96, 192] {
        let (square, re, im) = sums(n, source);
        let contact = square - f64::from(n).ln() / (8.0 * PI * PI);
        // Subtract only the asymptotic log divergence, leaving its
        // finite matching constant in the local-source result.
        let local = re - source * source * contact;
        assert!(re > 0.0 && im < 0.0);
        println!("{n},{contact:.12},{local:.12},{im:.12},{re:.12}");
    }
}
