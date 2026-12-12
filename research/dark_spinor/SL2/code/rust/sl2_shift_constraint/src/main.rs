//! DS-G98f. Check the exact coframe shift coefficient and the rank of
//! its linearization on a periodic four-dimensional lattice.

const PAIRS: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];

fn levi(i: usize, j: usize, k: usize) -> f64 {
    if i == j || i == k || j == k {
        0.0
    } else if (j + 3 - i) % 3 == 1 {
        1.0
    } else {
        -1.0
    }
}

/// Complementary 2-by-2 minor, retaining the sign of the deleted
/// row and column pairs. It remains a polynomial even at det E=0.
fn minor(e: &[[f64; 4]; 4], rows: (usize, usize), cols: (usize, usize)) -> f64 {
    let row: Vec<_> = (0..4).filter(|&i| i != rows.0 && i != rows.1).collect();
    let col: Vec<_> = (0..4).filter(|&i| i != cols.0 && i != cols.1).collect();
    let sign = if (rows.0 + rows.1 + cols.0 + cols.1) % 2 == 0 {
        1.0
    } else {
        -1.0
    };
    sign * (e[row[0]][col[0]] * e[row[1]][col[1]] - e[row[0]][col[1]] * e[row[1]][col[0]])
}

/// Test the full sum of six plaquettes against the explicitly derived
/// shift coefficient. The deterministic data include off-diagonal B.
fn check_minor() {
    let e = [
        [1.3, 0.2, -0.4, 0.7],
        [0., 1.1, 0.2, 0.3],
        [0., 0.1, 0.95, -0.1],
        [0., -0.2, 0.05, 1.2],
    ];
    let curv: [[f64; 6]; 6] =
        std::array::from_fn(|i| std::array::from_fn(|j| ((1 + 7 * i + 2 * j) as f64).sin()));
    let full = |e: &[[f64; 4]; 4]| -> f64 {
        PAIRS
            .iter()
            .enumerate()
            .map(|(p, &cols)| {
                PAIRS
                    .iter()
                    .enumerate()
                    .map(|(a, &rows)| curv[p][a] * minor(e, rows, cols))
                    .sum::<f64>()
            })
            .sum()
    };
    let mut zero = e;
    zero[0][1..].fill(0.0);
    let mut coefficients = [0.0; 3];
    for (j, coefficient) in coefficients.iter_mut().enumerate() {
        for i in 0..3 {
            let rho = [curv[i][5], -curv[i][4], curv[i][3]];
            for k in 0..3 {
                let dot: f64 = (0..3).map(|l| rho[l] * e[l + 1][k + 1]).sum();
                *coefficient += levi(i, j, k) * dot;
            }
        }
        let mut chosen = zero;
        chosen[0][j + 1] = 1.0;
        assert!((full(&chosen) - full(&zero) - *coefficient).abs() < 2e-15);
    }
    let shift_contribution: f64 = (0..3).map(|j| coefficients[j] * e[0][j + 1]).sum();
    assert!((full(&e) - full(&zero) - shift_contribution).abs() < 2e-15);
    println!("coframe shift coefficient: {coefficients:.12?}");
}

/// The site index is a base-N number with the time digit first.
fn forward(site: usize, dir: usize, n: usize) -> usize {
    let place = n.pow(dir as u32);
    if site / place % n + 1 == n {
        site - (n - 1) * place
    } else {
        site + place
    }
}

/// Build the full real-space derivative from all rotation components.
/// One component of rho_i is proportional to the discrete curl on
/// the time-space face. The common proportionality is divided out.
fn jacobian(n: usize, varying: bool) -> Vec<Vec<f64>> {
    let volume = n.pow(4);
    let mut m = vec![vec![0.0; 12 * volume]; 3 * volume];
    for x in 0..volume {
        let diag = if varying && x % n == 1 {
            [1., 2., 3.]
        } else {
            [1.; 3]
        };
        for j in 0..3 {
            for i in 0..3 {
                for k in 0..3 {
                    let a = levi(i, j, k) * diag[k];
                    let row = &mut m[3 * x + j];
                    row[12 * forward(x, 0, n) + 3 * (i + 1) + k] += a;
                    row[12 * x + 3 * (i + 1) + k] -= a;
                    row[12 * forward(x, i + 1, n) + k] -= a;
                    row[12 * x + k] += a;
                }
            }
        }
    }
    m
}

/// Gaussian elimination with pivot search. The small matrices have
/// integer entries and the nonzero pivots stay well above tolerance.
fn rank(mut m: Vec<Vec<f64>>) -> usize {
    let mut pivot = 0;
    for col in 0..m[0].len() {
        let Some(best) =
            (pivot..m.len()).max_by(|&i, &j| m[i][col].abs().total_cmp(&m[j][col].abs()))
        else {
            break;
        };
        if m[best][col].abs() < 1e-10 {
            continue;
        }
        m.swap(pivot, best);
        for i in pivot + 1..m.len() {
            let factor = m[i][col] / m[pivot][col];
            if factor == 0.0 {
                continue;
            }
            for j in col..m[i].len() {
                m[i][j] -= factor * m[pivot][j];
            }
        }
        pivot += 1;
    }
    pivot
}

fn main() {
    check_minor();
    for n in [2_usize, 3] {
        let flat = rank(jacobian(n, false));
        let varying = rank(jacobian(n, true));
        assert_eq!(flat, 3 * n.pow(4) - n.pow(3) - 2);
        assert_eq!(varying, 3 * n.pow(4));
        println!("N={n}, constant coframe rank={flat}, varying coframe rank={varying}");
    }
    println!("linear_size,constant_rank_fraction,varying_rank_fraction");
    for n in 2_usize..=16 {
        let m = 3 * n.pow(4);
        println!("{n},{:.12},1.0", (m - n.pow(3) - 2) as f64 / m as f64);
    }
}
