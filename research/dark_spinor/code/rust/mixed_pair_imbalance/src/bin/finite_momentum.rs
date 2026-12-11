use std::{env, f64::consts::PI};

fn x_log_abs(x: f64) -> f64 {
    if x == 0.0 {
        0.0
    } else {
        x * x.abs().ln()
    }
}

fn angular_log(z: f64) -> f64 {
    if z == 0.0 {
        0.0
    } else {
        (x_log_abs(1.0 + z) - x_log_abs(1.0 - z)) / (2.0 * z) - 1.0
    }
}

fn main() {
    let inverse_coupling = 3.0 * PI / 5.0_f64.ln();
    let balanced = 1.0 / inverse_coupling.sinh();
    let normal_uniform = (-inverse_coupling).exp();
    let uniform_crossing = balanced / (1.0_f64.hypot(balanced) + 1.0).sqrt();

    // At z>1 the optimum equation is monotone: the logarithm
    // decreases from infinity while 2z increases.
    let mut lo = 1.0;
    let mut hi = 2.0;
    for _ in 0..53 {
        let z: f64 = (lo + hi) / 2.0;
        if ((z + 1.0) / (z - 1.0)).ln() > 2.0 * z {
            lo = z;
        } else {
            hi = z;
        }
    }
    let optimum = (lo + hi) / 2.0;
    let onset = normal_uniform * (-angular_log(optimum)).exp();
    let fermi_speed = 0.2;
    let shell_over_vector_mass = 0.02;
    let momentum = 2.0 * optimum * onset * shell_over_vector_mass / fermi_speed;
    assert!(onset > uniform_crossing && onset * (1.0 + optimum) < 1.0);

    if env::args().nth(1).as_deref() == Some("--curve") {
        println!("ratio_z,normal_instability_over_gap,uniform_crossing_over_gap");
        for i in 0..=250 {
            let z = f64::from(i) / 100.0;
            println!(
                "{z:.2},{:.12},{:.12}",
                normal_uniform * (-angular_log(z)).exp() / balanced,
                uniform_crossing / balanced
            );
        }
        return;
    }
    println!(
        "DS-B30 optimal_z={optimum:.12} angular_log={:.12}",
        angular_log(optimum)
    );
    println!("DS-B31 mismatch_over_gap={:.12} mismatch_over_cutoff={onset:.12} momentum_over_vector_mass={momentum:.12}",onset/balanced);
}
