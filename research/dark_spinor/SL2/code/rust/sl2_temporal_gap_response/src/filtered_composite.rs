//! Internal-rotation invariant pair product with a positive heat time.

/// Fourier multiplier of (Hu)v + u(Hv) - (Hu)(Hv), where H is the heat
/// operator exp(t Δ) and s, r are the two input momentum squares.
/// Evaluate the two terms separately to preserve the small mixed factor.
pub fn weight(time: f64, s: f64, r: f64) -> f64 {
    let b_s = (-time * s).exp();
    let b_r = (-time * r).exp();
    b_s - b_r * (-time * s).exp_m1()
}
