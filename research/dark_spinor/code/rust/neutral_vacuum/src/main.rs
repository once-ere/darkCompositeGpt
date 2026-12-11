use std::{env, f64::consts::PI};

const BARE_MASS: f64 = 0.1;
const DARK_MULTIPLICITY: f64 = 3.0;

// Radial momentum is measured in units of the hard cutoff. The factor
// DARK_MULTIPLICITY / PI² includes the two occupied spin states.
fn radial_inverse_energy(mass: f64) -> f64 {
    (1.0_f64.hypot(mass) - mass.powi(2) * mass.recip().asinh()) / 2.0
}

fn radial_energy(mass: f64) -> f64 {
    (1.0_f64.hypot(mass) * (2.0 + mass.powi(2)) - mass.powi(4) * mass.recip().asinh()) / 8.0
}

fn potential(field: f64, coupling: f64) -> f64 {
    let mass = BARE_MASS.hypot(field);
    field.powi(2) / (2.0 * coupling)
        - DARK_MULTIPLICITY / PI.powi(2) * (radial_energy(mass) - radial_energy(BARE_MASS))
}

fn stationary_mass(coupling: f64) -> f64 {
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

fn main() {
    let critical = PI.powi(2) / (DARK_MULTIPLICITY * radial_inverse_energy(BARE_MASS));
    if env::args().nth(1).as_deref() == Some("--curve") {
        println!("field_over_cutoff,below,critical,above");
        for index in -80..=80 {
            let field = f64::from(index) / 100.0;
            println!(
                "{field:.2},{:.12},{:.12},{:.12}",
                potential(field, 0.8 * critical),
                potential(field, critical),
                potential(field, 1.25 * critical)
            );
        }
        return;
    }
    let coupling = 1.25 * critical;
    let mass = stationary_mass(coupling);
    let field = (mass.powi(2) - BARE_MASS.powi(2)).sqrt();
    let minimum = potential(field, coupling);
    let curvature = DARK_MULTIPLICITY / PI.powi(2)
        * field.powi(2)
        * (mass.recip().asinh() - 1.0 / 1.0_f64.hypot(mass));
    assert!(minimum < 0.0 && curvature > 0.0);
    assert!(
        (DARK_MULTIPLICITY / PI.powi(2) * radial_inverse_energy(mass) - coupling.recip()).abs()
            < 1e-14
    );
    println!("DS-G56 critical_g={critical:.12}");
    println!("DS-G57 field={field:.12} mass={mass:.12} vacuum_energy={minimum:.12} curvature={curvature:.12} threshold={:.12}", 2.0 * mass);
}
