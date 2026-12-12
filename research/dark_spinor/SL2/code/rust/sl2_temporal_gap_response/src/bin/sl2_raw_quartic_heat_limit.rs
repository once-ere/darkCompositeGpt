//! Check concentration scales of the raw smoothed quartic under mesh refinement.

use std::f64::consts::{PI, TAU};

use sl2_temporal_gap_response::quadrature::gauss;
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

/// The normalized Brillouin integral for tau/h² -> c.
/// First integrate the temporal angle: its average inverse is
/// 1/sqrt(A(A+4)), where A is the spatial lattice symbol.
fn integral(c: f64, order: usize) -> f64 {
    let nodes: Vec<_> = gauss(order, 0.0, PI)
        .into_iter()
        .map(|(t, w)| (4.0 * (t / 2.0).sin().powi(2), w))
        .collect();
    let mut value = 0.0;
    for &(x, wx) in &nodes {
        for &(y, wy) in &nodes {
            for &(z, wz) in &nodes {
                let a = x + y + z;
                value += wx * wy * wz * (-2.0 * c * a).exp() / (a * (a + 4.0)).sqrt();
            }
        }
    }
    value / PI.powi(3)
}

fn multiplicity(a: i32, b: i32, c: i32) -> f64 {
    let count = if a == c {
        1
    } else if a == b || b == c {
        3
    } else {
        6
    };
    (count << [a, b, c].into_iter().filter(|&v| v != 0).count()) as f64
}

fn main() {
    let spec = REFERENCE.quadrature(144);
    let total: [f64; 2] = std::array::from_fn(|j| spec.iter().map(|(_, w)| w[j]).sum());
    let normalized_energy =
        |[a, b]: [f64; 2]| TAU.powi(4) * (3.0 * a * a + 2.0 * a * b + 3.0 * b * b);
    for c in [0.0, 1.0] {
        let i = integral(c, 224);
        assert!((i - integral(c, 48)).abs() < 1e-6);
        let v = total.map(|w| w * i / 3.0);
        println!(
            "tau/h²={c}: Brillouin integral={i:.12}, limit h^4 E[A]={:.12}",
            normalized_energy(v)
        );
    }
    let heat_limit = total.map(|w| w / (48.0 * PI * PI));
    println!(
        "Heat dominated limit tau² E[A]={:.12}",
        normalized_energy(heat_limit)
    );
    for n in [9_i32, 17, 33, 65, 129] {
        let h = TAU / n as f64;
        let limit = (n - 1) / 2;
        let lambda: Vec<f64> = (0..=limit)
            .map(|p| (2.0 * (h * p as f64 / 2.0).sin() / h).powi(2))
            .collect();
        let tau = [0.0, h * h, h];
        let mut sums = [[0.0; 2]; 3];
        for a in 0..=limit {
            for b in a..=limit {
                for c in b..=limit {
                    if c == 0 {
                        continue;
                    }
                    let sp = lambda[a as usize] + lambda[b as usize] + lambda[c as usize];
                    let mut v = [0.0; 2];
                    for (i, &t) in lambda.iter().enumerate() {
                        let multiplicity = if i == 0 { 1.0 } else { 2.0 };
                        for &(nu, w) in &spec {
                            for j in 0..2 {
                                v[j] += multiplicity * w[j] / (nu + sp + t);
                            }
                        }
                    }
                    for i in 0..3 {
                        let w = (h * h).max(tau[i])
                            * multiplicity(a, b, c)
                            * (-2.0 * tau[i] * sp).exp()
                            / (3.0 * TAU.powi(4));
                        for j in 0..2 {
                            sums[i][j] += w * v[j];
                        }
                    }
                }
            }
        }
        println!(
            "n={n}: scaled means (tau=0,h²,h) = {:.12?}",
            sums.map(normalized_energy)
        );
    }
}
