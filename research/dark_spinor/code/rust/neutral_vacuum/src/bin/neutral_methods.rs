// DS-G62 and DS-G63. Compare the auxiliary-field potential with the
// Legendre-transformed density functional at the same finite cutoff.
use neutral_vacuum::{
    potential, radial_inverse_energy, stationary_mass, BARE_MASS, DARK_MULTIPLICITY,
};
use std::f64::consts::PI;

fn main() {
    let prefactor = DARK_MULTIPLICITY / PI.powi(2);
    let g = 1.25 / (prefactor * radial_inverse_energy(BARE_MASS));
    let mass = stationary_mass(g);
    let field = (mass.powi(2) - BARE_MASS.powi(2)).sqrt();
    // The expectation p(j) is minus the derivative of the fermion
    // determinant contribution w(j). The auxiliary-field and density
    // functionals agree when j=g p(j).
    let expectation = |j: f64| j * prefactor * radial_inverse_energy(BARE_MASS.hypot(j));
    let w = |j: f64| potential(j, g) - j.powi(2) / (2.0 * g);
    let density_form = |j: f64| {
        let p = expectation(j);
        w(j) + j * p - g * p.powi(2) / 2.0
    };
    let sample = 0.3;
    let difference = potential(sample, g) - density_form(sample);
    assert!((difference - (sample - g * expectation(sample)).powi(2) / (2.0 * g)).abs() < 1e-15);
    let p = expectation(field);
    assert!((field - g * p).abs() < 1e-14);
    assert!((potential(field, g) - density_form(field)).abs() < 1e-14);

    // The susceptibility is the source derivative of p(j). The inverse
    // density response is obtained by inversion of the susceptibility before
    // subtracting the interaction term.
    let u = mass.recip().asinh();
    let r = 1.0 / 1.0_f64.hypot(mass);
    let chi = prefactor * (radial_inverse_energy(mass) - field.powi(2) * (u - r));
    let hs_static = g.recip() - chi;
    let ks_static = chi.recip() - g;
    let hs_time = prefactor / 4.0 * (u - r - field.powi(2) * r.powi(3) / (3.0 * mass.powi(2)));
    let ks_time = hs_time / chi.powi(2);
    assert!(hs_static > 0.0 && ks_static > 0.0);
    println!(
        "DS-G62 expectation={p:.12} common_energy={:.12} off_shell_difference={difference:.12}",
        potential(field, g)
    );
    println!("DS-G63 susceptibility={chi:.12} hs_static={hs_static:.12} ks_static={ks_static:.12} hs_time={hs_time:.12} ks_time={ks_time:.12}");
}
