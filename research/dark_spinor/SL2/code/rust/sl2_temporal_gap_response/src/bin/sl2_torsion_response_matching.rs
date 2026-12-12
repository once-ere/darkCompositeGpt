//! DS-B99o. Match amplitude, phase and gauge inverses at zero transfer
//! and find their first positive Euclidean zeros.

use sl2_temporal_gap_response::quadrature::gauss;
use std::f64::consts::PI;

const MASS2: f64 = 0.25;
const AMPLITUDE: f64 = 0.05;
const PHASE_SLOPE: f64 = 0.02;
const VECTOR_SLOPE: f64 = 0.01;

/// The two matched logarithms after subtracting the value at Q=0.
/// The PV heavy-mass terms vanish at fixed s as Lambda increases.
fn loop_moments(s: f64, lambda: Option<f64>, nodes: &[(f64, f64)]) -> [f64; 2] {
    let mut integrals = [0.0; 2];
    for &(x, w) in nodes {
        let t = x * (1.0 - x);
        let mut l = (t * s / MASS2).ln_1p();
        if let Some(c) = lambda {
            let c2 = c * c;
            l -= 2.0 * (t * s / (MASS2 + c2)).ln_1p();
            l += (t * s / (MASS2 + 2.0 * c2)).ln_1p();
        }
        integrals[0] += w * l / (8.0 * PI * PI);
        integrals[1] += w * t * l / (2.0 * PI * PI);
    }
    integrals
}

/// Divide each inverse by s to compare the poles in one scale.
fn ratios(s: f64, lambda: Option<f64>, nodes: &[(f64, f64)]) -> [f64; 3] {
    let [p, v] = loop_moments(s, lambda, nodes);
    [
        AMPLITUDE / s + PHASE_SLOPE - (1.0 + 4.0 * MASS2 / s) * p,
        PHASE_SLOPE - p,
        VECTOR_SLOPE - v,
    ]
}

fn zero(index: usize, nodes: &[(f64, f64)]) -> f64 {
    let (mut lo, mut hi) = (1e-5, 1e4);
    assert!(ratios(lo, None, nodes)[index] > 0.0 && ratios(hi, None, nodes)[index] < 0.0);
    for _ in 0..70 {
        let mid = (lo + hi) / 2.0;
        if ratios(mid, None, nodes)[index] > 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) / 2.0
}

fn main() {
    let mesh = gauss(128, 0.0, 1.0);
    let check = gauss(80, 0.0, 1.0);
    let roots: Vec<_> = (0..3)
        .map(|j| {
            let result = zero(j, &mesh);
            assert!((result - zero(j, &check)).abs() < 1e-10);
            result
        })
        .collect();
    println!("Amplitude, phase and vector zeros: {roots:.12?}");
    for lambda in [4.0, 16.0, 64.0] {
        println!(
            "Cutoff {lambda:4} at s=4: {:.12?}",
            ratios(4.0, Some(lambda), &mesh)
        );
    }
    println!("Cutoff-free at s=4: {:.12?}", ratios(4.0, None, &mesh));
    println!("s,amplitude_ratio,phase_ratio,vector_ratio");
    for j in 0..=120 {
        let s = 0.35 * 150.0_f64.powf(f64::from(j) / 120.0);
        let [a, p, v] = ratios(s, None, &mesh);
        println!("{s:.10},{a:.12},{p:.12},{v:.12}");
    }
}
