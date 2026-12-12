//! DS-G98e. Local Gaussian variance as the spatial smoothing coefficient
//! tends to zero. Sum all time frequencies through the oscillator kernel.

use std::f64::consts::PI;

const PERIOD: f64 = 8.0;

/// Count spatial modes in the sphere of radius 4N by reflections of a
/// nonnegative octant. Equal squared radii share one oscillator.
fn mode_counts(radius: i32) -> Vec<u64> {
    let radius2 = radius * radius;
    let mut counts = vec![0; (radius2 + 1) as usize];
    for x in 0..=radius {
        for y in 0..=radius {
            for z in 0..=radius {
                let squared_norm = x * x + y * y + z * z;
                if squared_norm <= radius2 {
                    let opposite = u32::from(x != 0) + u32::from(y != 0) + u32::from(z != 0);
                    counts[squared_norm as usize] += 1 << opposite;
                }
            }
        }
    }
    counts
}

fn variance(n: i32) -> f64 {
    let strength = f64::from(n).powi(-22);
    mode_counts(4 * n)
        .into_iter()
        .enumerate()
        .map(|(r2, count)| {
            let r2 = r2 as f64;
            let omega = (1.0 + r2 + strength * r2.powi(12)).sqrt();
            count as f64 / (2.0 * omega * (PERIOD * omega / 2.0).tanh())
        })
        .sum::<f64>()
        / (2.0 * PI).powi(3)
}

/// Midpoint integration in x=t/(1-t) for the variance coefficient.
/// The radial integral converges at both endpoints.
fn limit() -> f64 {
    let steps = 1_000_000;
    (0..steps)
        .map(|i| {
            let t = (f64::from(i) + 0.5) / f64::from(steps);
            let x = t / (1.0 - t);
            x / ((1.0 + x.powi(22)).sqrt() * (1.0 - t).powi(2))
        })
        .sum::<f64>()
        / (4.0 * PI * PI * f64::from(steps))
}

fn main() {
    let c = limit();
    assert!(c > 0.01 && c < 0.03);
    println!("smoothing_scale,variance,scaled_variance,limit");
    for n in [2, 4, 8, 16, 32, 64] {
        let v = variance(n);
        println!("{n},{v:.12},{:.12},{c:.12}", v / f64::from(n).powi(2));
    }
}
