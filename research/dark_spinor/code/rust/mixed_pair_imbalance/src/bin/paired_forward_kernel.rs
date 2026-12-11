//! On-shell and radial limits of the gapped-block forward Coulomb kernel.
use std::f64::consts::PI;

const K_F: f64 = 1.0;
const V_F: f64 = 0.2;
const WINDOW_RATIO: f64 = 0.1;

fn radial_integral(r: f64) -> f64 {
    // z=t² removes the endpoint logarithm from the quadrature.
    let transformed = |t: f64| {
        if t == 0.0 {
            return 0.0;
        }
        let z = t * t;
        let angular_log = ((1.0 - z * z) / (z * z + r * r)).ln_1p();
        2.0 * t * angular_log / (WINDOW_RATIO * z).hypot(1.0)
    };
    let n = 32_768;
    let mut total = transformed(0.0) + transformed(1.0);
    for i in 1..n {
        let weight = if i % 2 == 0 { 2.0 } else { 4.0 };
        total += weight * transformed(f64::from(i) / f64::from(n));
    }
    total / (3.0 * f64::from(n))
}

fn main() {
    // Units use m_Z=1, with m_d=5 and k_F=1 for a single pair block.
    let delta = 0.02 / (3.0 * PI / 5.0_f64.ln()).sinh();
    let q_star = WINDOW_RATIO * delta / V_F;
    let n0 = 5.0 * K_F / (2.0 * PI * PI);
    let g2 = 4.0 * PI * 0.1;
    let s = 0.02 / 0.02_f64.hypot(delta);
    let coefficient = (s - s.powi(3) / 3.0) / 12.0;
    let epsilon = 1.0 + 2.0 * g2 * n0 * coefficient * (V_F / delta).powi(2);
    let on_shell = |r: f64| (1.0 / r.powi(2)).ln_1p();
    let increment = on_shell(1e-6) - on_shell(1e-5);
    assert!((increment - 2.0 * 10.0_f64.ln()).abs() < 2e-10);
    println!("DS-B42 epsilon={epsilon:.9} q_star_over_mz={q_star:.12} log_increment_per_decade={increment:.12}");
    let limit = radial_integral(0.0);
    let with_mass = radial_integral(1e-5);
    let normalization = WINDOW_RATIO / (2.0 * K_F.powi(2) * epsilon);
    assert!(limit > with_mass && with_mass > radial_integral(1e-3));
    assert!(limit - with_mass < 4e-5);
    println!(
        "DS-B43 radial_dimensionless_limit={limit:.12} residual_at_1e_5={:.12} radial_row={:.15}",
        limit - with_mass,
        normalization * limit
    );
}
