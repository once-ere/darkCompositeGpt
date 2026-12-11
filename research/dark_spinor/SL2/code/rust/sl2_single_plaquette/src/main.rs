// DS-G97h. Independent positive and oscillatory representations of a
// single plaquette's SL(2,C) integral after exact angular averaging.
const EULER_MASCHERONI: f64 = 0.577_215_664_901_532_9;

// Composite midpoint integration in rapidity. The callers choose the upper
// endpoint so the remaining exponential damping is small.
fn integral(f: impl Fn(f64) -> f64, max: f64) -> f64 {
    midpoint(f, max, 65_536)
}

// Allow the nested coframe integral to select its radial mesh separately.
fn midpoint(f: impl Fn(f64) -> f64, max: f64, count: u32) -> f64 {
    let width = max / f64::from(count);
    (0..count)
        .map(|n| f((f64::from(n) + 0.5) * width))
        .sum::<f64>()
        * width
}

// Use the positive real integral representation K_0(s) = integral exp[-s
// cosh(r)] dr from r=0 to infinity.
fn k0(scale: f64) -> f64 {
    integral(|r| (-scale * r.cosh()).exp(), (80.0 / scale).ln())
}

// Evaluate the difference of two K_0 integrals with one positive integrand.
// Rationalize hypot(epsilon,2c)-epsilon and use exp_m1 to retain the small
// difference when c/epsilon is small.
fn plaquette(epsilon: f64, coefficient: f64) -> f64 {
    plaquette_with_mesh(epsilon, coefficient, 65_536)
}

fn plaquette_with_mesh(epsilon: f64, coefficient: f64, panels: u32) -> f64 {
    let shift = 4.0 * coefficient.powi(2) / (epsilon.hypot(2.0 * coefficient) + epsilon);
    midpoint(
        |r| {
            let c = r.cosh();
            (-epsilon * c).exp() * -(-shift * c).exp_m1()
        },
        (80.0 / epsilon).ln(),
        panels,
    ) / (2.0 * coefficient.powi(2))
}

// Use uniform spacing in t=sinh(r), where the oscillatory phase is linear.
// Dividing by hypot(1,t) converts the integration element back to dr.
fn fixed_rapidity_cdf(epsilon: f64, gamma: f64, fraction: f64) -> f64 {
    let upper = (fraction * (1.0 / epsilon).ln()).sinh();
    let numerator = integral(
        |t| {
            let cosh_r = t.hypot(1.0);
            (-epsilon * cosh_r).exp() * (gamma * t).sin().powi(2) / cosh_r
        },
        upper,
    );
    numerator / (gamma.powi(2) * plaquette(epsilon, gamma))
}

// For gamma=b*epsilon the rescaled variable is y=epsilon*sinh(r).
// At epsilon=0 evaluate the limiting integrand directly for y>0; the
// midpoint rule uses no endpoint and sin(by)^2 cancels the apparent pole.
fn joint_weight(epsilon: f64, ratio: f64, y: f64) -> f64 {
    let radius = y.hypot(epsilon);
    (-radius).exp() * (ratio * y).sin().powi(2) / radius
}

