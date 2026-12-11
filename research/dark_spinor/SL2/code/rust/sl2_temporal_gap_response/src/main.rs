//! DS-B97. Linearized patch response of a frequency-dependent neutral gap.
//! The paired self-energy is gauged by a temporal Wilson line.

use sl2_normal_response::paired_patch_factor;
use std::f64::consts::PI;

const GAP: f64 = 0.03;
const ROLLOFF: f64 = 0.06;
const V: f64 = 2.0 / 3.0;

fn gap(nu: f64, shape: f64) -> f64 {
    GAP * (1.0 + shape * nu * nu / (ROLLOFF * ROLLOFF + nu * nu))
}

fn gap_slope(nu: f64, shape: f64) -> f64 {
    2.0 * GAP * shape * nu * ROLLOFF * ROLLOFF / (ROLLOFF * ROLLOFF + nu * nu).powi(2)
}

/// Return J(eta,delta)/eta^2, extended continuously to eta=0.
/// The static branch uses the exact derivative of the normalized two-vector
/// (nu, gap(nu)). At finite eta use its squared difference to avoid subtracting
/// two nearly equal dot products.
fn divided_patch(eta: f64, delta: f64, shape: f64, panels: u32) -> f64 {
    let step = PI / (2.0 * f64::from(panels));
    let mut sum = 0.0;
    for i in 0..panels {
        let theta = (f64::from(i) + 0.5) * step;
        let nu = GAP * theta.tan();
        let jacobian = GAP / theta.cos().powi(2);
        let value = if eta == 0.0 {
            let g = gap(nu, shape);
            let a = nu.hypot(g);
            (g - nu * gap_slope(nu, shape)).powi(2) / (8.0 * a.powi(3) * (a * a + delta * delta))
        } else {
            let plus = nu + eta / 2.0;
            let minus = nu - eta / 2.0;
            let gap_plus = gap(plus, shape);
            let gap_minus = gap(minus, shape);
            let a = plus.hypot(gap_plus);
            let b = minus.hypot(gap_minus);
            let ratio2 = ((plus / a - minus / b) / eta).powi(2)
                + ((gap_plus / a - gap_minus / b) / eta).powi(2);
            (a + b) * ratio2 / (4.0 * ((a + b).powi(2) + 4.0 * delta * delta))
        };
        sum += jacobian * value;
    }
    // The prescribed gap is even, so both frequency half-lines agree.
    2.0 * step * sum
}

/// Integrate the positive Fermi-surface polar cosine. The density response
/// is obtained from the longitudinal Ward identity, using the frequency
/// divided patch response at eta=0 instead of a division by zero.
fn response(eta: f64, q: f64, shape: f64, angular: u32, panels: u32) -> [f64; 5] {
    let chi_normal = 0.32 * 3.0 / PI.powi(2);
    let diamagnetic = chi_normal * V * V / 3.0;
    let mut chi = 0.0;
    let mut current = 0.0;
    for i in 0..angular {
        let x = (f64::from(i) + 0.5) / f64::from(angular);
        let shifted_energy = V * q * x;
        let divided = divided_patch(eta, shifted_energy / 2.0, shape, panels);
        chi += chi_normal * shifted_energy.powi(2) * divided;
        current += 1.5 * diamagnetic * (1.0 - x * x) * eta * eta * divided;
    }
    chi /= f64::from(angular);
    current /= f64::from(angular);
    let auxiliary = 0.7 / (1.0 + (eta / 0.15).powi(2));
    let free = 1.0 / (q * q + eta * eta) + auxiliary;
    [
        chi,
        current,
        1.0 / (q * q + chi),
        free / (1.0 + free * current),
        1.0 / (1.0 + auxiliary * current),
    ]
}

fn main() {
    // Compare the three Pauli-basis coefficients of the finite Ward
    // contraction. The g difference comes from the temporal Wilson line.
    let (nu, xi, eta, delta) = (0.11, 0.2, 0.08, 0.1);
    let g_plus = gap(nu + eta / 2.0, 1.0);
    let g_minus = gap(nu - eta / 2.0, 1.0);
    let inverse_difference = [
        (nu + eta / 2.0) - (nu - eta / 2.0),
        -(xi + delta) + (xi - delta),
        -g_plus + g_minus,
    ];
    let contracted_vertex = [eta, -2.0 * delta, -eta * (g_plus - g_minus) / eta];
    assert!(inverse_difference
        .iter()
        .zip(contracted_vertex)
        .all(|(a, b)| (a - b).abs() < 1e-14));

    // Check the nonlocal formulation against the independently derived
    // constant-gap patch function at finite and zero transfer frequency.
    for eta in [0.0_f64, 0.01, 0.08, 0.3] {
        for delta in [0.0_f64, 0.05, 0.2] {
            let old = paired_patch_factor((eta * eta / 4.0 + delta * delta) / (GAP * GAP))
                / (4.0 * GAP * GAP);
            assert!((divided_patch(eta, delta, 0.0, 8192) - old).abs() < 1e-8);
        }
    }
    assert_eq!(response(0.0, 0.4, 1.0, 128, 1024)[1], 0.0);
    let q = 0.4;
    println!("eta,chi_constant,K_constant,D00_constant,W_constant,Z_constant,chi_temporal,K_temporal,D00_temporal,W_temporal,Z_temporal");
    for index in 0..=20 {
        let eta = f64::from(index) * 0.015;
        let base = response(eta, q, 0.0, 512, 2048);
        let dressed = response(eta, q, 1.0, 512, 2048);
        let coarse = response(eta, q, 1.0, 256, 1024);
        assert!(dressed
            .iter()
            .zip(coarse)
            .all(|(a, b)| (a - b).abs() < 2e-6));
        print!("{eta:.8}");
        for val in base.into_iter().chain(dressed) {
            print!(",{val:.12}");
        }
        println!();
    }
}
