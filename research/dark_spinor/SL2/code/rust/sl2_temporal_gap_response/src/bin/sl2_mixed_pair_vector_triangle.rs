//! Replay the mixed three-point tensor and its two vector Ward identities.

use std::f64::consts::PI;

use sl2_temporal_gap_response::mixed_triangle::{amplitude_vector_triangle, dot};
use sl2_temporal_gap_response::quadrature::gauss;

fn main() {
    let mass = 1.0;
    let rule = gauss(48, 0.0, 1.0);
    let q = [0.0, 0.0, 0.0, 1.0];
    let k = [0.4, -0.2, 0.5, -0.75];
    let tensor = amplitude_vector_triangle(q, k, mass, &rule);
    let first: [f64; 4] = std::array::from_fn(|j| dot(q, std::array::from_fn(|i| tensor[i][j])));
    let second = tensor.map(|row| dot(k, row));
    let ward_error = first
        .into_iter()
        .chain(second)
        .map(f64::abs)
        .fold(0.0, f64::max);
    assert!(ward_error < 3e-14);
    println!("Oblique T11 = {:.12}", tensor[0][0]);
    println!("Oblique T14 = {:.12}", tensor[0][3]);
    println!("Largest absolute Ward residual = {ward_error:.4e}");

    // A uniform amplitude insertion is the derivative of the vector bubble
    // with respect to the constant fermion mass, at fixed reference terms.
    let soft = amplitude_vector_triangle(q, q.map(|value| -value), mass, &rule);
    let s = dot(q, q);
    let derivative: f64 = rule
        .iter()
        .map(|&(x, w)| {
            let t = x * (1.0 - x);
            -w * mass * s * t / (PI.powi(2) * (mass * mass + t * s))
        })
        .sum();
    assert!((soft[0][0] - derivative).abs() < 3e-14);
    println!("Soft scalar T11 = {:.12}", soft[0][0]);
    println!("Mass derivative = {derivative:.12}");
}
