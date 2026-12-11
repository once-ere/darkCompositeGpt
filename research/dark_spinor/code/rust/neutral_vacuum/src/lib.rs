use std::f64::consts::PI;

pub const BARE_MASS: f64 = 0.1;
pub const DARK_MULTIPLICITY: f64 = 3.0;

// Radial momentum is measured in units of the hard cutoff. The factor
// DARK_MULTIPLICITY / PI² includes the two occupied spin states.
pub fn radial_inverse_energy(mass: f64) -> f64 {
    (1.0_f64.hypot(mass) - mass.powi(2) * mass.recip().asinh()) / 2.0
}

fn radial_energy(mass: f64) -> f64 {
    (1.0_f64.hypot(mass) * (2.0 + mass.powi(2)) - mass.powi(4) * mass.recip().asinh()) / 8.0
}

pub fn potential(field: f64, coupling: f64) -> f64 {
    let mass = BARE_MASS.hypot(field);
    field.powi(2) / (2.0 * coupling)
        - DARK_MULTIPLICITY / PI.powi(2) * (radial_energy(mass) - radial_energy(BARE_MASS))
}

pub fn stationary_mass(coupling: f64) -> f64 {
    let mut low = BARE_MASS;
    let mut high = coupling * DARK_MULTIPLICITY / (3.0 * PI.powi(2));
    for _ in 0..54 {
        let midpoint = (low + high) / 2.0;
        let coefficient = DARK_MULTIPLICITY / PI.powi(2) * radial_inverse_energy(midpoint);
        if coefficient > coupling.recip() {
            low = midpoint;
        } else {
            high = midpoint;
        }
    }
    (low + high) / 2.0
}

pub fn integrate(integrand: impl Fn(f64) -> f64, panels: u32) -> f64 {
    let step = 1.0 / f64::from(panels);
    let mut sum = integrand(0.0) + integrand(1.0);
    for index in 1..panels {
        let weight = if index % 2 == 0 { 2.0 } else { 4.0 };
        sum += weight * integrand(step * f64::from(index));
    }
    sum * step / 3.0
}
