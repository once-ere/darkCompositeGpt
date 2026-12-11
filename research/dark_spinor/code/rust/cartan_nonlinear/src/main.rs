type Coframe = [[i128; 4]; 3];
const PAIRS: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];

fn area(e: Coframe, f: Coframe) -> [i128; 18] {
    std::array::from_fn(|row| {
        let i = row / 6;
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        let (a, b) = PAIRS[row % 6];
        e[j][a] * e[k][b] - e[j][b] * e[k][a] - f[j][a] * f[k][b] + f[j][b] * f[k][a]
    })
}

fn jacobian(e: Coframe, f: Coframe) -> [[i128; 24]; 18] {
    // Each area is affine in any one coframe component, so an exact
    // unit increment computes that column of the derivative.
    let origin = area(e, f);
    let mut matrix = [[0; 24]; 18];
    for col in 0..24 {
        let (mut es, mut fs) = (e, f);
        if col < 12 {
            es[col / 4][col % 4] += 1;
        } else {
            fs[(col - 12) / 4][col % 4] += 1;
        }
        let perturbed = area(es, fs);
        for row in 0..18 {
            matrix[row][col] = perturbed[row] - origin[row];
        }
    }
    matrix
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs()
}

// Fraction-free elimination with row GCD normalization. The rank is exact.
fn rank(mut m: [[i128; 24]; 18]) -> usize {
    let mut r = 0;
    for c in 0..24 {
        let Some(p) = (r..18).find(|&i| m[i][c] != 0) else {
            continue;
        };
        m.swap(r, p);
        for i in r + 1..18 {
            if m[i][c] == 0 {
                continue;
            }
            let (a, b) = (m[r][c], m[i][c]);
            for j in c..24 {
                m[i][j] = a * m[i][j] - b * m[r][j];
            }
            let common = m[i][c..].iter().copied().fold(0, gcd);
            if common > 1 {
                for x in &mut m[i][c..] {
                    *x /= common;
                }
            }
        }
        r += 1;
        if r == 18 {
            break;
        }
    }
    r
}

fn main() {
    let e = [[0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]];
    println!("case,kinetic_jacobian_rank");
    for (name, f, expected) in [
        ("zero", [[0; 4]; 3], 12),
        ("aligned", [[0, 2, 0, 0], [0, 0, 2, 0], [0, 0, 0, 2]], 12),
        (
            "spatial_split",
            [[0, 1, 0, 0], [0, 0, 2, 0], [0, 0, 0, 3]],
            15,
        ),
        ("general", [[1, 2, 0, 1], [2, 0, 3, 0], [1, 1, 1, 2]], 18),
    ] {
        let matrix = jacobian(e, f);
        if name == "zero" {
            assert!(matrix.iter().all(|row| row[12..].iter().all(|&x| x == 0)));
        }
        let actual = rank(matrix);
        println!("{name},{actual}");
        assert_eq!(actual, expected);
    }
    // Ranks on an arbitrarily small ray approaching the zero-field branch.
    // An overall rational scale of f only rescales its twelve columns.
    let general = [[1, 2, 0, 1], [2, 0, 3, 0], [1, 1, 1, 2]];
    let matrix = jacobian(e, general);
    for divisor in [2, 16, 64] {
        let scaled = std::array::from_fn(|row| {
            std::array::from_fn(|col| {
                if col < 12 {
                    divisor * matrix[row][col]
                } else {
                    matrix[row][col]
                }
            })
        });
        let r = rank(scaled);
        assert_eq!(r, 18);
        println!("general_over_{divisor},{r}");
    }
}
