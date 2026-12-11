use neutral_vacuum::{radial_inverse_energy, stationary_mass, BARE_MASS, DARK_MULTIPLICITY};
use std::{env, f64::consts::PI};

fn moment(mass: f64, probe_squared: f64, panels: u32) -> f64 {
    // This spatial quadrature evaluates the retarded integral below the
    // continuum. Its denominator is positive throughout the interval.
    let integrand = |momentum: f64| {
        let energy = momentum.hypot(mass);
        momentum.powi(2) / (energy * (4.0 * energy.powi(2) - probe_squared))
    };
    integrate(integrand, panels)
}

fn integrate(integrand: impl Fn(f64) -> f64, panels: u32) -> f64 {
    let step = 1.0 / f64::from(panels);
    let mut sum = integrand(0.0) + integrand(1.0);
    for index in 1..panels {
        let weight = if index % 2 == 0 { 2.0 } else { 4.0 };
        sum += weight * integrand(step * f64::from(index));
    }
    sum * step / 3.0
}

fn main() {
    let prefactor = DARK_MULTIPLICITY / PI.powi(2);
    let critical = 1.0 / (prefactor * radial_inverse_energy(BARE_MASS));
    let mass = stationary_mass(1.25 * critical);
    let field_squared = mass.powi(2) - BARE_MASS.powi(2);
    let pole_squared = 4.0 * field_squared;
    let threshold = 2.0 * mass;
    let kernel = |probe_squared| {
        prefactor * (pole_squared - probe_squared) * moment(mass, probe_squared, 4096)
    };
    if env::args().nth(1).as_deref() == Some("--curve") {
        println!("frequency_over_cutoff,inverse_response");
        for index in 0..=180 {
            let frequency = f64::from(index) / 180.0 * threshold * 0.999;
            println!("{frequency:.12},{:.12}", kernel(frequency.powi(2)));
        }
        return;
    }
    let pole = pole_squared.sqrt();
    let residue = 1.0 / (prefactor * moment(mass, pole_squared, 4096));
    let time_coefficient = prefactor / 4.0
        * integrate(
            |p| p.powi(2) * (p.powi(2) + BARE_MASS.powi(2)) / p.hypot(mass).powi(5),
            4096,
        );
    assert!(time_coefficient > 0.0);
    let coarse = 1.0 / (prefactor * moment(mass, pole_squared, 2048));
    assert!((coarse - residue).abs() < 1e-11);
    assert!(pole < threshold && residue > 0.0);
    assert!(kernel(0.999 * pole_squared) > 0.0 && kernel(1.001 * pole_squared) < 0.0);
    println!(
        "DS-G59 pole={pole:.12} threshold={threshold:.12} binding={:.12} residue={residue:.12} static_kernel={:.12} time_coefficient={time_coefficient:.12}",
        threshold - pole,
        kernel(0.0)
    );
}
