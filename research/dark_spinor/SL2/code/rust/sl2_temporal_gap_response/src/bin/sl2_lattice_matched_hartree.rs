//! Path-dependent ultraviolet variance in the twice-matched pair closure.

use std::f64::consts::PI;

use sl2_temporal_gap_response::heat_counterterms::scaled_slopes;
use sl2_temporal_gap_response::quadrature::{gauss, half_line};
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

struct Node {
    spatial_symbol: f64,
    heat: f64,
    remainder: f64,
    weight: f64,
}

/// Resolve the origin by choosing the largest coordinate r in the
/// positive octant and writing the others as r*u and r*v.
fn lattice_nodes(a: f64, order: usize) -> Vec<Node> {
    let cubature = gauss(order, 0.0, 1.0);
    let symbol = |p: f64| 4.0 * (0.5 * p).sin().powi(2);
    let mut nodes = Vec::new();
    for (r, wr) in gauss(order, 0.0, PI) {
        for &(u, wu) in &cubature {
            for &(v, wv) in &cubature {
                let spatial_symbol = symbol(r) + symbol(r * u) + symbol(r * v);
                let x = 2.0 * a * spatial_symbol;
                let weight = 3.0 * wr * wu * wv * r * r / PI.powi(3);
                nodes.push(Node {
                    spatial_symbol,
                    heat: (-x).exp(),
                    remainder: (-x).exp_m1() + x,
                    weight,
                });
            }
        }
    }
    nodes
}

/// With continuum scaling only the spatial radius remains after the
/// temporal integral, and the spatial heat factor makes the tail integrable.
fn continuum_nodes(order: usize) -> Vec<Node> {
    half_line(order, &[0.0, 0.125, 0.5, 1.0, 2.0, 4.0, 8.0])
        .into_iter()
        .map(|(r, wr)| {
            let x = 2.0 * r * r;
            Node {
                spatial_symbol: r * r,
                heat: (-x).exp(),
                remainder: (-x).exp_m1() + x,
                weight: wr * r * r / (2.0 * PI.powi(2)),
            }
        })
        .collect()
}

/// The time integral of [d p4_symbol^2 + d u]^-1 is
/// 1 / (d sqrt[u (4 + ell^2 u)]), including the Fourier measure.
fn fixed_point(nodes: &[Node], ell: f64, slopes: [f64; 2], gamma: f64) -> [f64; 2] {
    let mut w = [0.0; 2];
    for _ in 0..100 {
        let beta = scaled_slopes(w);
        let mut next = [0.0; 2];
        for node in nodes {
            for j in 0..2 {
                let u = node.spatial_symbol + gamma * beta[j] * node.remainder / slopes[j];
                next[j] +=
                    node.weight * node.heat / (slopes[j] * (u * (4.0 + ell * ell * u)).sqrt());
            }
        }
        if next.iter().zip(w).all(|(a, b)| (a - b).abs() < 1e-13) {
            return next;
        }
        w = next;
    }
    panic!("variance contraction did not converge");
}

fn main() {
    let spectra = REFERENCE.quadrature(192);
    let weights: [f64; 2] = std::array::from_fn(|j| spectra.iter().map(|(_, w)| w[j]).sum());
    let slopes = weights.map(|s| 3.0 / s);
    let gamma = 0.001;
    let k = 4.0 / PI.powi(2);
    let integral = k.recip() - (1.0 / k).ln_1p();
    let ratio = gamma * weights[1].powi(2) * integral / (9.0 * PI.powi(2) * k.powi(2));
    println!("Joint uniform contraction bound: {ratio:.12}");
    assert!(ratio < 1.0);
    for a in [0.0, 0.5, 1.0] {
        let coarse = fixed_point(&lattice_nodes(a, 18), 1.0, slopes, gamma);
        let fine = fixed_point(&lattice_nodes(a, 32), 1.0, slopes, gamma);
        assert!(fine.iter().zip(coarse).all(|(x, y)| (x - y).abs() < 1e-8));
        println!("ell=1 a={a}: w=({:.12}, {:.12})", fine[0], fine[1]);
    }
    let value = fixed_point(&continuum_nodes(40), 0.0, slopes, gamma);
    let coarse = fixed_point(&continuum_nodes(24), 0.0, slopes, gamma);
    assert!(value.iter().zip(coarse).all(|(x, y)| (x - y).abs() < 1e-8));
    println!("ell=0 a=1: w=({:.12}, {:.12})", value[0], value[1]);
}
