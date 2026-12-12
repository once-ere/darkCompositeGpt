// DS-B99x. Independent axial contact matching in the Lorentz
// Einstein-Cartan convention, with a full contorsion gradient check.
type Tensor = [[[f64; 4]; 4]; 4];
const ETA: [f64; 4] = [1.0, -1.0, -1.0, -1.0];

fn epsilon(ix: [usize; 4]) -> f64 {
    let mut e = 1.0;
    for a in 0..4 {
        for b in a + 1..4 {
            if ix[a] == ix[b] {
                return 0.0;
            }
            if ix[a] > ix[b] {
                e = -e;
            }
        }
    }
    e
}

fn action(k: &Tensor, j: [f64; 4], kappa: f64) -> f64 {
    let mut r = 0.0;
    let mut source = 0.0;
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                r += ETA[a] * ETA[b] * ETA[c] * (k[a][a][c] * k[b][c][b] - k[b][a][c] * k[a][c][b]);
                for (d, &u) in j.iter().enumerate() {
                    source -= epsilon([a, b, c, d]) * k[a][b][c] * ETA[d] * u / 4.0;
                }
            }
        }
    }
    -r / (2.0 * kappa) + source
}

fn stationary(j: [f64; 4], grav: f64, axial: f64) {
    let mut tensor = [[[0.0; 4]; 4]; 4];
    for (a, x) in tensor.iter_mut().enumerate() {
        for (b, row) in x.iter_mut().enumerate() {
            for (c, value) in row.iter_mut().enumerate() {
                *value = -grav / 4.0
                    * j.iter()
                        .enumerate()
                        .map(|(d, &u)| epsilon([a, b, c, d]) * u)
                        .sum::<f64>();
            }
        }
    }

    // All independent lowered contorsion coordinates are varied,
    // including entries outside the totally antisymmetric subspace.
    // The central difference of this quadratic gives its exact gradient
    // before floating-point arithmetic.
    let mut max: f64 = 0.0;
    for a in 0..4 {
        for b in 0..4 {
            for c in b + 1..4 {
                let mut plus = tensor;
                let mut minus = tensor;
                plus[a][b][c] += 1.0;
                plus[a][c][b] -= 1.0;
                minus[a][b][c] -= 1.0;
                minus[a][c][b] += 1.0;
                max = max.max(((action(&plus, j, grav) - action(&minus, j, grav)) / 2.0).abs());
            }
        }
    }
    let j2 = j.iter().zip(ETA).map(|(u, e)| e * u * u).sum::<f64>();
    let bare = action(&tensor, j, grav);
    let matched = bare + 3.0 * (axial - grav) * j2 / 16.0;
    assert!(max < 1e-13 && (matched - 3.0 * axial * j2 / 16.0).abs() < 1e-13);
    println!("current_squared={j2:.6} gradient={max:.3e} matched_contact={matched:.12}");
}

fn loop_shape(y: f64) -> f64 {
    y * y.ln() - 2.0 * (1.0 + y) * y.ln_1p() + (2.0 + y) * (2.0 + y).ln()
}

fn main() {
    stationary([1.0, 0.25, 0.0, 0.0], 3.0, 0.4);
    stationary([0.25, 1.0, 0.0, 0.0], 3.0, 0.4);
    println!("n,kappa_curvature,kappa_axial,relative_residual");
    for n in [4, 8, 16, 32, 64, 128, 256] {
        let n = f64::from(n);
        let grav = 32.0 * n.powi(5);
        let ax = 32.0 * std::f64::consts::PI.powi(2) / (3.0 * n * n * loop_shape(0.25 / (n * n)));
        println!("{n:.0},{grav:.12e},{ax:.12e},{:.12e}", ax / grav);
    }
}
