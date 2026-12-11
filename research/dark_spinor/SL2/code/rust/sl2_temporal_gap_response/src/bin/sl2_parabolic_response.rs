//! DS-B99f. Replay the constant-gap absolute polarization and reference
//! contact, including the longitudinal Ward relation.

use sl2_temporal_gap_response::parabolic_response::{contact, response};

fn main() {
    let gap = 0.03;
    let dia = contact(gap, 64);
    // A uniform high-frequency gauge probe leaves the diamagnetic
    // contact as the dynamic polarization approaches its high limit.
    let uniform = response(gap, 1.0e3, 0.0, 60);
    assert!((uniform[2] - dia).abs() < 2e-5);
    let static_zero = response(gap, 0.0, 0.0, 44);
    assert!(static_zero.iter().all(|x| x.abs() < 1e-10));
    println!(
        "matched contact {dia:.12}, uniform high-frequency {:.12}",
        uniform[2]
    );
    println!("eta,q,grid,density,longitudinal,transverse,ward_defect");
    for eta in [0.0, 0.08, 0.30] {
        for q in [0.15, 0.3, 0.45, 0.75, 1.5] {
            for n in [24, 40, 64] {
                let [chi, kl, kt] = response(gap, eta, q, n);
                println!(
                    "{eta},{q},{n},{chi:.12},{kl:.12},{kt:.12},{:.4e}",
                    (q * q * kl - eta * eta * chi).abs()
                );
            }
        }
    }
}
