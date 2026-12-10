//! Stationary thermodynamic comparison of the shell 2PI and HS constructions.
use std::f64::consts::PI;

fn main() {
    let lambda = 5.0 / (2.0 * PI.powi(2)) * (4.0 * PI / 30.0) * 5_f64.ln();
    let x = (1.0 / lambda).sinh().recip();
    let pair = x * x.recip().asinh();
    assert!((x - lambda * pair).abs() < 1e-14);
    let log_term = -(1.0_f64.hypot(x) - 1.0 + x * pair);
    let two_pi = log_term + 2.0 * x * pair - lambda * pair.powi(2);
    let hs = log_term + x.powi(2) / lambda;
    assert!((two_pi - hs).abs() < 1e-14 && two_pi < 0.0);
    println!("DS-B21 reduced 2PI stationary gap and potential agree with HS: PASS");
    println!("x={x:.12}; pair={pair:.12}; omega2pi={two_pi:.12}");
}
