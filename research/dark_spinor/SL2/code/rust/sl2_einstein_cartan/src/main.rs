// DS-G97e. General (24-parameter) contorsion at one orthonormal frame.
// Contorsion is the difference of the independent and torsion-free spin
// connections. Store all lower frame components K[a,b,c], antisymmetric in
// the last two indices.
type Contorsion = [[[f64; 4]; 4]; 4];
const ETA: [f64; 4] = [1.0, -1.0, -1.0, -1.0];

// The alternating symbol has value +1 on (0,1,2,3), changes sign under each
// interchange and vanishes whenever two indices coincide.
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

type Hessian = [[f64; 24]; 24];

fn independent_slots() -> Vec<[usize; 3]> {
    let mut slots = Vec::new();
    for a in 0..4 {
        for b in 0..4 {
            for c in b + 1..4 {
                slots.push([a, b, c]);
            }
        }
    }
    slots
}

// For a quadratic action, A(u+v)-A(u)-A(v) is exactly the Hessian bilinear
// form on the two coordinate directions. Evaluate it at zero axial current.
fn contorsion_hessian(slots: &[[usize; 3]]) -> Hessian {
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
    hessian
}

// Eliminate with partial pivoting, keeping the sign of row interchanges. A
// nonzero determinant tests uniqueness of the stationary connection at fixed
// current.
fn hessian_determinant(mut hessian: Hessian) -> f64 {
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

fn multiply(a: &Hessian, b: &Hessian) -> Hessian {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..24).map(|k| a[i][k] * b[k][j]).sum()))
}

// Use the Lagrange polynomials in H for its four distinct eigenvalues at
// kappa_grav=1. Multiplication by H and the traces below verify the proposed
// eigenspaces and their dimensions.
fn projectors(hessian: &Hessian) -> [(f64, Hessian); 4] {
    let roots = [-2.0, -1.0, 1.0, 2.0];
    roots.map(|root| {
        let mut projection: Hessian =
            std::array::from_fn(|i| std::array::from_fn(|j| if i == j { 1.0 } else { 0.0 }));
        for other in roots.into_iter().filter(|&other| other != root) {
            let factor = std::array::from_fn(|i| {
                std::array::from_fn(|j| {
                    let shift = if i == j { other } else { 0.0 };
                    (hessian[i][j] - shift) / (root - other)
                })
            });
            projection = multiply(&projection, &factor);
        }
        (root, projection)
    })
}

// Subtract the current-free action at each coordinate vector to extract the
// coefficient of the linear axial-current source.
fn source_vector(slots: &[[usize; 3]], current: [f64; 4]) -> [f64; 24] {
    std::array::from_fn(|i| {
        let mut basis = [[[0.0; 4]; 4]; 4];
        antisymmetric_entry(&mut basis, slots[i], 1.0);
        action(&basis, current) - action(&basis, [0.0; 4])
    })
}

// For cell volume factor s and damping epsilon, the inverse Gaussian
// precision on eigenvalue h is 1/(2 epsilon - i s h). Accumulate the real
// part of the log ratio and the phase separately.
fn logarithm_of_ratio(
    spectrum: &[(f64, Hessian); 4],
    source: [f64; 24],
    cell_factor: f64,
    damping: f64,
) -> (f64, f64) {
    let mut log_modulus = 0.0;
    let mut phase = 0.0;
    for (eigenvalue, projection) in spectrum {
        let length_squared: f64 = source
            .iter()
            .enumerate()
            .map(|(i, &u)| {
                u * source
                    .iter()
                    .enumerate()
                    .map(|(j, &v)| projection[i][j] * v)
                    .sum::<f64>()
            })
            .sum();
        let frequency = cell_factor * eigenvalue;
        let coefficient = -0.5 * cell_factor.powi(2) * length_squared
            / ((2.0 * damping).powi(2) + frequency.powi(2));
        log_modulus += coefficient * 2.0 * damping;
        phase += coefficient * frequency;
    }
    (log_modulus, phase)
}

fn gaussian_check(hessian: &Hessian, slots: &[[usize; 3]]) {
    let spectrum = projectors(hessian);
    let expected_multiplicities = [4.0, 8.0, 8.0, 4.0];
    for ((root, projector), expected) in spectrum.iter().zip(expected_multiplicities) {
        let trace: f64 = (0..24).map(|i| projector[i][i]).sum();
        assert!((trace - expected).abs() < 1e-12);
        let product = multiply(hessian, projector);
        for i in 0..24 {
            for j in 0..24 {
                assert!((product[i][j] - root * projector[i][j]).abs() < 1e-12);
            }
        }
    }
    let current = [2.0, -1.0, 3.0, 2.5];
    let source = source_vector(slots, current);
    let (modulus, phase) = logarithm_of_ratio(&spectrum, source, 0.7, 0.0);
    let expected = 0.7 * 3.0 / 16.0 * (4.0 - 1.0 - 9.0 - 6.25);
    assert!(modulus.abs() < 1e-12 && (phase - expected).abs() < 1e-12);
    println!("DS-G97g multiplicities=4,8,8,4 signature=12,12 phase={phase:.12}");

    // The coframe density and timelike current vary with one coordinate.
    // The other three coordinates supply the factor L^3 for each layer.
    println!("cells_per_axis,log_modulus,phase,continuum_phase");
    let mut previous_error = f64::INFINITY;
    for cells in [4, 8, 16, 32, 64] {
        let spacing = 1.0 / f64::from(cells);
        let repeat = f64::from(cells).powi(3);
        let mut log_modulus = 0.0;
        let mut phase = 0.0;
        for i in 0..cells {
            let x = (f64::from(i) + 0.5) * spacing;
            let volume = 1.0 + x;
            let s = spacing.powi(4) * volume;
            let j = source_vector(slots, [1.0 + x, 0.0, 0.0, 0.0]);
            let result = logarithm_of_ratio(&spectrum, j, s, s * spacing.powi(2));
            log_modulus += repeat * result.0;
            phase += repeat * result.1;
        }
        let exact = 45.0 / 64.0;
        let error = log_modulus.abs().max((phase - exact).abs());
        assert!(error < previous_error && error < 2.0 * spacing.powi(2));
        previous_error = error;
        println!("{cells},{log_modulus:.12},{phase:.12},{exact:.12}");
    }
}

fn main() {
    let slots = independent_slots();
    let hessian = contorsion_hessian(&slots);
    if std::env::args().nth(1).as_deref() == Some("--gaussian") {
        gaussian_check(&hessian, &slots);
        return;
    }
    let det = hessian_determinant(hessian);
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
        // A centered unit step gives the exact derivative of a quadratic
        // polynomial. Perturb each independent antisymmetric slot to test
        // the proposed stationary point.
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
