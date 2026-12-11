//! DS-G97z. Fourier cutoff tests of the centered square of a free real
//! Euclidean conformal amplitude on the four-dimensional unit torus.

use std::f64::consts::PI;

/// Count lattice triples whose squared radius equals the array index.
/// Only radii within the eventual spherical cutoff are retained.
fn counts_three(radius: i32) -> Vec<u64> {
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
fn covariance(square: i32) -> f64 {
    1.0 / (4.0 * PI * PI * f64::from(1 + square))
}

/// Compute the Wick-square Fourier covariance with the two sharp cutoffs
/// and its finite relative representation as a sum of squared differences.
fn convolution(radius: i32, shift: i32, counts: &[u64]) -> (f64, f64, f64) {
    let max = radius * radius;
    let (mut sum, mut square_difference, mut finite_square) = (0.0, 0.0, 0.0);
    for n in -radius..=radius {
        let top = max - n * n;
        for (s, &multiplicity) in counts.iter().take(top as usize + 1).enumerate() {
            let s = s as i32;
            let left = covariance(n * n + s);
            let shifted = (n + shift) * (n + shift) + s;
            let right = covariance(shifted);
            let weight = multiplicity as f64;
            if shifted <= max {
                sum += 2.0 * weight * left * right;
                finite_square -= weight * (left - right).powi(2);
            } else {
                // The mode where only the shifted argument is retained
                // has an equally weighted reflected partner here.
                finite_square -= 2.0 * weight * left.powi(2);
            }
            square_difference -= weight * (left - right).powi(2);
        }
    }
    (sum, square_difference, finite_square)
}

fn main() {
    let log_coefficient = 1.0 / (4.0 * PI * PI);
    println!("analytic logarithmic coefficient: {log_coefficient:.12}");
    println!("N,variance,log_reference,relative_1,relative_2,negative_square_1,negative_square_2");
    let mut first = None;
    let mut previous = 0.0;
    for n in [4, 8, 16, 32, 64, 128, 192] {
        let counts = counts_three(n);
        let (zero, _, _) = convolution(n, 0, &counts);
        let (one, neg1, finite1) = convolution(n, 1, &counts);
        let (two, neg2, finite2) = convolution(n, 2, &counts);
        assert!(zero > previous && two < one && one < zero);
        assert!((finite1 - (one - zero)).abs() < 2e-12 && (finite2 - (two - zero)).abs() < 2e-12);
        let (reference_n, reference_v) = *first.get_or_insert((n, zero));
        let log_reference =
            reference_v + log_coefficient * (f64::from(n) / f64::from(reference_n)).ln();
        if n == 128 {
            assert!(((zero - previous) / 2.0_f64.ln() - log_coefficient).abs() < 3e-4);
            assert!((one - zero - neg1).abs() < 3e-4);
        }
        println!(
            "{n},{zero:.12},{log_reference:.12},{:.12},{:.12},{neg1:.12},{neg2:.12}",
            one - zero,
            two - zero
        );
        previous = zero;
    }
}
