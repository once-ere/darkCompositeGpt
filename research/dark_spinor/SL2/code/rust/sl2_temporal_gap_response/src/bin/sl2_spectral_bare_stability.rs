// DS-B98c. Bare quadratic sign test and a finite-dimensional
// stabilizing quartic with a precisely matched Hessian.
use sl2_temporal_gap_response::quadrature::gauss;
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;
use std::f64::consts::PI;

fn polarization(s: f64, lambda: f64) -> f64 {
    let l2 = lambda * lambda;
    let jt = gauss(128, 0.0, 1.0)
        .into_iter()
        .map(|(x, w)| {
            let t = x * (1.0 - x);
            let d = REFERENCE.mass_squared + s * t;
            w * t * (l2 * l2 / (d * (d + 2.0 * l2))).ln_1p()
        })
        .sum::<f64>()
        / (16.0 * PI * PI);
    8.0 * s * jt
}

fn main() {
    let sp = REFERENCE.quadrature(192);
    for s in [1.0, 4.0, 16.0] {
        let cov = sp.iter().map(|(nu, ms)| ms[2] / (nu + s)).sum::<f64>();
        for l in [8.0, 64.0, 512.0] {
            println!(
                "s={s} Lambda={l} target={:.12} bare_inverse={:.12}",
                1.0 / cov,
                1.0 / cov - polarization(s, l)
            );
        }
    }

    // Two fermion momentum blocks with eigenvalues of H equal to
    // the four combinations +/-p +/-a, each appearing twice.
    let p = 1.0_f64;
    let m2 = 0.25;
    let lambda = 4.0_f64;
    let target = 0.1;
    let coeff = [1.0, -2.0, 1.0];
    let masses: [f64; 3] = std::array::from_fn(|j| m2 + j as f64 * lambda * lambda);
    let fermion_hessian = -8.0
        * coeff
            .iter()
            .zip(masses)
            .map(|(c, d)| c * (d - p * p) / (d + p * p).powi(2))
            .sum::<f64>();
    let bare = target - fermion_hessian;
    let quartic = 2.0
        * coeff
            .iter()
            .zip(masses)
            .map(|(c, d)| c.abs() / (d * d))
            .sum::<f64>();
    println!(
        "toy_matter_hessian={fermion_hessian:.12} bare={bare:.12} quartic_bound={quartic:.12}"
    );
    assert!(bare < 0.0);
    println!("a,quadratic_and_fermion,stabilized,positive_hessian_bound");
    for j in 0..=100 {
        let a = f64::from(j) / 160.0;
        let fermion = -2.0
            * coeff
                .iter()
                .zip(masses)
                .map(|(c, d)| {
                    let sum = (((p + a).powi(2) - p * p) / (d + p * p)).ln_1p()
                        + (((p - a).powi(2) - p * p) / (d + p * p)).ln_1p();
                    c * sum
                })
                .sum::<f64>();
        let action = bare * a * a / 2.0 + fermion;
        let stable = action + quartic * a.powi(4);
        let lower = target * a * a / 2.0;
        assert!(stable >= lower - 1e-13);
        println!("{a:.8},{action:.12},{stable:.12},{lower:.12}");
    }
}
