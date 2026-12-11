//! DS-G97i. Algebraic curvature tensor with zero Ricci contraction and a
//! nonzero cubic curvature invariant. All computations are exact integers.

const DIM: usize = 4;
const ETA: [i64; DIM] = [1, -1, -1, -1];
type Curvature = [[[[i64; DIM]; DIM]; DIM]; DIM];

fn curvature(electric: [i64; 3]) -> Curvature {
    assert_eq!(electric.iter().sum::<i64>(), 0);
    let mut r = [[[[0; DIM]; DIM]; DIM]; DIM];
    // Specify one component per unordered bivector. Electric components are
    // R[0,i,0,i], and the spatial components are R[i,j,i,j]. Extend each
    // value by antisymmetry in both index pairs and exchange of the pairs.
    for a in 0..DIM {
        for b in (a + 1)..DIM {
            let value = if a == 0 {
                electric[b - 1]
            } else {
                electric[a - 1] + electric[b - 1]
            };
            r[a][b][a][b] = value;
            r[b][a][a][b] = -value;
            r[a][b][b][a] = -value;
            r[b][a][b][a] = value;
        }
    }
    r
}

fn ricci(r: &Curvature) -> [[i64; DIM]; DIM] {
    // Contract the first and third slots with the Lorentz inverse metric.
    std::array::from_fn(|b| {
        std::array::from_fn(|d| (0..DIM).map(|a| ETA[a] * r[a][b][a][d]).sum())
    })
}

fn mixed(r: &Curvature, a: usize, b: usize, c: usize, d: usize) -> i64 {
    ETA[c] * ETA[d] * r[a][b][c][d]
}

fn cubic(r: &Curvature) -> i64 {
    // Sum ordered Lorentz indices in all three contractions. Each reversed
    // order inside a bivector contributes again, with two signs cancelling.
    let mut total = 0;
    for a in 0..DIM {
        for b in 0..DIM {
            for c in 0..DIM {
                for d in 0..DIM {
                    for e in 0..DIM {
                        for f in 0..DIM {
                            total += mixed(r, a, b, c, d)
                                * mixed(r, c, d, e, f)
                                * mixed(r, e, f, a, b);
                        }
                    }
                }
            }
        }
    }
    total
}

fn main() {
    let reference = curvature([-2, 1, 1]);
    for a in 0..DIM {
        for b in 0..DIM {
            for c in 0..DIM {
                for d in 0..DIM {
                    // The algebraic first Bianchi identity is a cyclic sum
                    // over the last three slots of the lower tensor.
                    assert_eq!(
                        reference[a][b][c][d] + reference[a][c][d][b] + reference[a][d][b][c],
                        0
                    );
                }
            }
        }
    }
    println!("DS-G97i algebraic_bianchi_residual=0");
    println!("scale,ricci_absolute_max,ordered_cubic");
    for scale in [-2i64, -1, 0, 1, 2] {
        let tensor = curvature([-2 * scale, scale, scale]);
        let residual = ricci(&tensor).iter().flatten().map(|x| x.abs()).max().unwrap();
        let ordered_cubic = cubic(&tensor);
        assert_eq!(residual, 0);
        assert_eq!(ordered_cubic, 96 * scale.pow(3));
        println!("{scale},{residual},{ordered_cubic}");
    }
}
