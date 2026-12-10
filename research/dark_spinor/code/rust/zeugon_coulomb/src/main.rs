use std::f64::consts::PI;

const X_F: f64 = 25.0;
const ALPHA_D: f64 = 0.1;
const XI_F: f64 = 0.5;
const RELATIVISTIC_COUNT: f64 = 106.75;
const PLANCK_MASS_GEV: f64 = 1.2209e19;
const OMEGA_H2: f64 = 0.120;

fn simpson(f: impl Fn(f64) -> f64, upper: f64, panels: u32) -> f64 {
    let step = upper / f64::from(panels);
    let mut sum = f(0.0) + f(upper);
    for index in 1..panels {
        let weight = if index % 2 == 0 { 2.0 } else { 4.0 };
        sum += weight * f(step * f64::from(index));
    }
    sum * step / 3.0
}

// Integrates q times the enhancement at x = x_f/q².
fn weighted_average(a: f64, q: f64, panels: u32) -> f64 {
    let large_coupling_limit = 2.0 * a / PI.sqrt();
    if q == 0.0 {
        return large_coupling_limit;
    }
    let correction = simpson(
        |w| {
            if w == 0.0 {
                return 0.0;
            }
            let z = a / w;
            let difference = z / (z / q).exp_m1();
            4.0 / PI.sqrt() * w.powi(2) * (-w * w).exp() * difference
        },
        10.0,
        panels,
    );
    large_coupling_limit + correction
}

fn benchmark_mass_gev(tail_ratio: f64) -> f64 {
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
    let a = PI * ALPHA_D * X_F.sqrt();
    let evaluate = |panels| {
        (
            weighted_average(a, 1.0, panels),
            2.0 * simpson(|q| weighted_average(a, q, panels), 1.0, panels),
        )
    };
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
