//! Spacelike condition and mean Dirichlet flux of the actual Lorentz pullback.

use std::f64::consts::{FRAC_PI_2, PI};

use sl2_temporal_gap_response::quadrature::gauss;

fn main() {
    // The squared projection q of the time axis onto the Gaussian
    // spatial-column span has Beta(3/2,1/2) density. On the spacelike
    // event use x=sqrt(1-2q)=sin(theta) to resolve both endpoints.
    let mut mass = 0.0;
    let mut angle_factor = 0.0;
    for (theta, w) in gauss(64, 0.0, FRAC_PI_2) {
        let x = theta.sin();
        let root = theta.cos().powi(2) / (1.0 + x * x).sqrt();
        mass += w * x * root * 2.0 / PI;
        angle_factor += w * (2.0 * x * x + 1.0) * root * 2.0 / (3.0 * PI);
    }
    let direct = 0.5 - 1.0 / PI;
    assert!((mass - direct).abs() < 1e-14);

    // The Euclidean normalized volume density times inverse metric
    // has mean E[chi4] E[chi3] E[1/chi2] in each diagonal component.
    // Retain individual constants so the order of inverse moments is clear.
    let chi4 = 0.75 * (2.0 * PI).sqrt();
    let chi3 = 2.0 * (2.0 / PI).sqrt();
    let inverse_chi2 = (PI / 2.0).sqrt();
    let euclidean = chi4 * chi3 * inverse_chi2;
    println!("Spacelike reference probability = {mass:.12}");
    println!("Euclidean Gaussian-block weighted inverse mean = {euclidean:.12}");
    println!(
        "Conditional angular mean multiplier = {:.12}",
        angle_factor / mass
    );
    println!(
        "Conditional Lorentz slice Dirichlet coefficient = {:.12}",
        euclidean * angle_factor / mass
    );
}
