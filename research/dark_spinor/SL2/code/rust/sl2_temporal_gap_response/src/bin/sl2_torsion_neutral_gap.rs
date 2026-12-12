//! DS-B99m. Exact Clifford exchange of the Einstein–Cartan axial
//! contact and the flat, singlet pseudoscalar saddle.

use std::f64::consts::PI;

type Z = [i32; 2];
type M = [[Z; 4]; 4];

fn times(a: Z, b: Z) -> Z {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

fn matrix_times(a: M, b: M) -> M {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let mut sum = [0; 2];
            for k in 0..4 {
                let t = times(a[i][k], b[k][j]);
                sum[0] += t[0];
                sum[1] += t[1];
            }
            sum
        })
    })
}

/// Dirac representation in signature (+---). Compare every complex
/// tensor entry before the extra minus from Grassmann exchange.
fn verify_exchange() {
    let i = [0, 1];
    let one = [1, 0];
    let zero = [0, 0];
    let id: M = std::array::from_fn(|a| std::array::from_fn(|b| if a == b { one } else { zero }));
    let sigma = [
        [[zero, one], [one, zero]],
        [[zero, [0, -1]], [i, zero]],
        [[one, zero], [zero, [-1, 0]]],
    ];
    let mut gamma = [[[zero; 4]; 4]; 4];
    for a in 0..4 {
        gamma[0][a][a] = [if a < 2 { 1 } else { -1 }, 0];
    }
    for k in 0..3 {
        for a in 0..2 {
            for b in 0..2 {
                gamma[k + 1][a][b + 2] = sigma[k][a][b];
                gamma[k + 1][a + 2][b] = times([-1, 0], sigma[k][a][b]);
            }
        }
    }
    let product = gamma.into_iter().fold(id, matrix_times);
    let gamma5 = product.map(|row| row.map(|z| times(i, z)));
    let pseudo = gamma5.map(|row| row.map(|z| times(i, z)));
    let axial = gamma.map(|g| matrix_times(g, gamma5));
    let metric = [1, -1, -1, -1];
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                for d in 0..4 {
                    let mut residual = times(id[a][d], id[c][b]).map(|z| 2 * z);
                    let scalar = times(pseudo[a][d], pseudo[c][b]);
                    for n in 0..2 {
                        residual[n] += 2 * scalar[n];
                    }
                    for mu in 0..4 {
                        let direct = times(axial[mu][a][b], axial[mu][c][d]);
                        let vector = times(gamma[mu][a][d], gamma[mu][c][b]);
                        let exchange = times(axial[mu][a][d], axial[mu][c][b]);
                        for n in 0..2 {
                            residual[n] += metric[mu] * (2 * direct[n] + vector[n] + exchange[n]);
                        }
                    }
                    assert_eq!(residual, [0, 0]);
                }
            }
        }
    }
    println!("Axial exchange tensor: all 256 components agree.");
}

fn xlog(x: f64) -> f64 {
    if x == 0. {
        0.
    } else {
        x * x.ln()
    }
}

/// Dimensionless Pauli–Villars moment after all angular integrals.
fn loop_shape(y: f64) -> f64 {
    xlog(y) - 2.0 * xlog(y + 1.0) + xlog(y + 2.0)
}

/// Solve for |Delta|/Lambda at a given ratio to critical coupling.
fn gap(ratio: f64) -> f64 {
    if ratio <= 1.0 {
        return 0.0;
    }
    let target = 2.0 * 2.0_f64.ln() / ratio;
    let (mut a, mut b) = (0.0, 4.0 * ratio);
    assert!(loop_shape(b) < target);
    for _ in 0..70 {
        let mid = (a + b) / 2.0;
        if loop_shape(mid) > target {
            a = mid;
        } else {
            b = mid;
        }
    }
    ((a + b) / 2.0).sqrt()
}

fn main() {
    verify_exchange();
    let critical = 16.0 * PI * PI / (3.0 * 2.0_f64.ln());
    println!("critical kappa times cutoff squared: {critical:.12}");
    println!(
        "critical cutoff in Planck units: {:.12}",
        (critical / (8.0 * PI)).sqrt()
    );
    for ratio in [1.01, 1.1, 1.5, 2.0, 3.0] {
        println!("ratio {ratio:.4}, gap/cutoff {:.12}", gap(ratio));
    }
    println!("coupling_ratio,gap_over_cutoff");
    for i in 0..=100 {
        let r = 0.8 + 2.2 * f64::from(i) / 100.0;
        println!("{r:.8},{:.12}", gap(r));
    }
}
