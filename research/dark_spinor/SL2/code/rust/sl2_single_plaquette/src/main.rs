// DS-G97h. Independent positive and oscillatory representations of a
// single plaquette's SL(2,C) integral after exact angular averaging.
const EULER_MASCHERONI: f64 = 0.577_215_664_901_532_9;

// Composite midpoint integration in rapidity. The callers choose the upper
// endpoint so the remaining exponential damping is small.
fn integral(f: impl Fn(f64) -> f64, max: f64) -> f64 {
    let count = 65_536;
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
    let shift = 4.0 * coefficient.powi(2) / (epsilon.hypot(2.0 * coefficient) + epsilon);
    integral(
        |r| {
            let c = r.cosh();
            (-epsilon * c).exp() * -(-shift * c).exp_m1()
        },
        (80.0 / epsilon).ln(),
    ) / (2.0 * coefficient.powi(2))
}

fn main() {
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
