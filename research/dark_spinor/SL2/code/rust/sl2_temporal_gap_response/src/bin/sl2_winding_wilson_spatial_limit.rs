//! Winding Wilson trace in a noncompact Cartan connection with spatial cutoffs.

use std::f64::consts::{PI, TAU};

/// The straight winding integral retains only two transverse indices.
/// Its equal-time oscillator variance is coth(omega/2)/(2 omega).
fn variance(ell: f64, cutoff: f64) -> f64 {
    let n = (cutoff / TAU).floor() as i32;
    let mut value = 0.0;
    for i in -n..=n {
        for j in -n..=n {
            let q2 = TAU.powi(2) * f64::from(i * i + j * j);
            if q2 <= cutoff * cutoff {
                let omega = (1.0 + q2).sqrt() * (1.0 + ell * ell * q2).powi(2);
                value += 0.5 / (omega * (0.5 * omega).tanh());
            }
        }
    }
    value
}

fn main() {
    let l: f64 = 8.0;
    let scaled_limit = (l.atan() + l / (1.0 + l * l)) / (8.0 * PI);
    println!("Smoothed limit for ell*cut=8: {scaled_limit:.12}");
    for ell in [0.05, 0.025, 0.0125] {
        println!(
            "ell={ell}: ell*variance={:.12}",
            ell * variance(ell, l / ell)
        );
    }
    for cutoff in [200.0, 400.0, 800.0] {
        println!(
            "zero smoothing, cut={cutoff}: variance/cut={:.12}",
            variance(0.0, cutoff) / cutoff
        );
    }
    println!("Unsmoothed limit: {:.12}", 1.0 / (4.0 * PI));
}
