//! DS-G98l. Normal Jacobian of the coframe-shift map and a replay
//! of the exact sphere pushforward at isotropic plaquette rotations.

use sl2_shift_constraint::levi;
use std::f64::consts::PI;

fn check_gram() {
    let rho = [[1., 2., 0.], [-1., 0., 1.], [0., 3., 1.]];
    // Row j contains derivatives of G_j with respect to the nine
    // entries B_ak, with k the spatial column.
    let m: [[f64; 9]; 3] = std::array::from_fn(|j| {
        std::array::from_fn(|l| {
            let (a, k) = (l / 3, l % 3);
            (0..3).map(|i| levi(i, j, k) * rho[i][a]).sum()
        })
    });
    let trace: f64 = rho.iter().flatten().map(|x| x * x).sum();
    for i in 0..3 {
        for j in 0..3 {
            let gram: f64 = m[i].iter().zip(&m[j]).map(|(a, b)| a * b).sum();
            let rho_gram: f64 = rho[i].iter().zip(&rho[j]).map(|(a, b)| a * b).sum();
            assert_eq!(gram, f64::from(i == j) * trace - rho_gram);
        }
    }
}

/// Use the radius of the three-dimensional Gaussian approximate
/// identity after pushing surface area on S^8 to three coordinates.
/// det(B)>0 contributes exactly one half to this even benchmark.
fn sphere_damped(tau: f64) -> f64 {
    let n = 32_768;
    let upper = (2.0 / tau).sqrt().min(14.0);
    let step = upper / f64::from(n);
    let mut integral = 0.;
    for j in 0..n {
        let r = (f64::from(j) + 0.5) * step;
        integral += step * r * r * (-r * r / 2.).exp() * (1. - tau * r * r / 2.).powi(2);
    }
    (2. / PI).sqrt() * integral
}

fn main() {
    check_gram();
    println!("Normal Gram identity verified for a nondiagonal matrix.");
    // At rho=I the three squared singular values of the map are 2,
    // and |S^5|=pi^3. This gives the absolute cutoff-free pairing.
    println!(
        "Undamped isotropic pairing: {:.12}",
        PI.powi(3) / (2. * 2.0_f64.powf(1.5))
    );
    println!("damping,ratio_to_cutoff_free_pairing");
    for j in 0..=40 {
        let tau = 10.0_f64.powf(-4. + f64::from(j) / 10.);
        let ratio = sphere_damped(tau);
        assert!(ratio > 0. && ratio <= 1. + 1e-12);
        println!("{tau:.12},{ratio:.12}");
    }
}
