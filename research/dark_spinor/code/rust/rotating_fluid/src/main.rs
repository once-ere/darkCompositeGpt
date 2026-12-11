//! Check the pressure and adiabatic derivative of the canonical rotating branch.

// For a canonical homogeneous scalar rotating at fixed amplitude, the field
// equation fixes the angular speed squared to mass squared plus twice the
// quartic coupling times amplitude squared.
fn source(radius_squared: f64, mass_squared: f64, coupling: f64) -> (f64, f64) {
    let kinetic = radius_squared * (mass_squared + 2.0 * coupling * radius_squared);
    let potential = radius_squared * (mass_squared + coupling * radius_squared);
    (kinetic + potential, kinetic - potential)
}

fn main() {
    let mass_squared = 2.0;
    let coupling = 0.4;
    // Use the quartic-to-quadratic ratio y to compute pressure and the
    // derivative along the stationary rotating branch.
    for y in [0.01, 1.0, 100.0] {
        let radius_squared = y * mass_squared / coupling;
        let (rho, p) = source(radius_squared, mass_squared, coupling);
        let mu_squared = mass_squared + 2.0 * coupling * radius_squared;
        assert!(((rho + p) / (2.0 * radius_squared) - mu_squared).abs() < 1e-10);
        assert!(rho + 3.0 * p > 0.0);
        assert!((p / rho - y / (2.0 + 3.0 * y)).abs() < 1e-14);

        let step = radius_squared * 1e-5;
        let (rho_hi, p_hi) = source(radius_squared + step, mass_squared, coupling);
        let (rho_lo, p_lo) = source(radius_squared - step, mass_squared, coupling);
        let numerical = (p_hi - p_lo) / (rho_hi - rho_lo);
        let analytic = y / (1.0 + 3.0 * y);
        assert!((numerical - analytic).abs() < 1e-9);
        assert!(analytic > 0.0 && analytic < 1.0 / 3.0);
    }
    println!("DS-B22 rotating canonical source and enthalpy identity: PASS");
    println!("DS-B23 repulsive quartic branch has positive pressure and bounded sound speed: PASS");
    println!("At y=1: w=0.2, c_s^2=0.25");
}
