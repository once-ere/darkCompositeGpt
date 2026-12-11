//! Near-onset radiation-era cooling with the analytic Landau solution.
use std::f64::consts::PI;

const TCRIT: f64 = 0.184442650174;
const THERMAL_DERIVATIVE: f64 = 0.176453581910;
const B: f64 = 0.122891512656;
const A: f64 = TCRIT * THERMAL_DERIVATIVE;
const SEED: f64 = 1e-8;

fn scaled_source(u: f64, seed: f64) -> f64 {
    // Solve the inverse-square equation exactly up to the Dawson quadrature.
    // Keep the integrand scaled before exponentiation at larger u.
    let panels = 512;
    let h = u / f64::from(panels);
    let mut quadrature = (-u * u).exp() + 1.0;
    for i in 1..panels {
        let x = f64::from(i) * h;
        let weight = if i % 2 == 0 { 2.0 } else { 4.0 };
        quadrature += weight * (x * x - u * u).exp();
    }
    ((-u * u).exp() / (seed * seed) + 2.0 * h * quadrature / 3.0)
        .sqrt()
        .recip()
}

fn half_crossing(seed: f64) -> f64 {
    // The seed is already well below the stationary branch at u=0.25.
    let (mut lo, mut hi) = (0.25_f64, 8.0_f64);
    let residual = |u: f64| scaled_source(u, seed) / u.sqrt() - 0.5;
    assert!(residual(lo) < 0.0 && residual(hi) > 0.0);
    for _ in 0..44 {
        let mid = (lo + hi) / 2.0;
        if residual(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) / 2.0
}

fn main() {
    let cutoff = 1e3_f64; // GeV
    let bath_ratio = 0.5_f64;
    let visible_count = 106.75_f64;
    let planck = 1.2209e19_f64; // unreduced Planck mass, GeV
    let photon_tc = cutoff * TCRIT / bath_ratio;
    let h_c = (4.0 * PI.powi(3) * visible_count / 45.0).sqrt() * photon_tc.powi(2) / planck;
    let setup = |friction_over_cutoff: f64| {
        let ratio = cutoff / (friction_over_cutoff * h_c);
        let scale = (A / ratio).powf(0.25) / B.sqrt();
        (ratio, scale)
    };
    if std::env::args().nth(1).as_deref() == Some("--curve") {
        let (_, scale) = setup(1.0);
        println!("u,source,stationary");
        for i in 0..=125 {
            let u = f64::from(i) / 25.0;
            println!(
                "{u:.4},{:.12e},{:.12e}",
                scaled_source(u, SEED / scale),
                u.sqrt()
            );
        }
        return;
    }
    println!("DS-G95 photon_tc_gev={photon_tc:.12} hubble_tc_gev={h_c:.12e}");
    for gamma in [0.1, 1.0, 10.0] {
        let (ratio, scale) = setup(gamma);
        let u = half_crossing(SEED / scale);
        let n = u / (A * ratio).sqrt();
        let sigma = scale * scaled_source(u, SEED / scale);
        let fraction = -(-n).exp_m1();
        assert!((2.0 * sigma / (A * n / B).sqrt() - 1.0).abs() < 1e-11);
        println!("DS-G96 friction_over_cutoff={gamma} rate_over_hc={ratio:.12e} half_u={u:.12} half_n={n:.12e} thermal_fraction={fraction:.12e} half_sigma={sigma:.12e}");
    }
}
