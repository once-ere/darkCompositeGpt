//! DS-B97. Linearized patch response of a frequency-dependent neutral gap.
//! The paired self-energy is gauged by a temporal Wilson line.

use sl2_normal_response::paired_patch_factor;
use sl2_temporal_gap_response::{divided_patch, response, Profile};

const GAP: f64 = 0.03;

fn profile(shape: f64) -> Profile {
    Profile {
        low: GAP,
        scale: 0.06,
        shape,
    }
}

fn main() {
    // Compare the three Pauli-basis coefficients of the finite Ward
    // contraction. The g difference comes from the temporal Wilson line.
    let (nu, xi, eta, delta) = (0.11, 0.2, 0.08, 0.1);
    let g_plus = profile(1.0).gap(nu + eta / 2.0);
    let g_minus = profile(1.0).gap(nu - eta / 2.0);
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
            assert!((divided_patch(eta, delta, profile(0.0), 8192) - old).abs() < 1e-8);
        }
    }
    assert_eq!(response(0.0, 0.4, profile(1.0), 128, 1024)[1], 0.0);
    let q = 0.4;
    println!("eta,chi_constant,K_constant,D00_constant,W_constant,Z_constant,chi_temporal,K_temporal,D00_temporal,W_temporal,Z_temporal");
    for index in 0..=20 {
        let eta = f64::from(index) * 0.015;
        let base = response(eta, q, profile(0.0), 512, 2048);
        let dressed = response(eta, q, profile(1.0), 512, 2048);
        let coarse = response(eta, q, profile(1.0), 256, 1024);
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
