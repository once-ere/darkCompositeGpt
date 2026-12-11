const EULER_GAMMA: f64 = 0.5772156649015329;

// Composite Simpson quadrature uses an even number of panels. The
// alternating weights integrate each adjacent pair of intervals using a
// quadratic interpolant.
fn integrate(f: impl Fn(f64) -> f64, low: f64, high: f64, panels: usize) -> f64 {
    let step = (high - low) / panels as f64;
    let mut sum = f(low) + f(high);
    for i in 1..panels {
        let weight = if i % 2 == 0 { 2.0 } else { 4.0 };
        sum += weight * f(low + i as f64 * step);
    }
    sum * step / 3.0
}

// Use the even Gaussian profile exp(-beta s^2) on the signed soft
// coordinate s. Subtract its value at s=0 inside the matching radius, then
// restore the analytic integral with the logarithmic counterterm already
// combined.
fn regulated_finite_part(
    alpha: f64,
    beta: f64,
    epsilon: f64,
    match_radius: f64,
    panels: usize,
) -> f64 {
    let denominator = |s: f64| (2.0 * epsilon).hypot(alpha * s);
    let inner = integrate(
        |s| (-beta * s * s).exp_m1() / denominator(s),
        0.0,
        match_radius,
        panels,
    );
    // Outside the matching radius the Gaussian factor is integrable at
    // zero damping. Cut the numerical integral off at 12 and report a
    // separate bound on the omitted tail.
    let outer = integrate(
        |s| (-beta * s * s).exp() / denominator(s),
        match_radius,
        12.0,
        panels,
    );
    // Combine the singular logarithms before taking epsilon to zero.
    let matching = (alpha * match_radius / 2.0 + (alpha * match_radius / 2.0).hypot(epsilon)).ln();
    2.0 * (inner + outer + matching / alpha)
}

// At the intersection of two vanishing directions, integrate the matrix
// angles first and use the radial Gaussian weight. The regulator is
// normalized with the fixed mixed coefficient removed.
fn double_soft() {
    let beta: f64 = 1.3;
    let pi_squared = std::f64::consts::PI.powi(2);
    let exact = -pi_squared * (EULER_GAMMA + beta.ln()) / beta;
    println!("normalized_damping,finite_part,exact_limit,abs_error,quadrature_difference");
    for epsilon in [1e-2_f64, 3e-3, 1e-3, 3e-4, 1e-4, 3e-5, 1e-5] {
        let integrand = |r: f64| {
            // The angular determinant is uniform on [-1/2,1/2] at unit radius.
            // Combine the angular asinh and the counterterm log before quadrature.
            let a = r * r / (2.0 * r.hypot(epsilon));
            let finite = (a + a.hypot(epsilon)).ln();
            r * (-beta * r * r).exp() * finite
        };
        // Split the radial integral at one and compare successive grid
        // spacings. The origin contribution is handled by the regulator
        // inside the logarithm.
        let value = 4.0
            * pi_squared
            * (integrate(integrand, 0.0, 1.0, 65536) + integrate(integrand, 1.0, 12.0, 65536));
        let check = 4.0
            * pi_squared
            * (integrate(integrand, 0.0, 1.0, 32768) + integrate(integrand, 1.0, 12.0, 32768));
        assert!((value - check).abs() < 1e-7);
        if epsilon <= 1e-4 {
            assert!((value - exact).abs() < 2e-5);
        }
        println!(
            "{epsilon:.6e},{value:.12},{exact:.12},{:.4e},{:.4e}",
            (value - exact).abs(),
            (value - check).abs()
        );
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--double-soft") {
        double_soft();
        return;
    }
    let (alpha, beta) = (0.7_f64, 1.3_f64);
    // The small-argument expansion of the modified Bessel function K_0
    // fixes the simple-direction constant. Vary the artificial matching
    // radius to check its cancellation.
    let exact = (2.0 * alpha.ln() - beta.ln() - EULER_GAMMA) / alpha;
    let tail_bound = (-144.0 * beta).exp() / (144.0 * beta * alpha);
    println!("epsilon,match_radius,finite_part,exact_limit,abs_error,radial_tail_bound");
    for epsilon in [0.01, 0.003, 0.001, 0.0003, 0.0001, 0.00003] {
        let first = regulated_finite_part(alpha, beta, epsilon, 0.3, 32768);
        for r in [0.3, 0.75, 1.4] {
            let value = regulated_finite_part(alpha, beta, epsilon, r, 32768);
            assert!((value - first).abs() < 4e-9);
            if epsilon <= 1e-4 {
                assert!((value - exact).abs() < 5e-6);
            }
            println!(
                "{epsilon:.6e},{r},{value:.12},{exact:.12},{:.5e},{tail_bound:.3e}",
                (value - exact).abs()
            );
        }
    }
}
