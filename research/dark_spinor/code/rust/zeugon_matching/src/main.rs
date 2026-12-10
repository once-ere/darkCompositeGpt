//! Massive exchange projected on the compact singlet in a constant-gap shell.
//! All masses and momenta in this example are measured in units of m_Z.

fn positive_projection(alpha: f64, kf: f64, mz: f64) -> f64 {
    let r = 4.0 * (kf / mz).powi(2);
    let ratio = if r == 0.0 { 1.0 } else { r.ln_1p() / r };
    16.0 * std::f64::consts::PI * alpha * ratio / (3.0 * mz * mz)
}

fn main() {
    let (alpha, kf, mz, fermion_mass, cutoff) = (0.10, 1.0, 1.0, 5.0, 0.02);
    let pi = std::f64::consts::PI;
    let strength = positive_projection(alpha, kf, mz);
    assert!((strength - 4.0 * pi * alpha * 5_f64.ln() / 3.0).abs() < 1.0e-13);
    assert!((positive_projection(alpha, 0.0, mz) - 16.0*pi*alpha/(3.0*mz*mz)).abs() < 1e-13);
    let density = fermion_mass * kf / (2.0*pi*pi);
    let lambda = density * strength;
    let x = 1.0 / (1.0 / lambda).sinh();
    let normal_to_paired = -x*x/(x.hypot(1.0)+1.0);
    assert!(((1.0/x).asinh() - 1.0/lambda).abs() < 1.0e-12);
    assert!(normal_to_paired < 0.0);
    println!("DS-B04 positive singlet projection={strength:.12}, lambda={lambda:.12}: PASS");
    println!("DS-B05 gap/omega={x:.12}, gap={:.12}, scaled energy={normal_to_paired:.12}: PASS", x*cutoff);
}
