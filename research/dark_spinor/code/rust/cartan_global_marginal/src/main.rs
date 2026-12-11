// DS-G99y and DS-G99z. Exact finite matrices and positive-damping probes.
type Matrix = [[i64; 3]; 3];

fn trace(x: Matrix) -> i64 {
    (0..3).map(|i| x[i][i]).sum()
}

fn adjugate(x: Matrix) -> Matrix {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            x[(j + 1) % 3][(i + 1) % 3] * x[(j + 2) % 3][(i + 2) % 3]
                - x[(j + 1) % 3][(i + 2) % 3] * x[(j + 2) % 3][(i + 1) % 3]
        })
    })
}

fn determinant(x: Matrix) -> i64 {
    let adj = adjugate(x);
    (0..3).map(|j| x[0][j] * adj[j][0]).sum()
}

fn diagonal_shift(mut x: Matrix, shift: i64) -> Matrix {
    for (i, row) in x.iter_mut().enumerate() {
        row[i] += shift;
    }
    x
}

fn multiply(a: Matrix, b: Matrix) -> Matrix {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum())
    })
}

fn rank(x: Matrix) -> usize {
    if determinant(x) != 0 {
        3
    } else if adjugate(x) != [[0; 3]; 3] {
        2
    } else if x != [[0; 3]; 3] {
        1
    } else {
        0
    }
}

fn wedge_norm_squared(a: Matrix, b: Matrix) -> i64 {
    let a: Vec<_> = a.into_iter().flatten().collect();
    let b: Vec<_> = b.into_iter().flatten().collect();
    let mut total = 0;
    for i in 0..9 {
        for j in i + 1..9 {
            total += (a[i] * b[j] - a[j] * b[i]).pow(2);
        }
    }
    total
}

fn main() {
    let shear = [[1, 2, -1], [0, 1, 1], [0, 0, 1]];
    let inverse = adjugate(shear);
    for (name, base, expected_rank) in [
        ("distinct", [[2, 0, 0], [0, 1, 0], [0, 0, -1]], 2),
        ("singular", [[0, 0, 0], [0, 1, 0], [0, 0, -1]], 2),
        ("jordan_plus", [[1, 1, 0], [0, 1, 0], [0, 0, -1]], 2),
        ("jordan_minus", [[-1, 1, 0], [0, -1, 0], [0, 0, 1]], 2),
        ("rank_one_plus", [[1, 0, 0], [0, 1, 0], [0, 0, -1]], 1),
        ("rank_one_minus", [[-1, 0, 0], [0, -1, 0], [0, 0, 1]], 1),
    ] {
        let x = multiply(multiply(shear, base), inverse);
        let adj = adjugate(x);
        let c = diagonal_shift(adj, 1);
        let t = trace(x);
        let d = determinant(x);
        let l = diagonal_shift(x.map(|row| row.map(|v| -v)), t);
        let transversality = wedge_norm_squared(c, l);
        assert_eq!(t + d, 0);
        assert_eq!(trace(adj), -1);
        assert_eq!(rank(c), expected_rank);
        assert_eq!(multiply(c, x), diagonal_shift(x, d));
        assert_eq!(transversality > 0, expected_rank == 2);
        println!("DS-G99y {name}: rank={} wedge2={transversality}", rank(c));
    }

    // A change in positive soft damping leaves the log coefficient
    // unchanged and shifts the finite constant by -2 ln(factor).
    for factor in [0.5, 1.0, 3.0] {
        let eps: f64 = 1e-7;
        let raw = 2.0 * (1.0 / (factor * eps)).asinh();
        let finite = raw - 2.0 * (2.0 / eps).ln();
        assert!((finite + 2.0 * factor.ln()).abs() < 1e-12);
        println!("DS-G99z damping_scale={factor:.1} log_subtracted={finite:.12}");
    }

    // A rational Lorentz boost with cosh=5/4 and sinh=3/4 conjugates
    // diag(1,0) to the matrix given here with common denominator 16.
    let boosted_numerator = [25_i64, -15, 15, -9];
    let frobenius_numerator: i64 = boosted_numerator.iter().map(|a| a * a).sum();
    assert_eq!(frobenius_numerator, 1156);
    println!("DS-G99z boost_norm_squared={frobenius_numerator}/256 original=1");
}
