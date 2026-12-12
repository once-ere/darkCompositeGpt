//! DS-G98i. Scaled normal derivative of the curvature coordinates
//! along the flat periodic family with a common temporal boost.

use sl2_shift_constraint::{forward, levi, rank_mod};

/// Insert one algebra component of the right-translated face derivative.
fn face(row: &mut [f64], x: usize, n: usize, dirs: (usize, usize), a: usize, base: f64, adv: f64) {
    let (mu, nu) = dirs;
    row[24 * x + 6 * mu + a] += base;
    row[24 * forward(x, nu, n) + 6 * mu + a] -= base;
    row[24 * x + 6 * nu + a] -= base;
    row[24 * forward(x, mu, n) + 6 * nu + a] += adv;
}

/// Rows are tG_1,tG_2,tG_3,H,A+B_1 G_1 with t=exp(-r).
/// Their coefficients remain finite at t=0.
fn scaled_matrix(n: usize, t: f64) -> Vec<Vec<f64>> {
    let v = n.pow(4);
    let mut state = 27_u32;
    let mut rows = vec![vec![0.; 24 * v]; 5 * v];
    for x in 0..v {
        let mut b = [0.; 3];
        for j in 0..9 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            if j % 4 == 0 {
                b[j / 4] = f64::from(4 + state % 3);
            }
        }
        for i in 0..3 {
            for j in 0..3 {
                for (k, &bk) in b.iter().enumerate() {
                    let z = levi(i, j, k) * bk;
                    if z == 0. {
                        continue;
                    }
                    let g = &mut rows[5 * x + j];
                    let cosine = if k == 0 { t } else { (1. + t * t) / 2. };
                    face(g, x, n, (0, i + 1), k + 3, t * z, cosine * z);
                    // The growing directions are K2+J3 and K3-J2.
                    if k > 0 {
                        let (a, sign) = if k == 1 { (2, -1.) } else { (1, 1.) };
                        g[24 * forward(x, 0, n) + 6 * (i + 1) + a] += sign * z * (1. - t * t) / 2.;
                    }
                    if i < j {
                        face(&mut rows[5 * x + 3], x, n, (i + 1, j + 1), k + 3, z, z);
                    }
                }
            }
        }
        let a = &mut rows[5 * x + 4];
        // K1 is neutral. K2-J3 and K3+J2 are contracting.
        face(a, x, n, (0, 1), 0, b[1] * b[2], b[1] * b[2]);
        face(a, x, n, (0, 2), 1, b[0] * b[2], t * b[0] * b[2]);
        face(a, x, n, (0, 2), 5, -b[0] * b[2], -t * b[0] * b[2]);
        face(a, x, n, (0, 3), 2, b[0] * b[1], t * b[0] * b[1]);
        face(a, x, n, (0, 3), 4, b[0] * b[1], t * b[0] * b[1]);
    }
    rows
}

/// The log of the normal Jacobian is half the log determinant of
/// the row Gram matrix. Sum the log Cholesky pivots to avoid overflow.
fn log_normal_jacobian(m: &[Vec<f64>]) -> f64 {
    let n = m.len();
    let mut l = vec![vec![0.; n]; n];
    let mut log = 0.;
    for i in 0..n {
        for j in 0..=i {
            let gram = m[i].iter().zip(&m[j]).map(|(&x, &y)| x * y).sum::<f64>();
            let d = gram - (0..j).map(|k| l[i][k] * l[j][k]).sum::<f64>();
            if i == j {
                assert!(d > 0.);
                l[i][j] = d.sqrt();
                log += l[i][j].ln();
            } else {
                l[i][j] = d / l[j][j];
            }
        }
    }
    log
}

fn main() {
    for n in [2_usize, 3] {
        // At t=0 twice the matrix has integer entries.
        let limit = scaled_matrix(n, 0.);
        let integer: Vec<Vec<i32>> = limit
            .iter()
            .map(|row| row.iter().map(|&x| (2. * x) as i32).collect())
            .collect();
        let rank = rank_mod(integer);
        assert_eq!(rank, 5 * n.pow(4));
        println!("N={n}, limiting rank={rank}");
    }
    let n = 2;
    let limit = log_normal_jacobian(&scaled_matrix(n, 0.));
    println!("log limiting rescaled Jacobian: {limit:.12}");
    println!("rapidity,log_rescaled_jacobian,limiting_log");
    for j in 0..=32 {
        let r = f64::from(j) / 4.;
        println!(
            "{r:.8},{:.12},{limit:.12}",
            log_normal_jacobian(&scaled_matrix(n, (-r).exp()))
        );
    }
}
