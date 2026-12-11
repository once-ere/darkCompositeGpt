// DS-G38 and DS-G39. Maxwell weight and late-time tail for Coulomb-enhanced
// annihilation in the prescribed temperature-ratio model.
use std::f64::consts::PI;
use zeugon_coulomb::{tail_multiplier, thermal_enhancement};

const X_F: f64 = 25.0;
const ALPHA_D: f64 = 0.1;
const XI_F: f64 = 0.5;
const RELATIVISTIC_COUNT: f64 = 106.75;
const PLANCK_MASS_GEV: f64 = 1.2209e19;
const OMEGA_H2: f64 = 0.120;

fn benchmark_mass_gev(tail_ratio: f64) -> f64 {
    // Compute the total equilibrium yield for the two charge states and
    // evaluate the inverse-yield correction after the designated matching
    // point.
    let yield_at_match = 12.0 * (X_F / (2.0 * PI)).powf(1.5) * (-X_F).exp() * XI_F.powi(3)
        / (2.0 * PI.powi(2) * RELATIVISTIC_COUNT / 45.0);
    let ell_gev = (PI / 45.0).sqrt() * RELATIVISTIC_COUNT.sqrt() * PLANCK_MASS_GEV / XI_F
        * (19.0 * PI * ALPHA_D.powi(2) / 9.0);
    let conversion_per_gev = 2891.2 / 1.053672e-5;
    let linear = OMEGA_H2 / yield_at_match;
    let constant = OMEGA_H2 * ell_gev * tail_ratio / X_F;
    (linear + (linear * linear + 4.0 * conversion_per_gev * constant).sqrt())
        / (2.0 * conversion_per_gev)
}

fn main() {
    let evaluate = |panels| {
        (
            thermal_enhancement(ALPHA_D, X_F, panels),
            tail_multiplier(ALPHA_D, X_F, panels),
        )
    };
    // Compare two quadrature resolutions independently for the instantaneous
    // thermal average and the integral of the late-time enhancement.
    let (coarse_average, coarse_tail) = evaluate(768);
    let (average, tail) = evaluate(1536);
    assert!(
        (coarse_average - average).abs() < 1e-8,
        "quadrature grids disagree"
    );
    assert!(
        (coarse_tail - tail).abs() < 1e-8,
        "quadrature grids disagree"
    );
    assert!(tail > average && average > 1.0);
    println!("DS-G38 thermal enhancement at x_f={average:.12}");
    println!("DS-G39 annihilation tail multiplier={tail:.12}");
    println!(
        "DS-G39 prescribed mass m_Z/TeV={:.12}",
        benchmark_mass_gev(tail) / 1000.0
    );
}
