// DS-G98w. Check the affine equivalence of the two local auxiliary
// axial actions using a contorsion with all independent slots occupied.
type Tensor = [[[f64; 4]; 4]; 4];
const ETA: [f64; 4] = [1.0, -1.0, -1.0, -1.0];

fn eps(x: [usize; 4]) -> f64 {
    let mut sign = 1.0;
    for j in 0..4 {
        for k in j + 1..4 {
            if x[j] == x[k] {
                return 0.0;
            }
            if x[j] > x[k] {
                sign = -sign;
            }
        }
    }
    sign
}
fn axial(k: &Tensor) -> [f64; 4] {
    std::array::from_fn(|d| {
        let mut val = 0.0;
        for (a, ms) in k.iter().enumerate() {
            for (b, row) in ms.iter().enumerate() {
                for (c, &x) in row.iter().enumerate() {
                    val += eps([a, b, c, d]) * x / 6.0;
                }
            }
        }
        val
    })
}
fn dot(a: [f64; 4], b: [f64; 4]) -> f64 {
    (0..4).map(|i| ETA[i] * a[i] * b[i]).sum()
}
fn action(k: &Tensor, j: [f64; 4], g: f64) -> f64 {
    let mut q = 0.0;
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                q -= ETA[a] * ETA[b] * ETA[c] * (k[a][a][c] * k[b][c][b] - k[b][a][c] * k[a][c][b])
                    / (2.0 * g);
            }
        }
    }
    q - 1.5 * dot(axial(k), j)
}

fn map(k: &Tensor, j: [f64; 4], g: f64, a: f64) -> Tensor {
    let s = axial(k);
    let step: [f64; 4] =
        std::array::from_fn(|i| (g / a).sqrt() * (s[i] + a * j[i] / 4.0) - g * j[i] / 4.0 - s[i]);
    std::array::from_fn(|i| {
        std::array::from_fn(|b| {
            std::array::from_fn(|c| {
                k[i][b][c]
                    + step
                        .iter()
                        .enumerate()
                        .map(|(d, u)| u * eps([i, b, c, d]))
                        .sum::<f64>()
            })
        })
    })
}

fn main() {
    let (g, a) = (4.0, 1.0);
    let mut tensor = [[[0.0; 4]; 4]; 4];
    let mut slot = 1.0;
    for b in &mut tensor {
        for i in 0..4 {
            for j in i + 1..4 {
                b[i][j] = slot / 13.0;
                b[j][i] = -b[i][j];
                slot += 1.0;
            }
        }
    }
    // Use currents of both signs of their Lorentz square.
    for j in [[1.0, 0.25, 0.0, 0.0], [0.25, 1.0, 0.0, 0.0]] {
        let s = axial(&tensor);
        let left = action(&map(&tensor, j, g, a), j, g) + 3.0 * (a - g) * dot(j, j) / 16.0;
        let right = action(&tensor, j, g) - 3.0 * (1.0 / a - 1.0 / g) * dot(s, s);
        let error = (left - right).abs();
        assert!(error < 1e-13);
        println!(
            "current_square={:.6} affine_residual={error:.3e}",
            dot(j, j)
        );
    }

    // Four axial and twenty orthogonal directions give the undamped
    // precision ratio. The affine Jacobian uses the four axial directions.
    println!(
        "determinant={:.15e} jacobian={:.12}",
        256.0 / (g.powi(20) * a.powi(4)),
        (g / a).powi(2)
    );
    println!("n,direct_loss,stiffness_loss");
    for n in [4, 8, 16, 32, 64, 128, 256] {
        let n = f64::from(n);
        let g = 32.0 * n.powi(5);
        let y = 0.25 / (n * n);
        let f = y * y.ln() - 2.0 * (1.0 + y) * y.ln_1p() + (2.0 + y) * (2.0 + y).ln();
        let a = 32.0 * std::f64::consts::PI.powi(2) / (3.0 * n * n * f);
        // Compare centered Euclidean damping rho=1/kappa_curv
        // in the two representations at J_E^2=5/4.
        let r = a / g;
        let direct = 15.0 * g / 128.0;
        let stiff = 15.0 * a * r / (64.0 * (1.0 + r * r));
        println!("{n:.0},{direct:.12e},{stiff:.12e}");
    }
}
