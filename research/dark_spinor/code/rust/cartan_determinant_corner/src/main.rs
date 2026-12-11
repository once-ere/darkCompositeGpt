// DS-G97a. Scale the determinant-only soft normal form before quadrature.
use std::f64::consts::PI;

fn scaled_integral(epsilon: f64, panels: usize) -> f64 {
    // d=2 epsilon tan(t) maps the two soft poles' full real axis to
    // a finite interval. Integrate the rescaled positive integrand.
    // The substitution cancels the secant squared Jacobian against the
    // rational denominator. Evenness lets the midpoint rule integrate only
    // nonnegative angles.
    let step = PI / (2.0 * panels as f64);
    let sum: f64 = (0..panels)
        .map(|i| {
            let angle = (i as f64 + 0.5) * step;
            (-epsilon * angle.tan().powi(2)).exp()
        })
        .sum();
    2.0 * sum * step / (4.0 * PI.sqrt())
}

fn main() {
    // The exact limit of epsilon times the reduced integral follows by
    // dominated convergence after the angular substitution. Compare two
    // resolutions before checking the error against the square-root
    // damping scale.
    let asymptote = PI.sqrt() / 4.0;
    println!("epsilon,scaled_integral,limit,absolute_error");
    for epsilon in [1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7, 1e-8] {
        let coarse = scaled_integral(epsilon, 240_000);
        let value = scaled_integral(epsilon, 480_000);
        assert!((value - coarse).abs() < 1e-8);
        let error = (value - asymptote).abs();
        assert!(error < epsilon.sqrt() / 2.0);
        println!("{epsilon:.0e},{value:.12},{asymptote:.12},{error:.6e}");
    }
}
