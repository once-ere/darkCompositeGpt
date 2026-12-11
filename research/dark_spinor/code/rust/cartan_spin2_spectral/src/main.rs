type Tensor = [[i64; 4]; 4];

fn tt_basis() -> Vec<Tensor> {
    let mut basis = Vec::new();
    // Momentum points along axis 3. The two diagonal and three off-diagonal
    // tensors span the transverse, traceless subspace at nonzero Euclidean p.
    for i in [1, 2] {
        let mut diagonal = [[0; 4]; 4];
        diagonal[0][0] = 1;
        diagonal[i][i] = -1;
        basis.push(diagonal);
    }
    for (i, j) in [(0, 1), (0, 2), (1, 2)] {
        let mut off_diagonal = [[0; 4]; 4];
        off_diagonal[i][j] = 1;
        off_diagonal[j][i] = 1;
        basis.push(off_diagonal);
    }
    basis
}

fn linear_scalar(momentum: [i64; 4], h: Tensor) -> i64 {
    let square: i64 = momentum.iter().map(|p| p * p).sum();
    let trace: i64 = (0..4).map(|i| h[i][i]).sum();
    let longitudinal: i64 = (0..4)
        .flat_map(|i| (0..4).map(move |j| momentum[i] * momentum[j] * h[i][j]))
        .sum();
    square * trace - longitudinal
}

fn main() {
    let scalars: Vec<_> = tt_basis()
        .into_iter()
        .map(|h| linear_scalar([0, 0, 0, 13], h))
        .collect();
    assert_eq!(scalars, [0; 5]);
    println!("DS-G99l linear_R_on_TT_basis={scalars:?}");
    let planck_squared: f64 = 7.0;
    for a in [-2.0, 2.0] {
        let root = -planck_squared / a;
        let massless_residue = 1.0 / planck_squared;
        let massive_residue = 1.0 / (planck_squared + 2.0 * a * root);
        assert!(massless_residue > 0.0 && massive_residue < 0.0);
        assert_eq!(massless_residue + massive_residue, 0.0);
        assert_eq!(root > 0.0, a < 0.0);
        let test_z = [0.1, 1.0, 10.0, 100.0, 1000.0];
        for z in test_z {
            let direct = 1.0 / (z * (planck_squared + a * z));
            let fractions = massless_residue / z + massive_residue / (z - root);
            assert!((direct - fractions).abs() < 1e-14);
            if a > 0.0 {
                assert!(z * direct < massless_residue);
            }
        }
        println!("DS-G99m coeff={a} pole_z={root} residue_at_zero={massless_residue:.15} other_residue={massive_residue:.15}");
    }
}
