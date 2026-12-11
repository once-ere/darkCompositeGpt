//! DS-G97s. Evaluate the variance of the SL(2,C) plaquette phase with all
//! links and time-gauge coframes integrated. See BUILD_INSTRUCTIONS.md.

/// Return the sums of squared boost and rotation coefficients and the sum
/// of squared net coefficients at the four links leaving a site.
fn contractions(e: [[f64; 4]; 4]) -> [f64; 3] {
    let mut totals = [0.0; 3];
    let mut edge = [[0.0; 3]; 4];
    for mu in 0..4 {
        for nu in mu + 1..4 {
            let columns: Vec<_> = (0..4).filter(|&j| j != mu && j != nu).collect();
            for a in 0..4 {
                for b in a + 1..4 {
                    let rows: Vec<_> = (0..4).filter(|&i| i != a && i != b).collect();
                    // Jacobi's complementary-minor identity cancels det(E)
                    // in the wedge of two inverse-coframe entries.
                    let sign = if (mu + nu + a + b) % 2 == 0 {
                        1.0
                    } else {
                        -1.0
                    };
                    let c = sign
                        * (e[rows[0]][columns[0]] * e[rows[1]][columns[1]]
                            - e[rows[0]][columns[1]] * e[rows[1]][columns[0]]);
                    if a == 0 {
                        totals[0] += c * c;
                        edge[mu][b - 1] += c;
                        edge[nu][b - 1] -= c;
                    } else {
                        totals[1] += c * c;
                    }
                }
            }
        }
    }
    totals[2] = edge.iter().flatten().map(|c| c * c).sum();
    totals
}

/// Each squared contraction is of degree at most two in each independent
/// entry. The two nodes reproduce the first two moments of U[-0.1, 0.1].
fn coframe_average() -> [f64; 3] {
    let nodes = 1usize << 13;
    let mut totals = [0.0; 3];
    for mask in 0..nodes {
        let mut e = [[0.0; 4]; 4];
        let mut index = 0;
        for (i, row) in e.iter_mut().enumerate() {
            for (j, entry) in row.iter_mut().enumerate() {
                if i == 0 || j != 0 {
                    let sign = if (mask >> index) & 1 == 0 { -1.0 } else { 1.0 };
                    *entry = f64::from(i == j) + sign * 0.1 / 3.0_f64.sqrt();
                    index += 1;
                }
            }
        }
        for (total, value) in totals.iter_mut().zip(contractions(e)) {
            *total += value / nodes as f64;
        }
    }
    totals
}

/// Integrate the scaled moments epsilon E[cosh(r)] and
/// epsilon^2 E[sinh(r)^2]. Set epsilon cosh(r) = epsilon + t^2 to
/// remove the square-root behavior at the lower integration endpoint.
fn radial(epsilon: f64, cells: usize) -> (f64, f64) {
    let step = 8.0 / cells as f64;
    let (mut norm, mut first, mut second) = (0.0, 0.0, 0.0);
    for i in 0..cells {
        let t = (i as f64 + 0.5) * step;
        let y = epsilon + t * t;
        let rho = 2.0 * t * t * (2.0 * epsilon + t * t).sqrt() * (-y).exp();
        norm += rho;
        first += rho * y;
        second += rho * t * t * (2.0 * epsilon + t * t);
    }
    (first / norm, second / norm)
}

/// Use the shared-edge projection to include all covariances. Omitting
/// the term proportional to D would remove correlations between faces
/// based at the same site.
fn scaled_variance(epsilon: f64, m: f64, moment: f64, [a, b, d]: [f64; 3]) -> f64 {
    let eps8 = epsilon.powi(8);
    let plaquette = 0.75 * ((epsilon * epsilon + 4.0 * moment / 3.0).powi(4) - eps8);
    let single_link = m.powi(6) * moment / 3.0;
    (2.0 * plaquette / 3.0 - 2.0 * single_link) * a
        + (2.0 * eps8 / 3.0 + 2.0 * plaquette / 9.0) * b
        + single_link * d
}

/// Check the conditional projections with an exact, nonsymmetric Lorentz
/// matrix made from a rational boost (cosh=5/3, sinh=4/3) and a right angle
/// rotation. The zero entries selected by P0 are tested component by component.
fn check_projections() {
    let link = [[5, 4, 0, 0], [0, 0, -3, 0], [4, 5, 0, 0], [0, 0, 0, 3]];
    let eta = [1, -1, -1, -1];
    let mut inverse = [[0; 4]; 4];
    let mut first = [[0; 4]; 4];
    let mut middle = [[0; 4]; 4];
    let mut last = [[0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            inverse[i][j] = eta[i] * link[j][i] * eta[j];
            first[i][j] = link[i][j] * i32::from(j == 0);
            middle[i][j] = link[i][j] * i32::from(i == 0 && j == 0);
            last[i][j] = inverse[i][j] * i32::from(i == 0);
        }
    }
    for i in 1..4 {
        assert_eq!(middle[0][i] + middle[i][0], 0);
        assert_eq!(first[0][i] + first[i][0], link[i][0]);
        assert_eq!(last[0][i] + last[i][0], -link[i][0]);
        for j in (i + 1)..4 {
            for projected in [first, middle, last] {
                assert_eq!(projected[i][j] - projected[j][i], 0);
            }
        }
    }
    println!("Conditional boost and rotation projections verified");
}

fn main() {
    check_projections();
    let mut identity = [[0.0; 4]; 4];
    for (i, row) in identity.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    assert_eq!(contractions(identity), [3.0, 3.0, 6.0]);
    assert_eq!(
        scaled_variance(0.0, 2.0, 6.0, contractions(identity)),
        8192.0
    );
    let averages = coframe_average();
    println!("coframe averages A,B,D: {averages:.12?}");
    println!("epsilon,scaled_m,scaled_M,scaled_site_variance,phase_variance");
    for epsilon in [0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0] {
        let (m, moment) = radial(epsilon, 16_384);
        let (m_coarse, moment_coarse) = radial(epsilon, 8192);
        assert!((m - m_coarse).abs() + (moment - moment_coarse).abs() < 1e-10);
        let v = scaled_variance(epsilon, m, moment, averages);
        println!(
            "{epsilon:.8},{m:.12},{moment:.12},{v:.12},{:.12}",
            v / 4096.0
        );
    }
    let limit = scaled_variance(0.0, 2.0, 6.0, averages) / 4096.0;
    println!(
        "limiting normalized oscillatory integral: {:.12}",
        (-limit / 2.0).exp()
    );
}
