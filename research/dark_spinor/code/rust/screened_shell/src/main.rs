//! Check the static screened Born kernel in the normalized charge-zero basis.
use std::f64::consts::PI;

const ALPHA: f64 = 0.1;
const K_F: f64 = 1.0;
const M_F: f64 = 5.0;
const M_Z: f64 = 1.0;

// At equal Fermi radii, average the screened propagator over the scattering
// angle. The analytic answer contains the logarithm of the ratio of the two
// endpoint denominators.
fn spherical_average(mass: f64) -> f64 {
    PI * ALPHA / K_F.powi(2) * (4.0 * K_F.powi(2) / mass.powi(2)).ln_1p()
}

// Solve the characteristic equation of the symmetric two-channel kernel.
// Compute the negative root from the determinant and the charged-channel
// probability from the normalized attractive eigenvector.
fn spectrum(diagonal: f64, off_diagonal: f64) -> (f64, f64, f64) {
    let positive = (diagonal + diagonal.hypot(2.0 * off_diagonal)) / 2.0;
    let negative = -off_diagonal.powi(2) / positive;
    let charged_weight = positive.powi(2) / (positive.powi(2) + off_diagonal.powi(2));
    (positive, negative, charged_weight)
}

fn main() {
    let diagonal = spherical_average(0.5);
    let off_diagonal = 2.0_f64.sqrt() * spherical_average(M_Z);
    let (upper, lower, weight) = spectrum(diagonal, off_diagonal);
    assert!((upper + lower - diagonal).abs() < 1e-14);
    assert!((upper * lower + off_diagonal.powi(2)).abs() < 1e-14);
    assert!(upper > 0.0 && lower < 0.0);
    let singlet = 2.0 * 2.0_f64.sqrt() * off_diagonal / 3.0;
    assert!((singlet - 0.674159776281582).abs() < 1e-14);
    println!(
        "DS-B13 screened static exchange has one attractive and one repulsive eigenchannel: PASS"
    );

    let stronger = spectrum(spherical_average(0.125), off_diagonal);
    let weaker = spectrum(spherical_average(2.0), off_diagonal);
    assert!(stronger.0 > upper && upper > weaker.0);
    assert!(stronger.2 > weight && weight > weaker.2);
    // Multiply the attractive eigenvalue by the single-spin density of
    // states, then use the instantaneous shell gap formula.
    let lambda = M_F * K_F / (2.0 * PI.powi(2)) * upper;
    let gap = (1.0 / lambda).sinh().recip();
    assert!((gap * (1.0 / gap).asinh() - gap / lambda).abs() < 1e-14);
    println!("DS-B14 conditional largest-channel gap and screening sensitivity: PASS");
    println!(
        "G+={upper:.12}; G-={lower:.12}; weight_P={weight:.12}; lambda+={lambda:.12}; gap/wc={gap:.12}"
    );
}
