//! Check spatial coefficients by independent quadrature over the compact shell variable.
use std::f64::consts::PI;

// Integrate in the compact dispersion coordinate v=xi/sqrt(xi^2+gap^2),
// whose positive endpoint is s.
fn integral(s: f64, kernel: impl Fn(f64) -> f64) -> f64 {
    const COUNT: usize = 32768;
    let step = s / COUNT as f64;
    2.0 * step
        * (0..COUNT)
            .map(|j| kernel(step * (j as f64 + 0.5)))
            .sum::<f64>()
}

fn main() {
    let lambda = 5.0 / (2.0 * PI.powi(2)) * (4.0 * PI / 30.0) * 5_f64.ln();
    let x = (1.0 / lambda).sinh().recip();
    let s = 1.0_f64.hypot(x).recip();
    // The amplitude and phase gradient coefficients give different
    // polynomials in the endpoint. Check each against direct quadrature.
    let radial = (5.0 * s.powi(3) / 3.0 - s.powi(5)) / 12.0;
    let phase = (s - s.powi(3) / 3.0) / 4.0;
    assert!((radial - 5.0 / 24.0 * integral(s, |v| v * v * (1.0 - v * v))).abs() < 1e-9);
    assert!((phase - integral(s, |v| 1.0 - v * v) / 8.0).abs() < 1e-9);
    assert!(radial > 0.0 && phase > 0.0);
    println!("DS-B18 scaled radial and phase spatial gradient coefficients: PASS");
    let v_f = 0.2;
    // Divide the spatial phase coefficient by its temporal coefficient and
    // multiply the square root by the Fermi velocity.
    let phase_speed = v_f * (phase / (s / 2.0)).sqrt();
    assert!((phase_speed / v_f - ((1.0 - s * s / 3.0) / 2.0).sqrt()).abs() < 1e-14);
    println!("DS-B19 projected phase speed and weak-shell ratio: PASS");
    println!("Scaled radial={radial:.12}; phase={phase:.12}; c_phase={phase_speed:.12}");
}
