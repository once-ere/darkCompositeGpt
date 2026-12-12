//! Exact finite-mode characteristic functions for the normalized Gaussian square.

use std::f64::consts::TAU;

use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

/// Obtain the four-dimensional lattice multiplicities by convolving
/// two copies of the counts of sums of two integer squares.
fn multiplicities(radius: i32) -> Vec<u64> {
    let limit = (radius * radius) as usize;
    let mut pairs = vec![0_u64; limit + 1];
    for a in -radius..=radius {
        for b in -radius..=radius {
            let n = (a * a + b * b) as usize;
            if n <= limit {
                pairs[n] += 1;
            }
        }
    }
    (0..=limit)
        .map(|n| (0..=n).map(|k| pairs[k] * pairs[n - k]).sum())
        .collect()
}

fn main() {
    let components = 3.0;
    // Side 2π gives integer momenta and sqrt(volume)=(2π)^2.
    // One real degree of freedom is counted per integer lattice point,
    // since opposite nonzero momenta form a sine/cosine pair.
    let volume_sqrt = TAU * TAU;
    let nodes = REFERENCE.quadrature(160);
    let covariance = |s: f64| -> f64 {
        nodes
            .iter()
            .filter(|(_, w)| w[0] > 0.0)
            .map(|(nu, w)| w[0] / (s + nu))
            .sum::<f64>()
            / components
    };
    for radius in [4_i32, 8, 16, 32, 64] {
        let modes = multiplicities(radius);
        let weights: Vec<f64> = (0..modes.len())
            .map(|n| covariance(n as f64) / volume_sqrt)
            .collect();
        let square_variance: f64 = 2.0
            * weights
                .iter()
                .zip(&modes)
                .map(|(w, g)| *g as f64 * w * w)
                .sum::<f64>();
        let standard_dev = square_variance.sqrt();
        let mut log_re = 0.0;
        let mut log_im = 0.0;
        let mut third = 0.0;
        // The exact single-mode log characteristic function at t=1 is
        // -i u - (1/2) log(1-2 i u) for u=weight/stddev.
        for (w, g) in weights.iter().zip(&modes) {
            let u = w / standard_dev;
            log_re -= *g as f64 * (4.0 * u * u).ln_1p() / 4.0;
            log_im += *g as f64 * ((2.0 * u).atan() / 2.0 - u);
            third += 8.0 * *g as f64 * u.powi(3);
        }
        let u0 = weights[0] / standard_dev;
        let v2 = covariance(0.0);
        // Difference between log joint characteristic function and the
        // sum for the square and the original linear zero mode.
        let joint_real_difference = 0.5 * v2 * (1.0 - 1.0 / (1.0 + 4.0 * u0 * u0));
        let joint_imag_difference = -v2 * u0 / (1.0 + 4.0 * u0 * u0);
        assert!(log_re > -0.5 && log_im < 0.0);
        println!(
            "L={radius}: variance={square_variance:.12}, standardized third={third:.12}, log phi=({log_re:.12},{log_im:.12}), joint difference=({joint_real_difference:.12},{joint_imag_difference:.12})"
        );
    }
}
