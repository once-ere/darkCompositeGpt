//! Insert the spatial quartic amplitude response into mixed triangle screening.

use std::f64::consts::PI;

use sl2_temporal_gap_response::mixed_triangle::transverse_entries;
use sl2_temporal_gap_response::quadrature::{gauss, half_line};
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

type Spectrum = [(f64, [f64; 3])];

/// The temporal integral of a single propagator is 1/(2 sqrt(s+nu)).
/// This leaves a positive, Gaussian-damped spatial radial integral
/// for the two variances in the infinite-volume first-order coefficient.
fn site_variances(spectrum: &Spectrum, time: f64) -> [f64; 2] {
    let mut out = [0.0; 2];
    for (r, w) in half_line(48, &[0.0, 0.5, 1.0, 2.0, 4.0, 8.0]) {
        let weight = w * r * r * (-2.0 * time * r * r).exp() / (12.0 * PI.powi(2));
        for &(nu, v) in spectrum {
            for j in 0..2 {
                out[j] += weight * v[j] / (r * r + nu).sqrt();
            }
        }
    }
    out
}

fn screening(q: f64, time: f64, slope: f64, n: usize, full: bool, spectrum: &Spectrum) -> f64 {
    let inner = gauss(n, 0.0, 1.0);
    let angular = gauss(n, 0.0, PI);
    let radial = if full {
        half_line(n, &[0.0, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0])
    } else {
        gauss(2 * n, 0.0, 2.0)
    };
    let mut result = 0.0;
    for (k, wk) in radial {
        let vector: f64 = spectrum.iter().map(|(nu, w)| w[2] / (k * k + nu)).sum();
        for &(theta, wa) in &angular {
            let spatial = (k * theta.sin()).powi(2);
            let l2 = spatial + (q + k * theta.cos()).powi(2);
            let amp = spectrum.iter().map(|(nu, w)| w[0] / (l2 + nu)).sum::<f64>() / 3.0;
            let delta_abs = slope * amp * amp * (-2.0 * time * spatial).exp();
            let [t11, t14, t22] = transverse_entries(q, k, theta, REFERENCE.mass_squared, &inner);
            let tensor = (t11 * t11 + t14 * t14 + 2.0 * t22 * t22) / 3.0;
            let volume = wk * wa * k.powi(3) * theta.sin().powi(2) / (4.0 * PI.powi(3));
            result += volume * vector * delta_abs * tensor;
        }
    }
    result
}

fn main() {
    let tau = 0.25;
    let spectrum = REFERENCE.quadrature(192);
    let [a, b] = site_variances(&spectrum, tau);
    println!("Infinite-volume smoothed variances: amplitude={a:.12}, phase={b:.12}");
    let factor = 12.0 * a + 4.0 * b;
    for n in [24, 40, 56] {
        for q in [1.0, 2.0] {
            let ball = screening(q, tau, factor, n, false, &spectrum);
            let full = screening(q, tau, factor, n, true, &spectrum);
            assert!(full > ball && ball > 0.0);
            println!("q={q} order={n}: ball={ball:.12} full={full:.12}");
        }
    }
}
