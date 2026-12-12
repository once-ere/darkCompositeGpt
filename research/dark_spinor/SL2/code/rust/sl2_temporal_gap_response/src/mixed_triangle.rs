//! Parity-even fermion triangle with one amplitude and two vector vertices.

use std::f64::consts::PI;

/// A Euclidean momentum, with the fourth component conventionally temporal.
pub type Momentum = [f64; 4];

/// Tensor whose first index carries momentum q and second index carries k.
pub type Tensor = [[f64; 4]; 4];

/// Euclidean inner product, with no sign change for the temporal component.
pub fn dot(a: Momentum, b: Momentum) -> f64 {
    a.iter().zip(b).map(|(lhs, rhs)| lhs * rhs).sum()
}

/// Add the contribution of one cyclic ordering at one simplex node.
/// The three shifted fermion momenta are called a, b, c in the paper.
/// A mass-independent constant has already been canceled by the common
/// Pauli–Villars sum. The remaining integrand decays for heavy masses.
fn add_orientation(
    out: &mut Tensor,
    q: Momentum,
    k: Momentum,
    x: f64,
    y: f64,
    mass: f64,
    weight: f64,
    transpose: bool,
) {
    let z = 1.0 - x - y;
    let a = std::array::from_fn(|i| y * q[i] + (1.0 - x) * k[i]);
    let b = std::array::from_fn(|i| -(1.0 - y) * q[i] - x * k[i]);
    let c = std::array::from_fn(|i| y * q[i] - x * k[i]);
    let transfer = std::array::from_fn(|i| q[i] + k[i]);
    let shift = x * y * dot(transfer, transfer) + x * z * dot(k, k) + y * z * dot(q, q);
    let diagonal = dot(a, b) - dot(a, c) - dot(b, c) + shift;
    let scale = -mass * weight / (4.0 * PI.powi(2) * (mass * mass + shift));
    for i in 0..4 {
        for j in 0..4 {
            let component = diagonal * f64::from(i == j) - a[i] * b[j]
                + a[j] * b[i]
                + (a[i] + b[i]) * c[j]
                + (a[j] + b[j]) * c[i];
            let (row, col) = if transpose { (j, i) } else { (i, j) };
            out[row][col] += scale * component;
        }
    }
}

/// Integrate both cyclic orderings. The square rule maps to the simplex
/// by y=(1-x)u and carries the Jacobian (1-x).
pub fn amplitude_vector_triangle(
    q: Momentum,
    k: Momentum,
    mass: f64,
    rule: &[(f64, f64)],
) -> Tensor {
    let mut out = [[0.0; 4]; 4];
    for &(x, wx) in rule {
        for &(u, wu) in rule {
            let y = (1.0 - x) * u;
            let weight = (1.0 - x) * wx * wu;
            add_orientation(&mut out, q, k, x, y, mass, weight, false);
            add_orientation(&mut out, k, q, x, y, mass, weight, true);
        }
    }
    out
}
