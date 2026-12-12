//! Continuum amplitude-square covariance after one-leg heat smoothing.

use std::f64::consts::PI;

use sl2_temporal_gap_response::filtered_composite::weight;
use sl2_temporal_gap_response::quadrature::gauss;
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

/// The radial coordinate k = m sinh(z) resolves the soft region and
/// logarithmic hard tail. The r term is the squared norm of Q-P with Q
/// pointing along the fourth coordinate. The angular measure is the
/// four-dimensional measure after integrating the other directions.
fn variance(q: f64, time: f64, order: usize) -> f64 {
    let m = REFERENCE.mass_squared.sqrt();
    let spectral = REFERENCE.quadrature(192);
    let covariance = |s: f64| -> f64 { spectral.iter().map(|(nu, w)| w[0] / (s + nu)).sum() };
    let mut sum = 0.0;
    let angular = gauss(order, 0.0, PI);
    // The limit from this point to infinity is evaluated by the rational
    // map on [0,1]. All integrals cover the complete radial half-line.
    let end = ((q + 8.0 / time.sqrt()) / m).asinh();
    let mut radial = gauss(2 * order, 0.0, end);
    radial.extend(
        gauss(order, 0.0, 1.0)
            .into_iter()
            .map(|(u, w)| (end + u / (1.0 - u), w / (1.0 - u).powi(2))),
    );
    for (z, wz) in radial {
        // At z>350 the Gaussian upper bound is beyond machine precision
        // for every time used in this replay. Avoid overflow in sinh.
        if z > 350.0 {
            continue;
        }
        let k = m * z.sinh();
        let s = k * k;
        let d = covariance(s);
        for &(theta, wt) in &angular {
            let r = (q - k * theta.cos()).powi(2) + (k * theta.sin()).powi(2);
            let w = weight(time, s, r);
            if w == 0.0 {
                continue;
            }
            sum += wz
                * wt
                * m
                * z.cosh()
                * k.powi(3)
                * theta.sin().powi(2)
                * w
                * w
                * d
                * covariance(r);
        }
    }
    // Wick cross-pairings contribute 2, each covariance contributes 1/3,
    // and the polar angular measure contributes 1/(4 π³).
    sum / (18.0 * PI.powi(3))
}

fn main() {
    // The multiplier of every term with a constant input is exactly one.
    // This ensures that the amplitude derivative at the radial reference
    // survives the filtering at every lattice or continuum momentum.
    for s in [0.0, 1.0, 120.0] {
        assert_eq!(weight(0.25, 0.0, s), 1.0);
        assert_eq!(weight(0.25, s, 0.0), 1.0);
    }
    println!("Constant-input Fourier multiplier: exactly one in both input slots.");
    let tprobe = 0.25;
    for q in [0.0, 1.0, 4.0] {
        let a = variance(q, tprobe, 36);
        let b = variance(q, tprobe, 56);
        assert!((a - b).abs() < 3e-8);
        println!("t={tprobe} q={q}: V={b:.12}");
    }
    let total: f64 = REFERENCE.quadrature(160).iter().map(|(_, a)| a[0]).sum();
    let coefficient = total * total / (72.0 * PI.powi(2));
    println!("Coefficient of log(1/(m²t)) = {coefficient:.12}");
    println!("time,zero_transfer_variance");
    for j in 0..=12 {
        let t = 10.0_f64.powf(-0.5 * f64::from(j));
        println!("{t:.12e},{:.12}", variance(0.0, t, 40));
    }
}
