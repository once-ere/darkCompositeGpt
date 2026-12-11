//! DS-G98c. Reflection test for a smooth Euclidean conformal-amplitude
//! measure, plus a zero-spatial-mode example of its volume reweighting.

use std::f64::consts::PI;

const PERIOD: f64 = 64.0;
const POWER: usize = 6;

/// Coefficients of P_s in the nonperiodic time covariance
/// mu^(1-2s) exp(-mu |t|) P_s(mu |t|). Differentiate in mu squared
/// to increase the inverse-propagator power by one.
fn polynomial(power: usize) -> Vec<f64> {
    let mut p = vec![0.5];
    for s in 1..power {
        let mut next = vec![0.0; p.len() + 1];
        for (j, &coefficient) in p.iter().enumerate() {
            next[j] += ((2 * s - 1 - j) as f64) * coefficient / (2 * s) as f64;
            next[j + 1] += coefficient / (2 * s) as f64;
        }
        p = next;
    }
    p
}

fn time_covariance(t: f64, p: &[f64]) -> f64 {
    (-3..=3)
        .map(|j| {
            // Sum the infinite-line kernel over periodic images. At the
            // probed times the omitted images are exponentially small.
            let time = (t + f64::from(j) * PERIOD).abs();
            p.iter().rev().fold(0.0, |sum, &c| sum * time + c) * (-time).exp()
        })
        .sum()
}

fn frequency_covariance(t: f64) -> f64 {
    (1.0 + 2.0
        * (1..=4096)
            .map(|n| {
                let omega = 2.0 * PI * f64::from(n) / PERIOD;
                (omega * t).cos() / (1.0 + omega * omega).powi(POWER as i32)
            })
            .sum::<f64>())
        / PERIOD
}

/// Condition on a zero nonconstant profile. The remaining spatial and
/// temporal constant mode u has Gaussian variance 1/PERIOD and receives
/// an exponential-volume weight. This is a conditional illustration.
fn conditional_mode(lambda: f64) -> (f64, f64) {
    let n = 16_384;
    let dx = 16.0 / f64::from(n);
    let (mut mass, mut moment) = (0.0, 0.0);
    for j in 0..n {
        let z = -8.0 + (f64::from(j) + 0.5) * dx;
        let u = z / PERIOD.sqrt();
        let w = (-z * z / 2.0 - lambda * PERIOD * (4.0 * u).exp()).exp();
        mass += dx * w;
        moment += dx * w * u;
    }
    (mass / (2.0 * PI).sqrt(), moment / mass)
}

fn main() {
    let p = polynomial(POWER);
    let values = [1.0, 2.0, 3.0].map(|t| time_covariance(t, &p));
    for (time, c) in [1.0, 2.0, 3.0].into_iter().zip(values) {
        assert!((c - frequency_covariance(time)).abs() < 1e-13);
    }
    let [a, b, c] = values;
    let reflection = c - b * b / a;
    assert!(reflection < -1e-5);
    println!("time covariances at 1,2,3: {values:.12?}, reflection norm: {reflection:.12}");
    for l in [0.0, 0.001, 0.01] {
        let (z, mean) = conditional_mode(l);
        println!("conditional coupling {l}, normalizer {z:.12}, mean amplitude {mean:.12}");
    }
    println!("second_time,reflected_correlation_ratio");
    for i in 0..=30 {
        let t = 0.5 + 0.1 * f64::from(i);
        let ratio = time_covariance(0.5 + t, &p).powi(2) / (a * time_covariance(2.0 * t, &p));
        println!("{t:.8},{ratio:.12}");
    }
}
