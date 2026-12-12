//! Shared homogeneous Pauli–Villars gap for the torsion singlet.

fn xlog(x: f64) -> f64 {
    if x == 0. {
        0.
    } else {
        x * x.ln()
    }
}

/// Dimensionless Pauli–Villars moment after all angular integrals.
pub fn loop_shape(y: f64) -> f64 {
    xlog(y) - 2.0 * xlog(y + 1.0) + xlog(y + 2.0)
}

/// Solve for |Delta|/Lambda at a given ratio to critical coupling.
pub fn gap(ratio: f64) -> f64 {
    if ratio <= 1.0 {
        return 0.0;
    }
    let target = 2.0 * 2.0_f64.ln() / ratio;
    let (mut a, mut b) = (0.0, 4.0 * ratio);
    assert!(loop_shape(b) < target);
    for _ in 0..70 {
        let mid = (a + b) / 2.0;
        if loop_shape(mid) > target {
            a = mid;
        } else {
            b = mid;
        }
    }
    ((a + b) / 2.0).sqrt()
}
