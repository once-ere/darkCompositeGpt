// DS-B99r. Integrate the on-shell Pauli kernel against the positive
// transverse spectral measure constructed in DS-B99q.
use sl2_temporal_gap_response::quadrature::gauss;
use std::f64::consts::PI;

const M2: f64 = 0.25;
const THRESHOLD: f64 = 4.0 * M2;
const SLOPE: f64 = 0.01;

// Build continuum quadrature nodes (mass squared, spectral mass).
// Use ell=log(nu/threshold). The density in ell is independent of
// the external transfer. Avoid overflow when the mass exceeds f64.
fn cut(order: usize) -> Vec<(f64, f64)> {
    gauss(order, 0.0, 1.0)
        .into_iter()
        .map(|(u, w)| {
            let ell = (u / (1.0 - u)).powi(2);
            let beta = (-(-ell).exp_m1()).sqrt();
            let log_ratio = ell + 2.0 * beta.ln_1p();
            let weight = beta - beta.powi(3) / 3.0;
            // These are real and imaginary parts of the vector loop
            // on the upper lip of the timelike cut.
            let real =
                (-16.0 / 9.0 + 2.0 * beta * beta / 3.0 + weight * log_ratio) / (8.0 * PI * PI);
            let im = weight / (8.0 * PI);
            let mass =
                w * 2.0 * u / (1.0 - u).powi(3) * im / (PI * ((SLOPE - real).powi(2) + im * im));
            (THRESHOLD * ell.exp(), mass)
        })
        .collect()
}

// The remaining Feynman-parameter average int_0^1 dt/[eta+s t(1-t)].
// The s=0 value follows directly, so there is no division by zero.
fn parameter_average(s: f64, eta: f64) -> f64 {
    let y = s / (4.0 * eta);
    if y == 0.0 {
        1.0 / eta
    } else {
        y.sqrt().asinh() / (eta * (y * (1.0 + y)).sqrt())
    }
}

fn pauli(s: f64, cut: &[(f64, f64)], u_nodes: &[(f64, f64)]) -> (f64, f64) {
    let prefactor = M2 / (4.0 * PI * PI);
    let massless = prefactor * parameter_average(s, M2) / (2.0 * SLOPE);
    let mut continuous = 0.0;
    for &(nu, weight) in cut {
        if !nu.is_finite() {
            continue; // Kernel at infinite spectral mass is zero.
        }
        for &(u, w) in u_nodes {
            let eta = M2 + nu * (1.0 - u) / (u * u);
            continuous += weight * w * (1.0 - u) * parameter_average(s, eta);
        }
    }
    (massless, prefactor * continuous)
}

fn main() {
    let refined = cut(192);
    let coarse = cut(96);
    let u = gauss(128, 0.0, 1.0);
    let u_coarse = gauss(64, 0.0, 1.0);
    let total_mass = 1.0 / SLOPE + refined.iter().map(|(_, weight)| weight).sum::<f64>();
    println!("total_spectral_mass={total_mass:.12}");
    for s in [0.0, 1.0, 4.0, 16.0] {
        let (massless, continuous) = pauli(s, &refined, &u);
        let (_, check) = pauli(s, &coarse, &u_coarse);
        assert!((continuous - check).abs() < 1e-8);
        println!(
            "s={s} pole={massless:.12} continuous={continuous:.12} total={:.12}",
            massless + continuous
        );
    }
    println!("s,massless,continuum,total");
    for j in 0..=80 {
        let s = 0.01 * 1e4_f64.powf(f64::from(j) / 80.0);
        let (p, c) = pauli(s, &refined, &u);
        println!("{s:.10},{p:.12},{c:.12},{:.12}", p + c);
    }
}
