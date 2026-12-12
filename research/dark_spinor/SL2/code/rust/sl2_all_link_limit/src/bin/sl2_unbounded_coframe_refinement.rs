// DS-G98t. Exact moments of the complementary coframe minors with
// Gaussian damping on the full time-gauge coframe domain.
use std::f64::consts::PI;
type Monomial = ([u8; 13], i64);

fn entry(row: usize, col: usize) -> Option<usize> {
    if row == 0 {
        Some(col)
    } else if col == 0 {
        None
    } else {
        Some(4 + 3 * (row - 1) + col - 1)
    }
}

// Build the signed complementary minor for frame rows a,b and
// coordinate columns mu,nu. The removed pairs are in increasing order.
fn minor(a: usize, b: usize, mu: usize, nu: usize) -> Vec<Monomial> {
    let r: Vec<_> = (0..4).filter(|&j| j != a && j != b).collect();
    let c: Vec<_> = (0..4).filter(|&j| j != mu && j != nu).collect();
    let sign = if (a + b + mu + nu) % 2 == 0 { 1 } else { -1 };
    [(c[0], c[1], sign), (c[1], c[0], -sign)]
        .into_iter()
        .filter_map(|(j, k, coeff)| {
            let mut powers = [0; 13];
            powers[entry(r[0], j)?] += 1;
            powers[entry(r[1], k)?] += 1;
            Some((powers, coeff))
        })
        .collect()
}

// The lapse is chi with four degrees of freedom. Only even lapse
// powers can arise in the pair products used here. The others have
// standard normal moments before conditioning on the orientation.
fn expectation_square(p: &[Monomial]) -> i64 {
    let mut total = 0;
    for (a, u) in p {
        for (b, v) in p {
            let mut product = u * v;
            for (j, (&i, &k)) in a.iter().zip(b).enumerate() {
                let power = i + k;
                product *= if j == 0 {
                    match power {
                        0 => 1,
                        2 => 4,
                        4 => 24,
                        _ => panic!("unexpected lapse power"),
                    }
                } else if power % 2 == 1 {
                    0
                } else {
                    (1..power).step_by(2).map(i64::from).product()
                };
            }
            total += product;
        }
    }
    total
}

// chi_{16} radius gives a gamma(shape=8) law for R^2/2.
// Evaluate the small-ball probability by the positive series at x=delta/2.
fn unit_ball_probability(delta: f64) -> f64 {
    let x = delta / 2.0;
    let mut term = x.powi(8) / 40320.0;
    let mut sum = term;
    for j in 9..=40 {
        term *= x / f64::from(j);
        sum += term;
    }
    (-x).exp() * sum
}

fn main() {
    let mut a = 0;
    let mut b = 0;
    let mut edge_vectors: [[Vec<Monomial>; 3]; 4] =
        std::array::from_fn(|_| std::array::from_fn(|_| Vec::new()));
    for mu in 0..4 {
        for nu in mu + 1..4 {
            for i in 1..4 {
                let p = minor(0, i, mu, nu);
                a += expectation_square(&p);
                edge_vectors[mu][i - 1].extend(p.iter().copied());
                edge_vectors[nu][i - 1].extend(p.into_iter().map(|(a, b)| (a, -b)));
            }
            for i in 1..4 {
                for j in i + 1..4 {
                    b += expectation_square(&minor(i, j, mu, nu));
                }
            }
        }
    }
    let d: i64 = edge_vectors
        .iter()
        .flatten()
        .map(|p| expectation_square(p))
        .sum();
    let gravity = 1792 * a + (2048 * b) / 3 + 128 * d;
    assert_eq!([a, b, d, gravity], [18, 54, 36, 73728]);

    // Bartlett's decomposition of |det B| yields three independent
    // chi lengths of dimensions 1,2,3. Multiply by the chi_4 lapse.
    let mu =
        (2.0 / PI).sqrt() * (PI / 2.0).sqrt() * 2.0 * (2.0 / PI).sqrt() * 0.75 * (2.0 * PI).sqrt();
    let variance = 4.0 * 6.0 - mu * mu;
    assert!((mu - 3.0).abs() < 1e-14 && (variance - 15.0).abs() < 1e-14);
    println!("E_A={a} E_B={b} E_D={d} curvature_raw_variance={gravity}");
    println!("scaled_volume_mean={mu:.12} scaled_volume_variance={variance:.12}");
    println!(
        "coframe_unit_ball_at_delta_0.1={:.12e}",
        unit_ball_probability(0.1)
    );
    let kappa = 32.0_f64;
    let log_partition = |z: f64| -(gravity as f64 / 4.0 + variance * z * z) / (2.0 * kappa * kappa);
    println!(
        "zero_cosmological_partition={:.12}",
        log_partition(0.0).exp()
    );
    println!("centered_cosmological_coupling,log_partition");
    for j in 0..=64 {
        println!("{j},{:.12}", log_partition(f64::from(j)));
    }
}