fn normalized_law() {
    println!("DS-G97j epsilon,rapidity_fraction,cdf,uniform_limit");
    for epsilon in [1.0e-2, 1.0e-4, 1.0e-6] {
        for fraction in [0.25, 0.5, 0.75] {
            let cdf = fixed_rapidity_cdf(epsilon, 0.7, fraction);
            assert!(cdf > 0.0 && cdf < 1.0);
            println!("{epsilon:.0e},{fraction:.2},{cdf:.10},{fraction:.10}");
        }
    }
    println!("DS-G97j epsilon,coefficient_over_epsilon,y,cdf,joint_limit");
    for epsilon in [1.0e-2_f64, 1.0e-4] {
        for ratio in [0.5_f64, 1.0, 2.0] {
            // Cancel the common factor 1/gamma^2 from the CDF.
            let norm = (ratio * epsilon).powi(2) * plaquette(epsilon, ratio * epsilon);
            let limit_norm = (4.0 * ratio.powi(2)).ln_1p() / 4.0;
            assert!((integral(|y| joint_weight(0.0, ratio, y), 35.0) - limit_norm).abs() < 1.0e-7);
            for y in [0.1, 1.0, 3.0] {
                let cdf = integral(|x| joint_weight(epsilon, ratio, x), y) / norm;
                let limit = integral(|x| joint_weight(0.0, ratio, x), y) / limit_norm;
                assert!((cdf - limit).abs() < epsilon);
                println!("{epsilon:.0e},{ratio:.1},{y:.1},{cdf:.10},{limit:.10}");
            }
        }
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--four-directions") {
        four_directions();
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--coframe-continuum") {
        coframe_continuum();
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--four-dimensional-star") {
        four_dimensional_star();
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--coframe-scale") {
        coframe_scale();
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--two-cells") {
        two_cells();
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--law") {
        normalized_law();
        return;
    }
    let coefficient: f64 = 0.7;
    let epsilon: f64 = 0.5;
    // The angular average is (sin z/z)^2 for z=c sinh(r); multiplying by the
    // radial Haar factor sinh(r)^2 yields sin(z)^2/c^2.
    let direct = integral(
        |r| {
            let angle = coefficient * r.sinh();
            (-epsilon * r.cosh()).exp() * angle.sin().powi(2)
        },
        (80.0 / epsilon).ln(),
    ) / coefficient.powi(2);
    assert!((direct - plaquette(epsilon, coefficient)).abs() < 1e-11);
    println!("DS-G97h fixed_damping={epsilon:.1} direct_oscillatory={direct:.12}");
    // At fixed nonzero c subtract the logarithm from K_0(epsilon). The
    // remaining constant uses Euler's constant and K_0(2c).
    let constant =
        (2.0_f64.ln() - EULER_MASCHERONI - k0(2.0 * coefficient)) / (2.0 * coefficient.powi(2));
    println!("epsilon,log_subtracted_integral,finite_limit");
    for epsilon in [0.1_f64, 0.01, 0.001, 0.0001] {
        let remainder =
            plaquette(epsilon, coefficient) - (1.0 / epsilon).ln() / (2.0 * coefficient.powi(2));
        assert!((remainder - constant).abs() < 2.0 * epsilon);
        println!("{epsilon:.4},{remainder:.12},{constant:.12}");
    }
    // For simultaneous c and epsilon removal at fixed ratio, test the scaled
    // integral epsilon^2 I. Its limit depends on that ratio.
    println!("epsilon,coefficient_over_epsilon,normalized_integral,joint_limit");
    for epsilon in [0.1_f64, 0.01, 0.001, 0.0001] {
        for ratio in [0.5_f64, 1.0, 2.0] {
            let normalized = epsilon.powi(2) * plaquette(epsilon, ratio * epsilon);
            let limit = (4.0 * ratio.powi(2)).ln_1p() / (4.0 * ratio.powi(2));
            assert!((normalized - limit).abs() < 2.0 * epsilon);
            println!("{epsilon:.4},{ratio:.1},{normalized:.12},{limit:.12}");
        }
    }
}

// DS-G97k. With all tree-fixed coframes prescribed equal, the tree links
// each have cosh(rapidity)=1. The two face integrals are independent even
// though the physical faces meet along one tree edge.
fn two_cells() {
    let gamma = 0.7_f64;
    let limit = 1.0 / (4.0 * gamma.powi(4));
    println!("DS-G97k epsilon,log_squared_scaled_two_cell_integral,limit");
    for epsilon in [0.1_f64, 0.01, 0.001, 0.0001, 0.000001] {
        let normalization = (-5.0 * epsilon).exp() * plaquette(epsilon, gamma).powi(2);
        let scaled = normalization / (1.0 / epsilon).ln().powi(2);
        println!("{epsilon:.0e},{scaled:.12},{limit:.12}");
    }
}

// DS-G97l. Prescribe a shared conformal coframe e=s*I at every vertex of
// the two-face graph. The normalized scale density is (alpha+1)*s^alpha
// on (0,1). In t=-log(s) the volume element is exp[-(alpha+1)*t] dt.
fn averaged_faces(epsilon: f64, gamma: f64, alpha: f64) -> f64 {
    let t_max = 0.5 * (1.0 / epsilon).ln() + 8.0;
    (-5.0 * epsilon).exp()
        * (alpha + 1.0)
        * midpoint(
            |t| {
                let coefficient = gamma * (-2.0 * t).exp();
                let face = plaquette_with_mesh(epsilon, coefficient, 768);
                (-(alpha + 1.0) * t).exp() * face * face
            },
            t_max,
            16_384,
        )
}

