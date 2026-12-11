//! DS-B99g. Close an explicitly separable pairing interaction using the
//! matched absolute polarization and a Gaussian transverse auxiliary field.

use sl2_temporal_gap_response::{
    matched_response::{integral, ward, BASE_GAP},
    parabolic_response::{response, KF, MASS},
    quadrature::gauss,
};
use std::f64::consts::PI;

const G2: f64 = 0.16;
const KAPPA2: f64 = 0.09;
const MU2: f64 = 0.09;
const Q_SCALE: f64 = 0.45;
const ETA_SCALE: f64 = 0.15;
const XI_MAX: f64 = 0.1;
const LAMBDA: f64 = 6.0;

#[derive(Clone, Copy)]
struct Transfer {
    chi: f64,
    kt: f64,
    density: f64,
    transverse: f64,
    z: f64,
    ward_defect: f64,
}

/// Eliminate the auxiliary field B at fixed transverse gauge field A.
/// A+B responds to an external A as z A. Its covariance is the sum
/// of its conditional variance and the variance of this conditional mean.
fn transfer(eta: f64, q: f64, d: f64, inner: usize) -> Transfer {
    let [chi0, _, kt0] = response(BASE_GAP, eta, q, 2 * inner);
    let (delta, _) = integral(eta, q, inner, d);
    let (chi, kt) = (chi0 + delta[0], kt0 + delta[3]);
    let f = 0.7 / (1.0 + (eta / 0.15).powi(2));
    let z_inv = 1.0 + G2 * f * kt;
    let z = z_inv.recip();
    let gauge_inverse = q * q + eta * eta + MU2 + G2 * z * kt;
    let density_inverse = q * q + KAPPA2 + G2 * chi;
    assert!(z_inv > 0.0 && gauge_inverse > 0.0 && density_inverse > 0.0);
    Transfer {
        chi,
        kt,
        density: density_inverse.recip(),
        transverse: f * z + z * z / gauge_inverse,
        z,
        ward_defect: ward(delta, eta, q),
    }
}

/// The rank-one gap projection in a finite parabolic energy shell.
/// Frequency is integrated over both half-lines via nu=Delta_0 tan(theta).
fn pair_integral(d: f64) -> f64 {
    let mut total = 0.0;
    let energy = gauss(40, -XI_MAX, XI_MAX);
    let frequency = gauss(48, 0.0, PI / 2.0);
    for (xi, wx) in energy {
        let p2 = KF * KF + 2.0 * MASS * xi;
        let dos = MASS * p2.sqrt() / (2.0 * PI.powi(2));
        for &(theta, wt) in &frequency {
            let nu = BASE_GAP * theta.tan();
            let b = (-p2 - nu * nu).exp();
            let gap = BASE_GAP + d * b;
            total += wx * wt * dos * BASE_GAP / (PI * theta.cos().powi(2)) * b * gap
                / (nu * nu + xi * xi + gap * gap);
        }
    }
    total
}

/// Frequency and momentum maps cover the full positive half-lines.
/// The Gaussian transfer weight defines the model projection. The
/// omitted floating-point terms have weights rounded to zero.
fn projected_exchange(d: f64, outer: usize, inner: usize) -> (f64, f64) {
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
            let r = transfer(ETA_SCALE * y, Q_SCALE * x, d, inner);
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
    let (exchange0, _) = projected_exchange(0.0, outer, inner);
    let mut d = LAMBDA * exchange0 * pair_integral(0.0);
    println!("outer,inner,iteration,amplitude,exchange,pair_integral,residual,max_ward_defect");
    for iteration in 0..8 {
        let (exchange, defect) = projected_exchange(d, outer, inner);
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
        let r = transfer(eta, q, d, 2 * inner);
        println!(
            "{eta},{q},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e}",
            r.chi, r.kt, r.density, r.transverse, r.z
        );
    }
}
