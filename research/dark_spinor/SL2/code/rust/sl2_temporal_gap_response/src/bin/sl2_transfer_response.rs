//! DS-B99. Cross-check the closed angle integral against the older
//! two-dimensional response and the small-gap normal-state formula.

use sl2_temporal_gap_response::transfer::{angular_moments, Transfer, DOS, VELOCITY};
use sl2_temporal_gap_response::{response, Profile};

fn main() {
    let profile = Profile {
        low: 0.03,
        scale: 0.06,
        shape: 1.0,
    };
    for (eta, q) in [(0.0, 0.4), (0.009, 0.03), (0.09, 0.4), (0.3, 1.2)] {
        let exact_angle = Transfer::new(eta, profile, 2048).coefficients(q, 0.16);
        let old = response(eta, q, profile, 512, 2048);
        assert!((old[0] - exact_angle.0).abs() < 2e-7);
        assert!((old[1] - exact_angle.1).abs() < 1e-7);
    }

    // Small-gap comparison in the regime where direct angular sampling
    // with a uniform polar mesh fails to resolve all orientations.
    let tiny = Profile {
        low: 3.6e-14,
        scale: 0.006,
        shape: 2.0,
    };
    let eta = 0.08;
    let q = 0.4;
    let (chi, k) = Transfer::new(eta, tiny, 2048).coefficients(q, 0.16);
    let z = VELOCITY * q / eta;
    let (f0, f2) = angular_moments(z);
    let norm = 0.32 * DOS;
    assert!((chi - norm * (1.0 - f0)).abs() < 1e-12);
    assert!((k - 0.5 * VELOCITY * VELOCITY * norm * (f0 - f2)).abs() < 1e-12);
    println!("tiny-gap benchmark: chi={chi:.12}, K_T={k:.12}");
    println!("q,chi_static,chi_dynamic,K_dynamic,vertex_dynamic");
    let static_loop = Transfer::new(0.0, profile, 2048);
    let dynamic_loop = Transfer::new(0.09, profile, 2048);
    for i in 0..=28 {
        let q = 0.05 * i as f64;
        let (cs, ks) = static_loop.coefficients(q, 0.16);
        assert_eq!(ks, 0.0);
        let (cd, kd) = dynamic_loop.coefficients(q, 0.16);
        let (_, _, vertex) = dynamic_loop.screened(q, 0.16);
        println!("{q:.6},{cs:.12},{cd:.12},{kd:.12},{vertex:.12}");
    }
}
