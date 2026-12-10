//! Variational check for the attractive eigenvalue of massive zeugon exchange.
//! See BUILD_INSTRUCTIONS.txt for the Cargo build and run commands.

fn radial_moment(power: i32, rate: f64) -> f64 {
    let factorial: f64 = (1..=power).map(f64::from).product();
    factorial / rate.powi(power + 1)
}

fn check_trial(orbital: i32, t: f64, kappa: f64) -> (f64, f64) {
    // Work in units where the mediator mass and reduced mass both equal one.
    let beta = t / 2.0;
    let q = 2 * orbital + 2;
    let norm = radial_moment(q, t);
    let gradient = beta.powi(2) * radial_moment(q, t)
        - 2.0 * f64::from(orbital) * beta * radial_moment(q - 1, t)
        + f64::from(orbital * (2 * orbital + 1)) * radial_moment(q - 2, t);
    let kinetic = gradient / (2.0 * norm);
    let potential = -kappa * radial_moment(q - 1, t + 1.0) / norm;
    let analytic = t * t - (8.0 * kappa / f64::from(q))
        * t.powi(q + 1) / (1.0 + t).powi(q);
    assert!((8.0 * (kinetic + potential) - analytic).abs() < 1e-12);
    let threshold = f64::from(q) * (1.0 + t).powi(q) / (8.0 * t.powi(q - 1));
    assert!(analytic < 0.0 && kappa > threshold);
    (threshold, analytic)
}

fn main() {
    let (threshold_s, energy_s) = check_trial(0, 1.0, 1.1);
    let (threshold_p, energy_p) = check_trial(1, 3.0, 5.0);
    assert!((threshold_s - 1.0).abs() < 1e-13);
    assert!((threshold_p - 128.0 / 27.0).abs() < 1e-13);
    assert!((energy_s + 0.1).abs() < 1e-13);
    assert!((energy_p + 63.0 / 128.0).abs() < 1e-13);
    println!("DS-B02 l=0 sufficient threshold={threshold_s:.12}, scaled trial energy={energy_s:.12}: PASS");
    println!("DS-B03 l=1 sufficient threshold={threshold_p:.12}, scaled trial energy={energy_p:.12}: PASS");
}