fn coframe_scale() {
    use std::f64::consts::PI;

    let gamma = 0.7_f64;
    println!("DS-G97l epsilon,alpha,rescaled_partition,analytic_limit");
    for epsilon in [1e-2_f64, 1e-4, 1e-6, 1e-8, 1e-10, 1e-12] {
        let logarithm = (1.0 / epsilon).ln();
        // The three weights probe, respectively, a power divergence,
        // the borderline extra logarithm, and ordinary log squared.
        for (alpha, scale, limit) in [
            (
                5.0,
                epsilon,
                3.0 * PI * 2.0_f64.ln() / (2.0 * gamma.powi(3)),
            ),
            (7.0, logarithm.powi(-3), 1.0 / (3.0 * gamma.powi(4))),
            (9.0, logarithm.powi(-2), 5.0 / (4.0 * gamma.powi(4))),
        ] {
            let scaled = scale * averaged_faces(epsilon, gamma, alpha);
            assert!(scaled.is_finite() && scaled > 0.0);
            println!("{epsilon:.0e},{alpha:.0},{scaled:.12},{limit:.12}");
        }
    }
}

// DS-G97p. Subdivide the four-dimensional block by three in every
// direction. The selected time link joins two strictly interior sites.
fn verify_incident_faces() {
    type Site = [usize; 4];
    let edge_start: Site = [1; 4];
    let edge_end: Site = [2, 1, 1, 1];
    let advance = |mut x: Site, direction: usize| {
        x[direction] += 1;
        x
    };
    let mut positive = [0; 4];
    let mut negative = [0; 4];
    for vertex in 0..256 {
        let root: Site = std::array::from_fn(|i| (vertex >> (2 * i)) & 3);
        for mu in 0..4 {
            for nu in mu + 1..4 {
                if root[mu] == 3 || root[nu] == 3 {
                    continue;
                }
                let path = [
                    root,
                    advance(root, mu),
                    advance(advance(root, mu), nu),
                    advance(root, nu),
                    root,
                ];
                for row in path.windows(2) {
                    if row == [edge_start, edge_end] {
                        assert_eq!(mu, 0);
                        assert_eq!(root, edge_start);
                        positive[nu] += 1;
                    }
                    if row == [edge_end, edge_start] {
                        assert_eq!(mu, 0);
                        assert_eq!(advance(root, nu), edge_start);
                        negative[nu] += 1;
                    }
                }
            }
        }
    }
    assert_eq!(positive, [0, 1, 1, 1]);
    assert_eq!(positive, negative);
    println!("DS-G97p oriented incidences: three forward, three reversed");
}

// Integrate the radius of the coefficient vector in a k-dimensional ball.
// t=log(1+gamma/epsilon) resolves the crossover at gamma comparable to epsilon.
fn star_average(epsilon: f64, cap: f64, dimensions: i32) -> f64 {
    let outer_stop = (cap / epsilon).ln_1p();
    f64::from(dimensions)
        * midpoint(
            |t| {
                let gamma = epsilon * t.exp_m1();
                let jacobian = epsilon + gamma;
                (gamma / cap).powi(dimensions - 1) * jacobian / cap
                    * plaquette_with_mesh(epsilon, gamma, 512)
            },
            outer_stop,
            16_384,
        )
}

fn star_joint_limit(ratio: f64, dimensions: i32) -> f64 {
    f64::from(dimensions)
        * integral(
            |u| {
                let z = 4.0 * (ratio * u).powi(2);
                u.powi(dimensions - 1) * z.ln_1p() / z
            },
            1.0,
        )
}

fn four_dimensional_star() {
    verify_incident_faces();
    let radius = 0.35_f64;
    println!("DS-G97p epsilon,dimension,rescaled_integral,limiting_coefficient");
    for epsilon in [1e-2_f64, 1e-4, 1e-6, 1e-8, 1e-10, 1e-12] {
        let log = (1.0 / epsilon).ln();
        for (dimensions, scale, limit) in [
            (1, epsilon, std::f64::consts::PI / (2.0 * radius)),
            (2, log.powi(-2), 1.0 / (2.0 * radius.powi(2))),
            (3, log.recip(), 3.0 / (2.0 * radius.powi(2))),
        ] {
            let value = scale * star_average(epsilon, radius, dimensions);
            assert!(value.is_finite() && value > 0.0);
            println!("{epsilon:.0e},{dimensions},{value:.12},{limit:.12}");
        }
    }
    println!("DS-G97p radius_over_epsilon,dimension,joint_integral,joint_limit");
    let epsilon = 1.0e-5_f64;
    for ratio in [0.5_f64, 1.0, 2.0] {
        for dimensions in 1..=3 {
            let scaled = epsilon.powi(2) * star_average(epsilon, ratio * epsilon, dimensions);
            let limit = star_joint_limit(ratio, dimensions);
            assert!((scaled - limit).abs() < 1.0e-6);
            println!("{ratio:.1},{dimensions},{scaled:.12},{limit:.12}");
        }
    }
}

