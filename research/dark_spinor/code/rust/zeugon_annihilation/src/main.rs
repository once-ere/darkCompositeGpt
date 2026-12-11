// DS-G32. Numerical normalization of the spin-averaged threshold amplitude
// for the charged vector–antivector annihilation benchmark.
use std::f64::consts::PI;

fn main() {
    let alpha: f64 = 0.1;
    // The retained polarization sum gives 152/9. Multiplying by the fourth
    // power of the gauge coupling and two-body phase space gives m_Z^2 sigma
    // v.
    let spin_averaged_sum: f64 = 152.0 / 9.0;
    let gauge_coupling_squared = 4.0 * PI * alpha;
    let dimensionless_rate = spin_averaged_sum * gauge_coupling_squared.powi(2) / (64.0 * PI);
    let expected = 38.0 * PI / 9.0 * alpha.powi(2);
    assert!((dimensionless_rate - expected).abs() < 1e-14);
    println!("DS-G32 at alpha_d=0.1, m_Z^2 sigma v = {dimensionless_rate:.12}: PASS");
}
