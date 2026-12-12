//! Geometry and indexing shared by the shift and lapse constraints.

/// Totally antisymmetric symbol in three Euclidean spatial directions.
pub fn levi(i: usize, j: usize, k: usize) -> f64 {
    if i == j || i == k || j == k {
        0.0
    } else if (j + 3 - i) % 3 == 1 {
        1.0
    } else {
        -1.0
    }
}

/// The site index is a base-N number with the time digit first.
pub fn forward(site: usize, dir: usize, n: usize) -> usize {
    let place = n.pow(dir as u32);
    if site / place % n + 1 == n {
        site - (n - 1) * place
    } else {
        site + place
    }
}

/// Add the linearized rotation of the (mu,nu) plaquette to one row.
/// The four entries are the two directed edge differences of a curl.
fn face(m: &mut [i32], x: usize, n: usize, mu: usize, nu: usize, a: usize, c: i32) {
    m[12 * forward(x, mu, n) + 3 * nu + a] += c;
    m[12 * x + 3 * nu + a] -= c;
    m[12 * forward(x, nu, n) + 3 * mu + a] -= c;
    m[12 * x + 3 * mu + a] += c;
}

pub fn joint_derivative(n: usize, varying: bool, seed: u32) -> Vec<Vec<i32>> {
    let v = n.pow(4);
    let mut m = vec![vec![0; 12 * v]; 4 * v];
    let mut state = seed;
    for x in 0..v {
        // Use deterministic, positive diagonal coframes with sitewise
        // entries 4, 5 or 6. The unused draws fix the exact archived
        // row-major 3-by-3 array before dropping off-diagonal entries.
        let b = std::array::from_fn::<_, 3, _>(|a| {
            std::array::from_fn::<_, 3, _>(|k| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                if a != k {
                    0
                } else if varying {
                    4 + (state % 3) as i32
                } else {
                    1
                }
            })
        });
        for i in 0..3 {
            for j in 0..3 {
                for k in 0..3 {
                    for (a, coefficients) in b.iter().enumerate() {
                        let term = levi(i, j, k) as i32 * coefficients[k];
                        if term == 0 {
                            continue;
                        }
                        face(&mut m[4 * x + j], x, n, 0, i + 1, a, term);
                        if i < j {
                            face(&mut m[4 * x + 3], x, n, i + 1, j + 1, a, term);
                        }
                    }
                }
            }
        }
    }
    m
}

/// Full rank modulo 101 certifies a real full-row-rank derivative:
/// some maximal integer minor then has nonzero residue modulo 101.
pub fn rank_mod(mut m: Vec<Vec<i32>>) -> usize {
    const P: i32 = 101;
    let mut pivot = 0;
    for col in 0..m[0].len() {
        let Some(i) = (pivot..m.len()).find(|&i| m[i][col].rem_euclid(P) != 0) else {
            continue;
        };
        m.swap(pivot, i);
        let d = m[pivot][col].rem_euclid(P);
        let inverse = (1..P).find(|&j| d * j % P == 1).unwrap();
        for j in pivot + 1..m.len() {
            let factor = (m[j][col] * inverse).rem_euclid(P);
            if factor != 0 {
                for k in col..m[j].len() {
                    m[j][k] = (m[j][k] - factor * m[pivot][k]).rem_euclid(P);
                }
            }
        }
        pivot += 1;
        if pivot == m.len() {
            break;
        }
    }
    pivot
}
