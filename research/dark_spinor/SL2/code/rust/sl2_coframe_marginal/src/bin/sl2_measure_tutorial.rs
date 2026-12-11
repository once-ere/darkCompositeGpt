//! DS-G97x. Check the continuous Gaussian illustration of a marginal.
//! Also tabulate the curves and the finite complex-vector example.

use std::f64::consts::PI;

fn main() {
    // Independently integrate the two-dimensional weight. Divide every
    // moment by the computed mass, so the mesh area cancels.
    let step = 0.025;
    let mut raw = [0.0; 4];
    for i in 0..800 {
        let x = (i as f64 + 0.5) * step - 10.0;
        for j in 0..800 {
            let y = (j as f64 + 0.5) * step - 10.0;
            let wt = (-0.5 * (2.0 * x * x + 2.0 * x * y + y * y)).exp();
            raw[0] += wt;
            raw[1] += wt * x * x;
            raw[2] += wt * x * y;
            raw[3] += wt * y * y;
        }
    }
    let (var_x, cov, var_y) = (raw[1] / raw[0], raw[2] / raw[0], raw[3] / raw[0]);
    // The finite rectangular grid misses a very small Gaussian tail.
    assert!((var_x - 1.0).abs() < 1e-8 && (cov + 1.0).abs() < 1e-8 && (var_y - 2.0).abs() < 1e-8);
    println!("Gaussian variance X, covariance XY, variance Y: {var_x:.12},{cov:.12},{var_y:.12}");

    // Decompose half of each unit phase into its real and imaginary parts.
    let angle = PI / 3.0;
    let (re, im) = (angle.cos() / 2.0, angle.sin() / 2.0);
    assert!((2.0 * re - 0.5).abs() < 1e-15);
    println!(
        "Half-phase vectors: ({re:.12}, {im:.12}) and ({re:.12}, {:.12})",
        -im
    );
    println!("x,reference,marginal");
    for i in 0..=120 {
        let x = -4.0 + 8.0 * i as f64 / 120.0;
        let reference = (-x * x).exp() / PI.sqrt();
        let marginal = (-x * x / 2.0).exp() / (2.0 * PI).sqrt();
        println!("{x:.9},{reference:.12},{marginal:.12}");
    }
}
