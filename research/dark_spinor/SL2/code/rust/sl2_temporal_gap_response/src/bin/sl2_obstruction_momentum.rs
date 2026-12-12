//! Independent momentum-space reconstruction of the sharp-cutoff square variance.

use std::f64::consts::PI;

use sl2_temporal_gap_response::quadrature::gauss;
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

const COMPONENTS: f64 = 3.0;

/// Return 2 I_L(Q)/N² for the prescribed amplitude covariance.
/// A sharp cutoff on each factor restricts the angle between p and Q.
/// The angular weight is integrated over the exact allowed cap.
fn variance_density(q: f64, cutoff: f64, spectral: &[(f64, [f64; 3])], n: usize) -> f64 {
    if q >= 2.0 * cutoff {
        return 0.0;
    }
    let covariance = |s: f64| spectral.iter().map(|(nu, w)| w[0] / (s + nu)).sum::<f64>();
    let inner_end = (cutoff - q).max(0.0);
    let inner_start = (q - cutoff).max(0.0);
    let boundary = inner_end.max(inner_start);
    let mut radial = Vec::new();
    // k=m sinh z resolves the infrared mass scale at large cutoff.
    let m = REFERENCE.mass_squared.sqrt();
    if inner_end > 0.0 {
        radial.extend(gauss(2 * n, 0.0, (inner_end / m).asinh()));
    }
    if boundary < cutoff {
        radial.extend(gauss(n, (boundary / m).asinh(), (cutoff / m).asinh()));
    }
    let unit_angles = gauss(n, 0.0, 1.0);
    let mut result = 0.0;
    for (z, w) in radial {
        let k = m * z.sinh();
        let k2 = k * k;
        let jac = m * z.cosh();
        let max_angle = if q == 0.0 || k <= inner_end {
            PI
        } else {
            ((k2 + q * q - cutoff * cutoff) / (2.0 * q * k))
                .clamp(-1.0, 1.0)
                .acos()
        };
        let angular: f64 = unit_angles
            .iter()
            .map(|&(u, w)| {
                let theta = max_angle * u;
                let r2 = (q - k * theta.cos()).powi(2) + (k * theta.sin()).powi(2);
                w * theta.sin().powi(2) * covariance(r2)
            })
            .sum();
        result += w * jac * k.powi(3) * covariance(k2) * max_angle * angular;
    }
    result / (2.0 * PI.powi(3) * COMPONENTS.powi(2))
}

fn main() {
    let spectrum = REFERENCE.quadrature(160);
    let total: f64 = spectrum.iter().map(|(_, weights)| weights[0]).sum();
    println!(
        "Sharp-cutoff variance coefficient at unit squared test norm = {:.12}",
        total.powi(2) / (4.0 * PI.powi(2) * COMPONENTS.powi(2))
    );
    for cutoff in [8.0_f64, 32.0, 128.0, 512.0] {
        for q in [0.0, 1.0, 4.0] {
            let value = variance_density(q, cutoff, &spectrum, 48);
            assert!(value > 0.0);
            println!("L={cutoff:.0}, |Q|={q:.0}, variance density={value:.12}");
        }
        assert_eq!(variance_density(2.0 * cutoff, cutoff, &spectrum, 20), 0.0);
    }
    // Fourier radial probability for f(x)=exp(-|x|²/2)/π is 2 q³ e^-q².
    // Include its actual cutoff support rather than substituting Q=0.
    let cutoff = 8.0;
    let variance: f64 = [0.0, 2.0, 4.0, 8.0, 16.0]
        .windows(2)
        .flat_map(|b| gauss(32, b[0], b[1]))
        .map(|(q, w)| {
            w * 2.0 * q.powi(3) * (-q * q).exp() * variance_density(q, cutoff, &spectrum, 64)
        })
        .sum();
    println!("L=8, unit normalized Gaussian test variance={variance:.12}");
    // Exact fourth moment of a centered normal square, from the even
    // moments 1, 1, 3, 15, 105. This enters the non-tightness bound.
    let variance_one: f64 = 3.0 - 2.0 + 1.0;
    let fourth = 105.0 - 60.0 + 18.0 - 4.0 + 1.0;
    assert_eq!(fourth / variance_one.powi(2), 15.0);
    println!("Centered normal-square fourth moment divided by variance² = 15");
}
