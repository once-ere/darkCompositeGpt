//! Ultraviolet variance of the smeared Wick square in the matched Gaussian.

use std::f64::consts::PI;

use sl2_temporal_gap_response::quadrature::gauss;
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

fn main() {
    let mass = REFERENCE.mass_squared.sqrt();
    let components: f64 = 3.0;
    let nodes = REFERENCE.quadrature(192);
    let total: f64 = nodes.iter().map(|(_, w)| w[0]).sum();
    // Each fixed external momentum has the same logarithmic coefficient.
    // A factor of two counts the cross-pairings of the two centered squares.
    let coefficient = total.powi(2) / (4.0 * PI.powi(2) * components.powi(2));
    println!("Amplitude total spectral weight = {total:.12}");
    println!("Wick-square variance log coefficient per unit L2 test norm = {coefficient:.12}");
    for cutoff in [8.0_f64, 64.0, 512.0, 4096.0] {
        let top = (cutoff / mass).asinh();
        // The change k=m sinh z resolves a narrow soft region while
        // sampling the nearly scale-invariant hard radial integral.
        let mut integral = 0.0;
        for (z, w) in gauss(128, 0.0, top) {
            let k = mass * z.sinh();
            let jacobian = mass * z.cosh();
            let d: f64 = nodes.iter().map(|(nu, a)| a[0] / (k * k + nu)).sum();
            integral += w * jacobian * k.powi(3) * d * d;
        }
        let variance_density = integral / (4.0 * PI.powi(2) * components.powi(2));
        assert!(variance_density > 0.0);
        println!("L={cutoff:.0}: zero-transfer variance density={variance_density:.12}, divided by log(L/m)={:.12}",
            variance_density / (cutoff / mass).ln());
    }
    // For one independent normalized Gaussian coordinate, the fourth
    // cumulant of its centered square follows from the even moments.
    // The fourth moment / variance² is 15, attained by one eigenvalue.
    let variance: f64 = 3.0 - 2.0 + 1.0;
    let fourth = 105.0 - 4.0 * 15.0 + 6.0 * 3.0 - 4.0 + 1.0;
    assert!((fourth / variance.powi(2) - 15.0).abs() < 1e-14);
    println!(
        "Fourth moment bound factor = {:.1}",
        fourth / variance.powi(2)
    );
}
