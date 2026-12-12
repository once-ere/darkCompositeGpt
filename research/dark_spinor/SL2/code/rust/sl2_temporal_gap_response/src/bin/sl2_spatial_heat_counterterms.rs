//! Replay the first-order pair response with constant and kinetic matching.

use std::f64::consts::PI;

use sl2_temporal_gap_response::heat_counterterms::{
    matched_inverse, scaled_site_variances, scaled_slopes,
};
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

fn main() {
    let spec = REFERENCE.quadrature(192);
    let weights: [f64; 2] = std::array::from_fn(|j| spec.iter().map(|(_, w)| w[j]).sum());
    let limit = scaled_slopes(weights.map(|w| w / (48.0 * PI.powi(2))));
    println!(
        "Total weights: amplitude={:.12}, phase={:.12}",
        weights[0], weights[1]
    );
    println!(
        "Limiting tau times inverse slopes: amplitude={:.12}, phase={:.12}",
        limit[0], limit[1]
    );
    for tau in [0.25, 0.01, 0.0001, 0.000001] {
        let v = scaled_site_variances(&spec, tau, 3.0);
        let beta = scaled_slopes(v);
        let [a0, a1] = matched_inverse(beta[0], tau, 4.0);
        let [b0, b1] = matched_inverse(beta[1], tau, 4.0);
        for j in 0..2 {
            assert!(beta[j] < limit[j]);
            assert_eq!(matched_inverse(beta[j], tau, 0.0), [0.0, 0.0]);
        }
        assert!(a0 < 0.0 && a1 > 0.0 && b0 < 0.0 && b1 > 0.0);
        println!("tau={tau:.6}, r²=4: beta=({:.12},{:.12}), constant=({a0:.12},{b0:.12}), both=({a1:.12},{b1:.12})",beta[0],beta[1]);
    }
    println!(
        "Limit with constant matching at r²=4 = ({:.12},{:.12})",
        -8.0 * limit[0],
        -8.0 * limit[1]
    );
}
