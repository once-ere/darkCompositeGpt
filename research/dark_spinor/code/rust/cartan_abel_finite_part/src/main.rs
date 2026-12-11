const EULER_GAMMA: f64 = 0.5772156649015329;

fn integrate(f: impl Fn(f64) -> f64, low: f64, high: f64, panels: usize) -> f64 {
    let step = (high - low) / panels as f64;
    let mut sum = f(low) + f(high);
    for i in 1..panels {
        let weight = if i % 2 == 0 { 2.0 } else { 4.0 };
        sum += weight * f(low + i as f64 * step);
    }
    sum * step / 3.0
}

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

fn main() {
    let (alpha, beta) = (0.7_f64, 1.3_f64);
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
