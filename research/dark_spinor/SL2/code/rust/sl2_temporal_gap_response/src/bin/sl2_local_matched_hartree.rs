//! Solve the twice-matched spatial quartic Hartree closure by contraction.

use std::f64::consts::{FRAC_PI_2, PI};

use sl2_temporal_gap_response::heat_counterterms::scaled_slopes;
use sl2_temporal_gap_response::quadrature::{gauss, half_line};
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

struct Node {
    weight: f64,
    bare_inverse: [f64; 2],
    remainder: f64,
}

/// Build the four-momentum integral in coordinates p=sqrt(tau)K.
/// The temporal angle gives p4=r tan(theta) on the positive half-line,
/// so the integrand stays resolved as r becomes small.
fn quadrature(tau: f64, spec: &[(f64, [f64; 3])], weights: [f64; 2], order: usize) -> Vec<Node> {
    let time: Vec<_> = [
        0.0,
        FRAC_PI_2 - 0.25,
        FRAC_PI_2 - 0.04,
        FRAC_PI_2 - 0.005,
        FRAC_PI_2,
    ]
    .windows(2)
    .flat_map(|w| gauss(order / 2, w[0], w[1]))
    .collect();
    let mut out = Vec::new();
    for (r, wr) in half_line(
        order,
        &[0.0, 0.015625, 0.0625, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0],
    ) {
        let spatial = r * r;
        let heat = (-2.0 * spatial).exp();
        let remainder = (-2.0 * spatial).exp_m1() + 2.0 * spatial;
        for &(theta, wt) in &time {
            let denominator = theta.cos().powi(2);
            let squared = spatial / denominator;
            let bare_inverse = if tau == 0.0 {
                weights.map(|w| 3.0 * squared / w)
            } else {
                std::array::from_fn(|j| {
                    3.0 / spec
                        .iter()
                        .map(|(nu, w)| w[j] / (squared + tau * nu))
                        .sum::<f64>()
                })
            };
            let weight = wr * wt * r.powi(3) * heat / (2.0 * PI.powi(3) * denominator);
            out.push(Node {
                weight,
                bare_inverse,
                remainder,
            });
        }
    }
    out
}

fn fixed_point(nodes: &[Node], upper: [f64; 2], gamma: f64) -> ([f64; 2], usize) {
    let mut value = upper;
    for iteration in 1..=80 {
        let beta = scaled_slopes(value);
        let mut next = [0.0; 2];
        for node in nodes {
            for j in 0..2 {
                next[j] += node.weight / (node.bare_inverse[j] + gamma * beta[j] * node.remainder);
            }
        }
        if (next[0] - value[0]).abs().max((next[1] - value[1]).abs()) < 1e-13 {
            return (next, iteration);
        }
        value = next;
    }
    panic!("numerical fixed point did not converge");
}

fn main() {
    let spec = REFERENCE.quadrature(192);
    let weights: [f64; 2] = std::array::from_fn(|j| spec.iter().map(|(_, w)| w[j]).sum());
    let upper = weights.map(|w| w / (48.0 * PI.powi(2)));
    let gamma = 0.01;
    let contraction = gamma * (weights[1] / 3.0).powi(2) * (1.0 - 2.0_f64.ln()) / PI.powi(2);
    println!("Contraction upper bound at gamma=.01: {contraction:.12}");
    assert!(contraction < 1.0);
    for tau in [0.25, 0.01, 0.0001, 0.000001, 0.0] {
        let low = fixed_point(&quadrature(tau, &spec, weights, 48), upper, gamma).0;
        let (w, n) = fixed_point(&quadrature(tau, &spec, weights, 72), upper, gamma);
        println!(
            "quadrature order change: {:.3e}",
            (w[0] - low[0]).abs().max((w[1] - low[1]).abs())
        );
        assert!(w.iter().zip(low).all(|(a, b)| (a - b).abs() < 1e-7));
        assert!(w.iter().zip(upper).all(|(a, b)| *a > 0.0 && *a < b));
        println!(
            "tau={tau:.6}: w=({:.12},{:.12}), iterations={n}",
            w[0], w[1]
        );
    }
}