// DS-G97q. Normalized radial Haar rule in t=sqrt(epsilon*(cosh(r)-1)).
// Store epsilon*sinh(r) so the smooth-profile angle is small at refinement.
fn coframe_radial_rule(epsilon: f64) -> Vec<(f64, f64)> {
    let panels = 768;
    let step = 8.0 / f64::from(panels);
    let mut nodes: Vec<_> = (0..panels)
        .map(|i| {
            let t = (f64::from(i) + 0.5) * step;
            let rapidity_scale = t * (2.0 * epsilon + t * t).sqrt();
            (
                rapidity_scale,
                2.0 * t * rapidity_scale * (-(epsilon + t * t)).exp() * step,
            )
        })
        .collect();
    let norm = nodes.iter().map(|&(_, weight)| weight).sum::<f64>();
    for (_, weight) in &mut nodes {
        *weight /= norm;
    }
    nodes
}

fn angular_deficit(z: f64) -> f64 {
    if z.abs() < 1.0e-2 {
        let x = z * z;
        // One minus sinc squared. Keep the first three even powers
        // without subtracting quantities close to one.
        x * (1.0 / 3.0 + x * (-2.0 / 45.0 + x / 315.0))
    } else {
        1.0 - (z.sin() / z).powi(2)
    }
}

fn coframe_action(amplitude: f64, cells: u32, damping_ratio: f64, nodes: &[(f64, f64)]) -> f64 {
    use std::f64::consts::TAU;

    let h = 0.5 / f64::from(cells);
    let multiplicity = f64::from(cells - 1).powi(3);
    let epsilon = damping_ratio * h;
    // The sampled profile varies only in x_1. The other three even
    // anchor coordinates produce the exact multiplicity above.
    multiplicity
        * (1..cells)
            .map(|i| {
                let x = 2.0 * h * f64::from(i);
                let difference = amplitude * ((TAU * x).sin() - (TAU * (x - h)).sin());
                let phase_ratio = h * h * difference / (2.0 * epsilon);
                let deficit = nodes
                    .iter()
                    .map(|&(scale, weight)| weight * angular_deficit(phase_ratio * scale))
                    .sum::<f64>();
                -(-deficit).ln_1p()
            })
            .sum::<f64>()
}

fn coframe_continuum() {
    use std::f64::consts::PI;

    let amplitude = 0.2_f64;
    println!(
        "DS-G97q cells_per_coarse_axis,damping_over_h,action,limit,coframe_average,average_limit"
    );
    for cells in [4, 8, 16, 32, 48, 64] {
        for damping_ratio in [0.5_f64, 1.0, 2.0] {
            let nodes = coframe_radial_rule(damping_ratio / (2.0 * f64::from(cells)));
            let limit = (PI * amplitude / (4.0 * damping_ratio)).powi(2);
            let moment = nodes
                .iter()
                .map(|(scale, weight)| weight * scale * scale)
                .sum::<f64>();
            let action = coframe_action(amplitude, cells, damping_ratio, &nodes);
            let average = midpoint(
                |v| (-coframe_action(amplitude * v, cells, damping_ratio, &nodes)).exp(),
                1.0,
                96,
            );
            let average_limit = integral(|v| (-limit * v * v).exp(), 1.0);
            assert!(moment < 8.0 && action > 0.0 && average <= 1.0);
            if cells == 64 {
                assert!((action - limit).abs() < 0.007 * damping_ratio.recip().powi(2));
            }
            println!("{cells},{damping_ratio:.1},{action:.12},{limit:.12},{average:.12},{average_limit:.12}");
        }
    }
}

