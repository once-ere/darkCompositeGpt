//! Check cross moments and phase-normalized conductance generating functions.

use std::f64::consts::{FRAC_PI_2, PI};

use sl2_temporal_gap_response::quadrature::gauss;

fn main() {
    let p = 0.5 - 1.0 / PI;
    // x=sqrt(lambda)=sin(theta), with lambda the signed-slice eigenvalue.
    // It removes the inverse square-root singularity from the needed
    // angular mean of the Dirichlet coefficient.
    let mut a = [0.0; 5];
    for (theta, w) in gauss(64, 0.0, FRAC_PI_2) {
        let x = theta.sin();
        let lambda = x * x;
        let q = 0.5 * (1.0 - lambda);
        let measure = w * 2.0 * theta.cos().powi(2) / (PI * p * (1.0 + lambda).sqrt());
        let z_factor = (1.0 - q).sqrt();
        a[0] += measure * x;
        a[1] += measure * x * q;
        a[2] += measure * x * z_factor;
        a[3] += measure * (2.0 * lambda + 1.0) / 3.0;
        a[4] += measure * (2.0 * lambda + 1.0) * z_factor / 3.0;
    }
    assert!((a[0] - 1.0).abs() < 1e-14);
    let c_variance = 2048.0 * (52.0 - 64.0 * a[1] / 3.0);
    let v_mean = (9.0 * PI / 4.0) * a[2];
    let v_variance = 96.0 * (1.0 - a[1]) - v_mean * v_mean;
    let a_mean = 3.0 * (PI / 2.0).sqrt() * a[3];
    // In the volume-conductance product the inverse chi_2 cancels
    // exactly. The remaining area squared has expectation 12.
    let cross = 12.0 * (0.75 * (2.0 * PI).sqrt()) * a[4];
    let a_variance = 3.0 / (5.0 * PI * p);
    println!(
        "E[volume*conductance] = {cross:.12}, covariance = {:.12}",
        cross - v_mean * a_mean
    );
    println!("Positive-reference variances (curvature,volume,conductance) = ({c_variance:.12},{v_variance:.12},{a_variance:.12})");
    let c = 1.0 / 64.0;
    let d = 0.5 / 32.0;
    for &(f, g, b) in &[(0.0, 0.0, 1.0), (0.003, 0.2, 1.0)] {
        let log = -0.5
            * (c_variance * f * (f + 2.0 * c)
                + v_variance * g * (g - 2.0 * d)
                + a_variance * b * b);
        println!(
            "constant probes f={f}, g={g}, b={b}: characteristic factor {:.12}",
            log.exp()
        );
    }
}
