// Replay the subtracted one-boost Haar integral with the frozen-angle
// Jacobian from DS-G98m. The numerical integration is in t = 1/cosh(r).
use std::f64::consts::PI;

// (F(t) - F(0))/(t F(0)). Rationalizing sqrt(1-t^2)-1 avoids
// cancellation at the high-rapidity endpoint t=0.
fn residual(t: f64) -> f64 {
    let root = ((1.0 - t) * (1.0 + t)).sqrt();
    (-t / (1.0 + root) - 2.0 - 2.0 * t) / (1.0 + 2.0 * t + 2.0 * t * t)
}

// Midpoint integration after squaring the integration coordinate. This
// concentrates samples near t=0, where the smooth regulators turn on.
fn integrate(lower: f64, samples: u32, integrand: impl Fn(f64) -> f64) -> f64 {
    let step = 1.0 / f64::from(samples);
    let mut sum = 0.0;
    for i in 0..samples {
        let u = (f64::from(i) + 0.5) * step;
        let t = lower + (1.0 - lower) * u * u;
        sum += 2.0 * (1.0 - lower) * u * integrand(t);
    }
    step * sum
}

fn main() {
    let leading = PI.powi(3) / (2.0 * 2.0_f64.sqrt());
    let samples = 524_288;
    let limit = leading * integrate(0.0, samples, residual);
    let coarse = leading * integrate(0.0, samples / 2, residual);
    assert!((limit - coarse).abs() < 1.0e-7);
    println!("log_coefficient={leading:.12}");
    println!("finite_part={limit:.12}");
    println!("resolution_difference={:.4e}", (limit - coarse).abs());

    // At t=0 only the first Gaussian shift coordinate contributes to
    // the sphere density. Use g_1 = sqrt(tau) z and truncate at z=12,
    // beyond which a standard normal has probability below 4e-33.
    for tau in [0.05_f64, 0.01, 0.001] {
        let bound = (2.0 / tau).sqrt().min(12.0);
        let ratio = (2.0 / PI).sqrt()
            * bound
            * integrate(0.0, samples, |u| {
                let z = bound * u;
                (-0.5 * z * z).exp() * (1.0 - 0.5 * tau * z * z).powi(2)
            });
        println!(
            "tau={tau} coefficient_ratio={ratio:.12} slope={:.9}",
            (ratio - 1.0) / tau
        );
    }

    // After the common endpoint coefficient has been subtracted, all
    // three integrals use the same locally integrable residual.
    println!("minus_log10_damping,exponential,gaussian,hard,limit");
    for exponent in 1..=6 {
        let epsilon = 10.0_f64.powi(-exponent);
        let exponential =
            leading * integrate(0.0, samples, |t| (-(epsilon / t)).exp() * residual(t));
        let gaussian = leading
            * integrate(0.0, samples, |t| {
                (-(epsilon / t).powi(2)).exp() * residual(t)
            });
        let hard = leading * integrate(epsilon, samples, residual);
        println!("{exponent},{exponential:.12},{gaussian:.12},{hard:.12},{limit:.12}");
    }
}
