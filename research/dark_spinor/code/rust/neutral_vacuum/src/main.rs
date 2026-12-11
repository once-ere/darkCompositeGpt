// DS-G56 and DS-G57. Finite-cutoff neutral pseudoscalar vacuum. Set the
// momentum cutoff to one and express all masses and field amplitudes in
// cutoff units.
use neutral_vacuum::{
    potential, radial_inverse_energy, stationary_mass, BARE_MASS, DARK_MULTIPLICITY,
};
use std::{env, f64::consts::PI};

fn main() {
    // At zero field the radial inverse-energy integral fixes the coupling
    // where the quadratic term changes sign.
    let critical = PI.powi(2) / (DARK_MULTIPLICITY * radial_inverse_energy(BARE_MASS));
    // The optional curve tabulates the even potential for three couplings
    // below, at, and above criticality. The default run evaluates the
    // ordered stationary point.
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
    // The normal vacuum sets the energy zero. At the nonzero saddle the
    // interaction term cancels the radial inverse-energy term in the second
    // derivative.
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
