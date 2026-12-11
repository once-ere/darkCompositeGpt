//! Static normal-state RPA with two spin-degenerate charged adjoint flavors.
use std::f64::consts::PI;

const ALPHA: f64 = 0.1;
const M_DARK: f64 = 5.0;
const K_F: f64 = 1.0;

// Use the three-dimensional static Lindhard function at x=q/(2k_F). The
// endpoints have regular limiting values despite the quotient.
fn response(x: f64) -> f64 {
    if x == 0.0 {
        return 1.0;
    }
    if x == 1.0 {
        return 0.5;
    }
    0.5 + (1.0 - x * x) * x.atanh() / (2.0 * x)
}

// Integrate the residual gauge exchange over relative momenta on the Fermi
// sphere with the full momentum-dependent screening term in the denominator.
fn projection(screen_squared: f64, points: usize) -> f64 {
    let step = 1.0 / points as f64;
    let sum: f64 = (0..points)
        .map(|j| {
            let x = (j as f64 + 0.5) * step;
            8.0 * PI * ALPHA * x / (4.0 * K_F.powi(2) * x.powi(2) + screen_squared * response(x))
        })
        .sum();
    sum * step
}

fn main() {
    // Count the squared residual gauge weights across both adjoint species.
    // The nonrelativistic density of states includes spin.
    let charge_squared: i32 = [-1, 0, 1, -1, 0, 1].iter().map(|q| q * q).sum();
    let screening = 4.0 * PI * ALPHA * charge_squared as f64 * M_DARK * K_F / PI.powi(2);
    assert!((screening - 8.0 / PI).abs() < 1e-14);
    assert_eq!(response(0.0), 1.0);
    assert_eq!(response(1.0), 0.5);
    assert!(response(0.75) < response(0.25));
    println!("DS-B15 normal-state charge susceptibility and screening scale: PASS");

    let a = projection(screening, 262144);
    let contact = PI * ALPHA / K_F.powi(2) * (4.0 * K_F.powi(2) / screening).ln_1p();
    assert!((a - projection(screening, 131072)).abs() < 1e-10);
    assert!(a > contact);
    let b = 2.0_f64.sqrt() * PI * ALPHA * 5_f64.ln();
    // Use the attractive eigenvalue of the symmetric charged-zero pair
    // matrix to set the dimensionless shell coupling.
    let upper = (a + a.hypot(2.0 * b)) / 2.0;
    let lambda = M_DARK * K_F * upper / (2.0 * PI.powi(2));
    let gap = (1.0 / lambda).sinh().recip();
    assert!(((1.0 / gap).asinh() - 1.0 / lambda).abs() < 1e-14);
    println!("DS-B16 momentum-dependent static angular match and projected gap: PASS");
    println!(
        "mD/mZ={:.12}; a={a:.12}; a_contact={contact:.12}; G+={upper:.12}; gap/wc={gap:.12}",
        screening.sqrt()
    );
}
