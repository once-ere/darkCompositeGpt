//! Inverse squared spinor length and bounds for bounded Wilson traces.

use sl2_temporal_gap_response::quadrature::gauss;

/// Compute the angular average of the inverse squared transformed norm
/// directly. The logarithmic coordinate X = exp(t) gives a well-resolved
/// integral even when the interval from exp(-r) to exp(r) is wide.
fn conditional_inverse_norm(r: f64) -> f64 {
    gauss(12, -r, r)
        .into_iter()
        .map(|(_, weight)| weight / (2.0 * r.sinh()))
        .sum()
}

/// Integrate the original Cartan density times the conditional inverse
/// norm. Past r_max the damping exponent is at least 65.
fn negative_moment(eps: f64, order: usize) -> f64 {
    let r_max = (65.0 / eps).acosh();
    let mut integral = 0.0;
    let mut weight = 0.0;
    for (r, wr) in gauss(order, 0.0, r_max) {
        let density = wr * (-eps * r.cosh()).exp() * r.sinh().powi(2);
        weight += density;
        integral += density * conditional_inverse_norm(r);
    }
    integral / weight
}

fn main() {
    for eps in [0.1_f64, 0.01, 0.001, 0.0001] {
        let eta = negative_moment(eps, 72);
        let coarse = negative_moment(eps, 48);
        assert!((eta - coarse).abs() < 1e-12);
        // At trace radius M=3 the probability bound is 4 M^2 eta^4.
        let bound = 36.0 * eta.powi(4);
        println!(
            "eps={eps}: inverse moment={eta:.12}; plaquette bound={bound:.9e}; eta/(eps log(1/eps))={:.9}",
            eta / (eps * (-eps.ln()))
        );
    }
}
