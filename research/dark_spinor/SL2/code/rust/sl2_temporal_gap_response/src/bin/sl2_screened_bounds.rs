//! DS-B99h. Evaluate uniform analytic bounds for the matched parabolic
//! response and the three denominators in the screened projection.

use std::f64::consts::{E, PI};

const MASS: f64 = 3.0;
const GAP: f64 = 0.03;
const G2: f64 = 0.16;
const OFFSET: f64 = 0.09;
const FMAX: f64 = 0.7;
const R: f64 = 1.5;

fn bounds(d: f64) -> [f64; 5] {
    // After dropping the Gaussian in the frequency integral, split the
    // spatial radius at R. On its inside, |xi| is at least 7/24.
    // Outside, bound the radial tail by integration by parts.
    let inside = 7.0 / 24.0;
    let exp = (-R * R).exp();
    let tail2 = exp * (R / 2.0 + 1.0 / (4.0 * R));
    let tail4 = exp * (R.powi(3) / 2.0 + 3.0 * R / 4.0 + 3.0 / (8.0 * R));
    let b0 = (PI.sqrt() / (4.0 * inside) + tail2 / GAP) / (4.0 * PI * PI);
    let bt = (3.0 * PI.sqrt() / (8.0 * inside) + tail4 / GAP) / (12.0 * PI * PI * MASS * MASS);

    // L1 and supremum norms of the straight-line vertex perturbation.
    // J_T additionally weights that perturbation by |p_y|/m, which
    // stays fixed under translation along the transfer.
    let l1 = d / (8.0 * PI.powf(2.5));
    let sup = d * (2.0 / E).sqrt();
    let jt = d / (16.0 * MASS * PI * PI);
    let contact = d / (2.0 * PI * PI * GAP);
    let density = 4.0 * d * b0 / GAP + 2.0 * (2.0 + sup) * l1 / GAP.powi(2) + contact;
    let transverse = 4.0 * d * bt / GAP
        + 2.0 * (2.0 * jt + sup * l1) / GAP.powi(2)
        + contact
        + 2.0 * d * b0 / MASS;
    let auxiliary_inverse = 1.0 - FMAX * G2 * transverse;
    let density_inverse = OFFSET - G2 * density;
    let transverse_inverse = OFFSET - G2 * transverse / auxiliary_inverse;
    [
        density,
        transverse,
        density_inverse,
        auxiliary_inverse,
        transverse_inverse,
    ]
}

fn main() {
    let [b0, bt, density, auxiliary, transverse] = bounds(0.01);
    assert!(b0 < 0.50 && bt < 0.14);
    assert!(density > 0.01 && auxiliary > 0.98 && transverse > 0.068);
    eprintln!("Endpoint at d=0.01: density error {b0:.12}; transverse error {bt:.12}");
    println!("amplitude,density_error,transverse_error,density_inverse,auxiliary_inverse,transverse_inverse");
    for i in 0..=20 {
        let d = f64::from(i) / 2000.0;
        let [b0, bt, di, ai, ti] = bounds(d);
        println!("{d:.6},{b0:.12},{bt:.12},{di:.12},{ai:.12},{ti:.12}");
    }
}
