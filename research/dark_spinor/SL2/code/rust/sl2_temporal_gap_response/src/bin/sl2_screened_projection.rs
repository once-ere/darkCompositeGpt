//! DS-B99g and DS-B99i. Close an explicitly separable pairing interaction using the
//! matched absolute polarization and a Gaussian transverse auxiliary field.

use sl2_temporal_gap_response::{
    matched_response::{integral, ward, BASE_GAP},
    parabolic_response::{response, KF, MASS},
    quadrature::{gauss, half_line},
};
use std::f64::consts::PI;

const G2: f64 = 0.16;
const KAPPA2: f64 = 0.09;
const MU2: f64 = 0.09;
const Q_SCALE: f64 = 0.45;
const TRANSVERSE_SCALE: f64 = 0.45;
const ETA_SCALE: f64 = 0.15;
const XI_MAX: f64 = 0.1;
const LAMBDA: f64 = 6.0;

#[derive(Clone, Copy)]
struct Transfer {
    chi: f64,
    kt: f64,
    density: f64,
    transverse: f64,
    vertex_multiplier: f64,
    ward_defect: f64,
}

/// Eliminate the auxiliary field B at fixed transverse gauge field A.
/// A+B responds to an external A as z A. Its covariance is the sum
/// of its conditional variance and the variance of this conditional mean.
fn transfer(eta: f64, q: f64, d: f64, inner: usize, alpha: f64) -> Transfer {
    let [chi0, _, kt0] = response(BASE_GAP, eta, q, 2 * inner);
    let (delta, _) = integral(eta, q, inner, d);
    let (chi, kt) = (chi0 + delta[0], kt0 + delta[3]);
    // H is the multiplier of a gauge-covariant transverse probe.
    // It multiplies both fermion insertions into the Gaussian form.
    let h = 1.0 + alpha * q * q / (TRANSVERSE_SCALE * TRANSVERSE_SCALE + q * q);
    let k = G2 * kt * h * h;
    let f = 0.7 / (1.0 + (eta / 0.15).powi(2));
    let z_inv = 1.0 + f * k;
    let z = z_inv.recip();
    let gauge_inverse = q * q + eta * eta + MU2 + z * k;
    let density_inverse = q * q + KAPPA2 + G2 * chi;
    assert!(z_inv > 0.0 && gauge_inverse > 0.0 && density_inverse > 0.0);
    Transfer {
        chi,
        kt,
        density: density_inverse.recip(),
        transverse: h * h * (f * z + z * z / gauge_inverse),
        vertex_multiplier: h * z,
        ward_defect: ward(delta, eta, q),
    }
}

/// The rank-one gap projection in a finite parabolic energy shell.
/// The panels resolve the gap scale and Gaussian decay separately.
/// A rational map covers the infinite tail and evenness doubles it.
fn pair_integral(d: f64) -> f64 {
    let mut total = 0.0;
    let energy = gauss(40, -XI_MAX, XI_MAX);
    let frequency = half_line(32, &[0.0, 0.03, 0.1, 0.35, 1.1, 3.0]);
    for (xi, wx) in energy {
        let p2 = KF * KF + 2.0 * MASS * xi;
        let dos = MASS * p2.sqrt() / (2.0 * PI.powi(2));
        for &(nu, wn) in &frequency {
            let b = (-p2 - nu * nu).exp();
            let gap = BASE_GAP + d * b;
            total += wx * wn * dos / PI * b * gap / (nu * nu + xi * xi + gap * gap);
        }
    }
    total
}

/// Frequency and momentum maps cover the full positive half-lines.
/// The Gaussian transfer weight defines the model projection. The
/// omitted floating-point terms have weights rounded to zero.
fn projected_exchange(d: f64, outer: usize, inner: usize, alpha: f64) -> (f64, f64) {
    let mesh = gauss(outer, 0.0, 1.0);
    let mut total = 0.0;
    let mut norm = 0.0;
    let mut defect: f64 = 0.0;
    for &(u, wu) in &mesh {
        let y = u / (1.0 - u);
        for &(t, wt) in &mesh {
            let x = t / (1.0 - t);
            let weight = wt * wu * x * x * (-x * x - y * y).exp() / ((1.0 - t) * (1.0 - u)).powi(2);
            if weight == 0.0 {
                // Suppress quadrature nodes with underflowed
                // weights to avoid evaluating a shifted loop there.
                continue;
            }
            let r = transfer(ETA_SCALE * y, Q_SCALE * x, d, inner, alpha);
            total += weight * (r.density + 0.5 * r.transverse);
            norm += weight;
            defect = defect.max(r.ward_defect);
        }
    }
    (total / norm, defect)
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let outer: usize = args.get(1).expect("transfer order").parse().unwrap();
    let inner: usize = args.get(2).expect("loop order").parse().unwrap();
    let alpha: f64 = args
        .get(3)
        .map_or(0.0, |x| x.parse().expect("transverse strength"));
    assert!((0.0..=0.1).contains(&alpha));
    let (exchange0, _) = projected_exchange(0.0, outer, inner, alpha);
    let mut d = LAMBDA * exchange0 * pair_integral(0.0);
    println!("outer,inner,iteration,amplitude,exchange,pair_integral,residual,max_ward_defect");
    for iteration in 0..8 {
        let (exchange, defect) = projected_exchange(d, outer, inner, alpha);
        let pair = pair_integral(d);
        let next = LAMBDA * exchange * pair;
        println!("{outer},{inner},{iteration},{d:.12e},{exchange:.12e},{pair:.12e},{:.12e},{defect:.12e}", next - d);
        if (next - d).abs() < 2e-10 {
            break;
        }
        d = next;
        assert!(iteration < 7, "fixed-point iteration failed");
    }
    println!("frequency,momentum,chi,kt,density_exchange,transverse_exchange,vertex_multiplier");
    for (eta, q) in [
        (0.0, 0.0),
        (0.0, 0.25),
        (0.08, 0.45),
        (0.3, 0.75),
        (1.0, 1.5),
        (1.0, 5.0),
    ] {
        let r = transfer(eta, q, d, 2 * inner, alpha);
        println!(
            "{eta},{q},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e}",
            r.chi, r.kt, r.density, r.transverse, r.vertex_multiplier
        );
    }
}
