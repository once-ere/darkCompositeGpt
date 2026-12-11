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
