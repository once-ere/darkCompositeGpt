use neutral_vacuum::{
    integrate, radial_inverse_energy, stationary_mass, BARE_MASS, DARK_MULTIPLICITY,
};
use std::f64::consts::PI;

fn spatial_curvature(mass: f64, field_squared: f64, probe_squared: f64) -> f64 {
    let prefactor = DARK_MULTIPLICITY / PI.powi(2);
    -prefactor
        * integrate(
            |p| {
                let p_squared = p.powi(2);
                let energy = p.hypot(mass);
                let e2 = energy.powi(2);
                let sum0 = 2.0 * energy;
                // Angular averages of the q² coefficients for the energy
                // sum and the two-projector spin trace.
                let sum2 = (1.0 - p_squared / (3.0 * e2)) / (4.0 * energy);
                let trace0 = 2.0 * (1.0 - field_squared / e2);
                let trace2 = -0.25 / e2
                    - (e2 - 2.0 * field_squared) / e2.powi(2) * (0.25 - p_squared / (6.0 * e2));
                let denominator = sum0.powi(2) - probe_squared;
                p_squared
                    * (trace2 * sum0 / denominator
                        - trace0 * (sum0.powi(2) + probe_squared) * sum2 / denominator.powi(2))
            },
            4096,
        )
}

fn main() {
    let count = DARK_MULTIPLICITY / PI.powi(2);
    let critical = 1.0 / (count * radial_inverse_energy(BARE_MASS));
    let mass = stationary_mass(1.25 * critical);
    let field_squared = mass.powi(2) - BARE_MASS.powi(2);
    let pole_squared = 4.0 * field_squared;

    let static_coefficient = spatial_curvature(mass, field_squared, 0.0);
    let pole_gradient = spatial_curvature(mass, field_squared, pole_squared);
    let pole_moment = count
        * integrate(
            |p| {
                let energy = p.hypot(mass);
                p.powi(2) / (energy * (4.0 * energy.powi(2) - pole_squared))
            },
            4096,
        );
    let dispersion_coefficient = pole_gradient / pole_moment;
    assert!(static_coefficient > 0.0 && dispersion_coefficient > 0.0);
    println!("DS-G64 static_spatial={static_coefficient:.12}");
    println!("DS-G65 pole_gradient={pole_gradient:.12} dispersion_coefficient={dispersion_coefficient:.12}");
}
