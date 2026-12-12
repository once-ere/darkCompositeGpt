//! Condition the coframe at every site and evaluate the four-dimensional phase law.

use std::f64::consts::PI;

use sl2_temporal_gap_response::quadrature::gauss;

fn main() {
    // For the squared time projection q, put q=sin²(theta). The uniform
    // frame law gives (4/pi) sin²(theta) dtheta. The spacelike interval
    // is exactly the first eighth of a full turn, theta <= pi/4.
    let mut angular = [0.0; 4];
    for (theta, w) in gauss(48, 0.0, PI / 4.0) {
        let q = theta.sin().powi(2);
        let density = w * 4.0 * q / PI;
        angular[0] += density;
        angular[1] += density * q;
        angular[2] += density * (1.0 - q).sqrt();
        angular[3] += density * (1.0 - q);
    }
    let p = angular[0];
    assert!((p - (0.5 - 1.0 / PI)).abs() < 1e-14);
    let mean_q = angular[1] / p;
    let [boost, rotation, endpoint] = [
        36.0 - 24.0 * mean_q,
        48.0 + 8.0 * mean_q,
        72.0 - 48.0 * mean_q,
    ];
    // Radial link asymptotics of epsilon*cosh(r) have moments 2 and 6.
    // The asymptotic sinh² moment of a four-link face is (3/4)(4*6/3)^4.
    let (link_mean, link_second) = (2.0_f64, 6.0_f64);
    let face_second = 0.75 * (4.0 * link_second / 3.0).powi(4);
    let a = (2.0 * face_second - 2.0 * link_mean.powi(6) * link_second) / 3.0;
    let b = 2.0 * face_second / 9.0;
    let d = link_mean.powi(6) * link_second / 3.0;
    let curvature = a * boost + b * rotation + d * endpoint;
    let volume_mean = (9.0 * PI / 4.0) * angular[2] / p;
    let volume_second = 96.0 * angular[3] / p;
    let volume_variance = volume_second - volume_mean * volume_mean;
    let kappa = 32.0_f64;
    let z0 = (-curvature / (8.0 * kappa * kappa)).exp();
    println!("Spacelike probability = {p:.15}, conditional mean q = {mean_q:.15}");
    println!("Conditional minor moments A,B0,D = {boost:.12},{rotation:.12},{endpoint:.12}");
    println!("Scaled curvature variance = {curvature:.12}");
    println!("Volume mean = {volume_mean:.12}, volume variance = {volume_variance:.12}");
    println!("Zero cosmological phase modulus at kappa_bar=32 = {z0:.12e}");
    println!("z,modulus");
    for i in 0..=20 {
        let z = f64::from(i) * 2.5;
        let modulus = (-(curvature / 4.0 + z * z * volume_variance) / (2.0 * kappa * kappa)).exp();
        println!("{z:.5},{modulus:.12e}");
    }
}
