//! DS-B99j. A four-link scalar hopping replay for the matter
//! determinant after the radial coframe transform.

use std::f64::consts::PI;

/// Independent positive-half-line quadrature. Substitute w=t^2
/// so fractional powers in the radial moments are smooth at zero.
fn moment(power: f64) -> f64 {
    let n = 32_768;
    let dt = 4.0 / f64::from(n);
    (0..n)
        .map(|i| {
            let t = (f64::from(i) + 0.5) * dt;
            let w = t * t;
            2.0 * t * w.powf(power) * (-w * w / 2.0).exp() * dt
        })
        .sum()
}

/// Cofactor of a momentum mode integrated against the radial test.
/// For the four momenta the other three eigenvalues multiply to
/// a cubic, so all coefficients are finite Gaussian moments.
fn cofactor(mode: usize, theta: f64, moments: [f64; 4]) -> [f64; 2] {
    let mut b = [0.; 3];
    let mut j = 0;
    for k in 0..4 {
        if k != mode {
            b[j] = 2.0 * (PI * (k as f64) / 2.0 + theta / 4.0).sin();
            j += 1;
        }
    }
    let [m3, m2, m25, m15] = moments;
    let pair = b[0] * b[1] + b[0] * b[2] + b[1] * b[2];
    [
        m3 - m2 * pair,
        m25 * b.iter().sum::<f64>() - m15 * b.iter().product::<f64>(),
    ]
}

/// Normalizing partition, with the common lapse moment removed.
/// Keeping that moment is necessary for the cofactor-to-partition ratio.
fn partition(theta: f64, m2: f64, m3: f64, m4: f64) -> f64 {
    m4 + 4.0 * m3 + 2.0 * m2 * (1.0 - theta.cos())
}

fn main() {
    let [m3, m2, m25, m15, m4, m6, m7] = [3., 2., 2.5, 1.5, 4., 6., 7.].map(moment);
    let moms = [m3, m2, m25, m15];
    let z0 = partition(0.0, m2, m3, m4);
    let k0 = 2.0 * m2 / z0;
    assert!((z0 - (3.0 * (PI / 2.0).sqrt() + 8.0)).abs() < 1e-11);
    println!("holonomy curvature at zero: {k0:.12}");
    println!("mode,propagator_real,propagator_imaginary");
    for k in 0..4 {
        let [a, b] = cofactor(k, 0., moms);
        println!("{k},{:.12},{:.12}", m6 * a / (m7 * z0), m6 * b / (m7 * z0));
    }
    println!("phase,normalized_partition,log_partition_curvature");
    for i in 0..=50 {
        let phase = PI * f64::from(i) / 50.0;
        let z = partition(phase, m2, m3, m4);
        let first = 2.0 * m2 * phase.sin();
        let second = 2.0 * m2 * phase.cos();
        println!(
            "{phase:.10},{:.12},{:.12}",
            z / z0,
            second / z - (first / z).powi(2)
        );
    }
}