// DS-G97r. Signed permutation rotations have the Haar second moments.
// The six signed coordinate axes likewise give the spherical second
// moments required for the explicit boost and rotation covariance.
fn check_face_covariance(cosh_r: f64) -> (f64, f64) {
    let sinh_r = (cosh_r * cosh_r - 1.0).sqrt();
    let permutations = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let mut first = [0.0; 6];
    let mut second = [[0.0; 6]; 6];
    for (order, permutation) in permutations.into_iter().enumerate() {
        let parity = [1.0, -1.0, -1.0, 1.0, 1.0, -1.0][order];
        for signs in 0..8 {
            let orientation: [f64; 3] =
                std::array::from_fn(|i| if signs & (1 << i) == 0 { 1.0 } else { -1.0 });
            if orientation.iter().product::<f64>() != parity {
                continue;
            }
            let mut rotation = [[0.0; 3]; 3];
            for j in 0..3 {
                rotation[permutation[j]][j] = orientation[j];
            }
            for axis in 0..3 {
                for sign in [-1.0, 1.0] {
                    let n: [f64; 3] = std::array::from_fn(|i| if i == axis { sign } else { 0.0 });
                    let rn: [f64; 3] =
                        std::array::from_fn(|j| (0..3).map(|i| n[i] * rotation[i][j]).sum::<f64>());
                    let spatial =
                        |i: usize, j: usize| rotation[i][j] + (cosh_r - 1.0) * n[i] * rn[j];
                    let components = [
                        sinh_r * (n[0] + rn[0]),
                        sinh_r * (n[1] + rn[1]),
                        sinh_r * (n[2] + rn[2]),
                        spatial(0, 1) - spatial(1, 0),
                        spatial(0, 2) - spatial(2, 0),
                        spatial(1, 2) - spatial(2, 1),
                    ];
                    for i in 0..6 {
                        first[i] += components[i] / 144.0;
                        for j in 0..6 {
                            second[i][j] += components[i] * components[j] / 144.0;
                        }
                    }
                }
            }
        }
    }
    let boost = 2.0 * sinh_r * sinh_r / 3.0;
    let rotation = 2.0 / 3.0 + 2.0 * sinh_r * sinh_r / 9.0;
    for i in 0..6 {
        assert!(first[i].abs() < 1e-12);
        for j in 0..6 {
            let expected = if i != j {
                0.0
            } else if i < 3 {
                boost
            } else {
                rotation
            };
            assert!((second[i][j] - expected).abs() < 1e-12);
        }
    }
    (second[0][0], second[3][3])
}

// h=1/(4N); each link-direction class uses anchors 4*j+mu on all
// axes so the supports of their plaquettes do not overlap.
fn four_direction_quadratic(cells: u32, time_ratio: f64, profile_direction: usize) -> f64 {
    use std::f64::consts::TAU;

    let h = 0.25 / f64::from(cells);
    let multiplicity = f64::from(cells - 2).powi(3);
    let mut result = 0.0;
    for link_direction in 0..4 {
        if link_direction == profile_direction {
            continue;
        }
        let ratio = if link_direction == 0 { time_ratio } else { 1.0 };
        let epsilon = ratio * h;
        let moment = coframe_radial_rule(epsilon)
            .iter()
            .map(|&(scale, weight)| weight * scale * scale)
            .sum::<f64>()
            / (epsilon * epsilon);
        let variance = if link_direction == 0 || profile_direction == 0 {
            2.0 * moment / 3.0
        } else {
            2.0 / 3.0 + 2.0 * moment / 9.0
        };
        for i in 1..(cells - 1) {
            let x = h * (4.0 * f64::from(i) + link_direction as f64);
            let difference = 0.2 * ((TAU * x).sin() - (TAU * (x - h)).sin());
            let coefficient = h * h * difference / 2.0;
            result += 0.5 * variance * coefficient * coefficient * multiplicity;
        }
    }
    result
}

fn four_directions() {
    use std::f64::consts::PI;
    println!("DS-G97r cosh_r,boost_variance,rotation_variance");
    for c in [1.0, 1.25, 2.0] {
        let (boost, rotation) = check_face_covariance(c);
        println!("{c:.2},{boost:.12},{rotation:.12}");
    }
    let integrated_gradient = 2.0 * PI * PI * 0.2_f64.powi(2);
    println!("DS-G97r cells,mode,time_quadratic,space_quadratic,time_limit,space_limit");
    for cells in [4, 8, 16, 32, 64] {
        for (mode, time_ratio) in [(0, 1.0_f64), (1, (3.0_f64 / 7.0).sqrt())] {
            let time = four_direction_quadratic(cells, time_ratio, 0);
            let space = four_direction_quadratic(cells, time_ratio, 1);
            let time_limit = 3.0 * integrated_gradient / 512.0;
            let space_limit =
                (0.5 / (time_ratio * time_ratio) + 1.0 / 3.0) * integrated_gradient / 256.0;
            if cells == 64 {
                assert!(
                    (time / time_limit - 1.0).abs() < 0.15
                        && (space / space_limit - 1.0).abs() < 0.15
                );
            }
            println!("{cells},{mode},{time:.12},{space:.12},{time_limit:.12},{space_limit:.12}");
        }
    }
}
