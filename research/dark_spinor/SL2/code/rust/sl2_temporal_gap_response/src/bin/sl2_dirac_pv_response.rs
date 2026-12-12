//! DS-B99k. All-transfer one-loop pair and vector inverse responses
//! of a massive flat Dirac reference with Pauli–Villars subtraction.

use sl2_temporal_gap_response::quadrature::gauss;
use std::f64::consts::PI;

const MASS2: f64 = 1.0;
const PAIR_CURVATURE: f64 = 0.02;
const PAIR_SLOPE: f64 = 0.02;
const GAUGE_SLOPE: f64 = 0.01;

/// Pauli–Villars masses squared are m²+jΛ² with coefficients 1,-2,1.
/// With no regulator argument this returns the matched continuum loop.
fn moments(s: f64, regulator: Option<f64>, mesh: &[(f64, f64)]) -> [f64; 2] {
    let mut out = [0.; 2];
    for &(x, w) in mesh {
        let t = x * (1.0 - x);
        let a = t * s;
        let mut value = (a / MASS2).ln_1p();
        if let Some(lambda) = regulator {
            value -= 2.0 * (a / (MASS2 + lambda * lambda)).ln_1p();
            value += (a / (MASS2 + 2.0 * lambda * lambda)).ln_1p();
        }
        out[0] += w * value;
        out[1] += w * t * value;
    }
    out
}

/// Both inverses divided by s=Q². Their positive zeros give poles of
/// the corresponding quadratic propagators.
fn inverse_over_s(s: f64, mesh: &[(f64, f64)]) -> [f64; 2] {
    let [p, v] = moments(s, None, mesh);
    [
        PAIR_CURVATURE / s + PAIR_SLOPE - p / (8.0 * PI * PI),
        GAUGE_SLOPE - v / (2.0 * PI * PI),
    ]
}

/// The two ratios are strictly decreasing, so bisection isolates each zero.
fn zero(which: usize, mesh: &[(f64, f64)]) -> f64 {
    let (mut a, mut b) = (1e-6, 1e5);
    assert!(inverse_over_s(a, mesh)[which] > 0. && inverse_over_s(b, mesh)[which] < 0.);
    for _ in 0..70 {
        let c = (a + b) / 2.0;
        if inverse_over_s(c, mesh)[which] > 0. {
            a = c;
        } else {
            b = c;
        }
    }
    (a + b) / 2.0
}

fn main() {
    let mesh = gauss(128, 0.0, 1.0);
    let check = gauss(96, 0.0, 1.0);
    let pair = zero(0, &mesh);
    let vector = zero(1, &mesh);
    assert!((pair - zero(0, &check)).abs() < 1e-9);
    assert!((vector - zero(1, &check)).abs() < 1e-9);
    println!("root of pair inverse in Q^2: {pair:.12}");
    println!("root of transverse inverse in Q^2: {vector:.12}");
    let [p, v] = moments(4., None, &mesh);
    for lambda in [2., 4., 8., 16., 32., 64.] {
        let [pl, vl] = moments(4., Some(lambda), &mesh);
        println!("PV mass scale {lambda:4}: pair moment {pl:.12}, vector moment {vl:.12}");
    }
    println!("limit at Q^2=4: pair moment {p:.12}, vector moment {v:.12}");
    println!("transfer_squared,pair_inverse_ratio,vector_inverse_ratio");
    for i in 0..=120 {
        let s = 0.5 * (300.0_f64).powf(f64::from(i) / 120.0);
        let [p, v] = inverse_over_s(s, &mesh);
        println!("{s:.10},{p:.12},{v:.12}");
    }
}
