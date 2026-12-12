//! Exact off-shell vertex check for a two-lapse mixture of Dirac resolvents.

use sl2_temporal_gap_response::dirac_algebra::{Clifford, Momentum};

/// Euclidean squared length in the selected coordinate frame.
fn norm_sq(p: Momentum) -> f64 {
    p.into_iter().map(|v| v * v).sum()
}

/// The constant lapse divides the time momentum by the lapse value.
/// The scalar and vector numerator is the exact Dirac resolvent.
fn propagator(p: Momentum, lapse: f64, m: f64) -> (Clifford, f64, Momentum) {
    let k = [p[0] / lapse, p[1], p[2], p[3]];
    let den = m * m + norm_sq(k);
    let scalar = m / den;
    let vector = k.map(|x| -x / den);
    (
        Clifford::basis(0, scalar) + Clifford::vector(vector),
        scalar,
        vector,
    )
}

/// Fit the exactly averaged scalar and vector coefficients and invert
/// them together. A Clifford-vector square is minus its squared length.
fn mean_inverse(p: Momentum, m: f64) -> (Clifford, Clifford) {
    let (s1, a1, v1) = propagator(p, 1.0, m);
    let (s2, a2, v2) = propagator(p, 2.0, m);
    let a = 0.5 * (a1 + a2);
    let v = std::array::from_fn(|j| 0.5 * (v1[j] + v2[j]));
    let f = (Clifford::basis(0, a) - Clifford::vector(v)) * (a * a + norm_sq(v)).recip();
    ((s1 + s2) * 0.5, f)
}

fn main() {
    let mass = 0.7;
    let p = [0.8, 0.2, -0.3, 0.4];
    let next = [0.45, -0.4, 0.2, 0.5];
    let q: Momentum = std::array::from_fn(|j| next[j] - p[j]);
    let (g, f) = mean_inverse(p, mass);
    let (gn, fn_) = mean_inverse(next, mass);
    let mut vertex = [Clifford::default(); 4];
    for lapse in [1.0, 2.0] {
        let sk = propagator(p, lapse, mass).0;
        let sn = propagator(next, lapse, mass).0;
        for (mu, v) in vertex.iter_mut().enumerate() {
            let b = Clifford::basis(1 << mu, if mu == 0 { 1.0 / lapse } else { 1.0 });
            *v = *v + sn * b * sk * 0.5;
        }
    }
    let contracted = vertex
        .iter()
        .zip(q)
        .fold(Clifford::default(), |s, (&v, qj)| s + v * qj);
    assert!((contracted - g + gn).max_norm() < 1e-14);
    assert!((fn_ * contracted * f - fn_ + f).max_norm() < 1e-14);
    // Contract the vertex with the projection of the time unit vector
    // orthogonal to the transfer, and read its time Dirac coefficient.
    let t: Momentum =
        std::array::from_fn(|j| (if j == 0 { 1.0 } else { 0.0 }) - q[0] * q[j] / norm_sq(q));
    let projected = vertex
        .iter()
        .zip(t)
        .fold(Clifford::default(), |s, (&v, tj)| s + v * tj);
    let full = fn_ * projected * f;
    let coefficient = -(Clifford::basis(1, 1.0) * full).trace() / 4.0;
    let bare = 0.75 * t[0];
    assert!((coefficient - bare).abs() > 1e-4);
    println!("Transverse time coefficient: {coefficient:.12}");
    println!("Mean bare coefficient: {bare:.12}");
    println!("Dressed minus bare: {:.12}", coefficient - bare);
}
