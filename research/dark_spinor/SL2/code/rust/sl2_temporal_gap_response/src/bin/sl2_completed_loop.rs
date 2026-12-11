//! DS-B99e replay with the originally prescribed Gaussian gap deformation.

use sl2_temporal_gap_response::matched_response::{integral, integrand, ward};
use sl2_temporal_gap_response::quadrature::gauss;

const AMPLITUDE: f64 = 0.04;

fn main() {
    let (p, b) = integrand(
        [0.11, 0.3, 0.55, 0.6],
        [0.3, 0.45, 0.0, 0.0],
        &gauss(32, 0.0, 1.0),
        AMPLITUDE,
    );
    println!("point check full {p:.12?}, kinetic-only {b:.12?}");
    println!("frequency,q,grid,density,transverse,kinetic_only_transverse,ward,kinetic_only_ward");
    for (eta, q) in [(0.08, 0.25), (0.08, 0.45), (0.08, 0.75), (0.3, 0.45)] {
        for n in [12, 20, 32, 48] {
            let (a, b) = integral(eta, q, n, AMPLITUDE);
            println!(
                "{eta},{q},{n},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e}",
                a[0],
                a[3],
                b[3],
                ward(a, eta, q),
                ward(b, eta, q)
            );
        }
    }
}
