// DS-G97e. General (24-parameter) contorsion at one orthonormal frame.
type Contorsion = [[[f64; 4]; 4]; 4];
const ETA: [f64; 4] = [1.0, -1.0, -1.0, -1.0];

fn epsilon(indices: [usize; 4]) -> f64 {
    let mut sign = 1.0;
    for i in 0..4 {
        for j in i + 1..4 {
            if indices[i] == indices[j] {
                return 0.0;
            }
            if indices[i] > indices[j] {
                sign = -sign;
            }
        }
    }
    sign
}

fn action(k: &Contorsion, j5: [f64; 4]) -> f64 {
    // K[a][b][c] has all lower indices, with derivative slot first.
    // R_phys is minus the usual spin-curvature commutator contraction.
    let mut r_commutator = 0.0;
    let mut dirac_source = 0.0;
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                r_commutator +=
                    ETA[a] * ETA[b] * ETA[c] * (k[a][a][c] * k[b][c][b] - k[b][a][c] * k[a][c][b]);
                for d in 0..4 {
                    dirac_source -= epsilon([a, b, c, d]) * k[a][b][c] * ETA[d] * j5[d] / 4.0;
                }
            }
        }
    }
    // Set kappa_grav=1 in the independently normalized test.
    -0.5 * r_commutator + dirac_source
}

fn antisymmetric_entry(k: &mut Contorsion, [a, b, c]: [usize; 3], amount: f64) {
    k[a][b][c] += amount;
    k[a][c][b] -= amount;
}

fn check_hessian() -> f64 {
    let mut slots = Vec::new();
    for a in 0..4 {
        for b in 0..4 {
            for c in b + 1..4 {
                slots.push([a, b, c]);
            }
        }
    }
    let mut hessian = [[0.0_f64; 24]; 24];
    let zero = [[[0.0; 4]; 4]; 4];
    for (i, &first) in slots.iter().enumerate() {
        for (j, &second) in slots.iter().enumerate() {
            let mut u = zero;
            let mut v = zero;
            antisymmetric_entry(&mut u, first, 1.0);
            antisymmetric_entry(&mut v, second, 1.0);
            let mut total = u;
            antisymmetric_entry(&mut total, second, 1.0);
            hessian[i][j] = action(&total, [0.0; 4]) - action(&u, [0.0; 4]) - action(&v, [0.0; 4]);
        }
    }
    let mut det = 1.0;
    for column in 0..24 {
        let pivot = (column..24)
            .max_by(|&i, &j| {
                hessian[i][column]
                    .abs()
                    .total_cmp(&hessian[j][column].abs())
            })
            .unwrap();
        if pivot != column {
            hessian.swap(pivot, column);
            det = -det;
        }
        let diagonal = hessian[column][column];
        assert!(diagonal.abs() > 1e-12);
        det *= diagonal;
        for row in column + 1..24 {
            let ratio = hessian[row][column] / diagonal;
            for col in column + 1..24 {
                hessian[row][col] -= ratio * hessian[column][col];
            }
        }
    }
    det
}

fn main() {
    let det = check_hessian();
    println!("DS-G97e Hessian_dimension=24 determinant={det:.8}");
    for j5 in [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 2.0, 0.0, 0.0],
        [2.0, -1.0, 3.0, 2.5],
    ] {
        let k = std::array::from_fn(|a| {
            std::array::from_fn(|b| {
                std::array::from_fn(|c| {
                    -(0..4).map(|d| epsilon([a, b, c, d]) * j5[d]).sum::<f64>() / 4.0
                })
            })
        });
        let mut residual: f64 = 0.0;
        for a in 0..4 {
            for b in 0..4 {
                for c in b + 1..4 {
                    let mut plus = k;
                    let mut minus = k;
                    antisymmetric_entry(&mut plus, [a, b, c], 1.0);
                    antisymmetric_entry(&mut minus, [a, b, c], -1.0);
                    residual = residual.max(((action(&plus, j5) - action(&minus, j5)) / 2.0).abs());
                }
            }
        }
        let norm: f64 = (0..4).map(|i| ETA[i] * j5[i] * j5[i]).sum();
        let effective = action(&k, j5);
        assert!(residual < 1e-12 && (effective - 3.0 * norm / 16.0).abs() < 1e-12);
        println!("DS-G97e J2={norm:.8} stationary_residual={residual:.3e} contact={effective:.8}");
    }
}
