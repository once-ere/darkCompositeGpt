//! Pauli–Villars transverse polarization on the flat four-torus.

use std::f64::consts::TAU;

/// The Hessian entry of the log determinant at one loop momentum.
/// Component 0 is parallel to Q and component 1 is transverse.
fn entry(k: [f64; 4], q: f64, m2: f64, component: usize) -> f64 {
    let mut kp = k;
    kp[0] += q;
    let norm = |p: [f64; 4]| p.iter().map(|v| v * v).sum::<f64>();
    let dp = norm(kp) + m2;
    let dk = norm(k) + m2;
    let cross: f64 = k.into_iter().zip(kp).map(|(a, b)| a * b).sum();
    4.0 * (m2 + cross - 2.0 * k[component] * kp[component]) / (dp * dk)
}

/// Combine the four regulator masses before summing Fourier modes.
/// Their coefficients cancel polynomials of degree at most two in m^2.
fn sum(cut: i32, component: usize) -> f64 {
    let mut total = 0.0;
    for n0 in -cut..=cut {
        for n1 in -cut..=cut {
            for n2 in -cut..=cut {
                for n3 in -cut..=cut {
                    let k = [n0, n1, n2, n3].map(|n| TAU * f64::from(n));
                    total += [1.0, -3.0, 3.0, -1.0]
                        .iter()
                        .enumerate()
                        .map(|(j, c)| c * entry(k, TAU, 0.49 + 6.25 * j as f64, component))
                        .sum::<f64>();
                }
            }
        }
    }
    total
}

fn main() {
    for cut in [4, 8, 12, 20] {
        let parallel = -sum(cut, 0);
        let transverse = -sum(cut, 1);
        println!("cut={cut}: longitudinal={parallel:.12e}, transverse={transverse:.12}");
        if cut == 20 {
            assert!(parallel.abs() < 1e-6);
            let interaction = 0.2_f64;
            let bare_inverse = 1.0 + TAU * TAU;
            let screened = 1.0 / (bare_inverse + interaction * transverse);
            println!("Screened scalar at the benchmark: {screened:.12}");
        }
    }
}
