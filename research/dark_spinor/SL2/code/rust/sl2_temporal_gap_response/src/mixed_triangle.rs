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

/// Only the entries T11, T14 and T22 are needed for the external transverse
/// trace when Q points along e4 and K is in the e1-e4 plane. The other
/// nonzero transverse entry is T33=T22. Subtract T(0,K)=0 inside the
/// integral, so the hard-momentum expression does not subtract large sums.
pub fn transverse_entries(
    q: f64,
    k: f64,
    theta: f64,
    mass_squared: f64,
    nodes: &[(f64, f64)],
) -> [f64; 3] {
    let kx = k * theta.sin();
    let qk = q * k * theta.cos();
    let k2 = k * k;
    let q2 = q * q;
    let l2 = kx * kx + (q + k * theta.cos()).powi(2);
    // Split at 1/2, then cluster the x nodes near 0 and 1 on the scale
    // m²/k², where the Feynman denominator changes most rapidly.
    let scale = mass_squared / (k2 + mass_squared);
    let extent = (0.5 / scale).sqrt().asinh();
    let mut result = [0.0; 3];
    for &(t, wt) in nodes {
        let v = extent * t;
        let edge = scale * v.sinh().powi(2);
        let wx = wt * scale * extent * (2.0 * v).sinh();
        for x in [edge, 1.0 - edge] {
            let d0 = mass_squared + x * (1.0 - x) * k2;
            let bare = x * (1.0 - 2.0 * x);
            let u0_11 = bare * (k2 - 2.0 * kx * kx);
            let u0_14 = -2.0 * bare * kx * k * theta.cos();
            let u0_22 = bare * k2;
            for &(u, wu) in nodes {
                let y = (1.0 - x) * u;
                let z = (1.0 - x) * (1.0 - u);
                let d = mass_squared + x * y * l2 + x * z * k2 + y * z * q2;
                let dh = y * ((1.0 - y) * q2 + 2.0 * x * qk);
                let du = y * (1.0 - 2.0 * y) * q2 + (4.0 * x * y - 1.0) * qk;
                let weight = wx * wu * (1.0 - x) / d;
                result[0] += weight * (du - u0_11 * dh / d0);
                result[1] += weight * ((1.0 - 4.0 * x * y) * kx * q - u0_14 * dh / d0);
                result[2] += weight * (du - u0_22 * dh / d0);
            }
        }
    }
    result.map(|entry| -mass_squared.sqrt() * entry / (2.0 * PI.powi(2)))
}
