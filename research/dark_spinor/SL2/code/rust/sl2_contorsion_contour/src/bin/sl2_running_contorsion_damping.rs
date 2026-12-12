// DS-G98v. Gaussian source ratio with a running curvature coefficient
// and an independent axial-current counterterm.
fn shape(y: f64) -> f64 {
    y * y.ln() - 2.0 * (1.0 + y) * y.ln_1p() + (2.0 + y) * (2.0 + y).ln()
}

// Return log modulus and the excess phase above the matched contact.
// Evaluate the residual analytically, avoiding subtraction of two
// phases of order kappa_curv to recover a phase of order kappa_ax.
fn residual(k: f64, rho: f64, j_e: f64, j_m: f64) -> (f64, f64) {
    let r = k * rho;
    let a = (k * r) / (1.0 + r * r);
    let b = a * r;
    (-3.0 * a * j_e / 16.0, -3.0 * b * j_m / 16.0)
}

fn main() {
    println!("n,axial,absolute_critical_loss,relative_critical_loss,supercritical_loss,relative_log_modulus_over_axial,relative_phase_error_over_axial");
    for n in [4, 8, 16, 32, 64, 128, 256] {
        let n = f64::from(n);
        let kg = 32.0 * n.powi(5);
        let ka = 32.0 * std::f64::consts::PI.powi(2) / (3.0 * n * n * shape(0.25 / (n * n)));

        // On a unit constant coframe take J=(1,1/2,0,0). The cell
        // volumes sum exactly to one, so the values are the full logs.
        let abs = residual(kg, 1.0 / (kg * kg), 1.25, 0.75);
        let rel = residual(kg, ka / (kg * kg), 1.25, 0.75);
        let large = residual(kg, 1.0 / kg, 1.25, 0.75);
        assert!((abs.0 + 15.0 / 64.0).abs() < 1e-8);
        assert!((rel.0 / ka + 15.0 / 64.0).abs() < 1e-8);
        println!(
            "{n:.0},{ka:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e}",
            -abs.0,
            -rel.0,
            -large.0,
            rel.0 / ka,
            rel.1 / ka
        );
    }
}
