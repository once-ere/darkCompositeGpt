//! Shared Fourier mode counting and covariance for the unit-torus examples.

use std::f64::consts::PI;

/// Count lattice triples whose squared radius equals the array index.
/// Only radii within the eventual spherical cutoff are retained.
pub fn counts_three(radius: i32) -> Vec<u64> {
    let max = (radius * radius) as usize;
    let mut counts = vec![0u64; max + 1];
    counts[0] = 1;
    for _ in 0..3 {
        let mut next = vec![0; max + 1];
        for n in -radius..=radius {
            let square = (n * n) as usize;
            for (r, &count) in counts.iter().enumerate().take(max + 1 - square) {
                next[r + square] += count;
            }
        }
        counts = next;
    }
    counts
}

/// The example uses mass 2*pi; squared Fourier frequencies then give
/// the simple denominator 4*pi^2*(1+|k|^2).
pub fn covariance(square: i32) -> f64 {
    1.0 / (4.0 * PI * PI * f64::from(1 + square))
}
