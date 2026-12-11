//! Proper-time pole and conditional absolute abundance of its excitations.
use std::f64::consts::PI;

const NC: f64 = 3.0;
const MASS: f64 = 0.1;
const CUTOFF: f64 = 1e3; // GeV
const ENTROPY_COUNT: f64 = 106.75;
const T_RATIO: f64 = 0.5;
const CONVERSION: f64 = 2891.2 / 1.053672e-5; // GeV^-1

fn simpson(high: f64, n: u32, func: impl Fn(f64) -> f64) -> f64 {
    let h = high / f64::from(n);
    let mut total = func(0.0) + func(high);
    for i in 1..n {
        let weight = if i % 2 == 0 { 2.0 } else { 4.0 };
        total += weight * func(h * f64::from(i));
    }
    total * h / 3.0
}

fn j(n: i32, x: f64) -> f64 {
    // Reciprocal proper time puts the lower cutoff and infinity on [0,1].
    simpson(1.0, 4096, |u| {
        if u == 0.0 {
            0.0
        } else {
            u.powi(n - 2) * (-x / u).exp()
        }
    })
}

fn root(low: f64, high: f64, func: impl Fn(f64) -> f64) -> f64 {
    let (mut lo, mut hi) = (low, high);
    assert!(func(lo) < 0.0 && func(hi) > 0.0);
    for _ in 0..43 {
        let mid = (lo + hi) / 2.0;
        if func(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) / 2.0
}

fn momentum_density(mass: f64, temperature: f64) -> f64 {
    let x = mass / temperature;
    temperature.powi(3) / (2.0 * PI * PI) * simpson(54.0, 1600, |p| p * p / (p.hypot(x).exp_m1()))
}

fn entropy(temperature: f64) -> f64 {
    2.0 * PI * PI / 45.0 * ENTROPY_COUNT * temperature.powi(3)
}

fn main() {
    let a = NC / (4.0 * PI * PI);
    let inv_g = a * j(2, MASS * MASS) / 1.25;
    let sigma2 = root(0.0, 1.0, |s| inv_g - a * j(2, MASS * MASS + s));
    let sigma = sigma2.sqrt();
    let eff2 = MASS * MASS + sigma2;
    let threshold = 2.0 * CUTOFF * eff2.sqrt();
    let pole = 2.0 * CUTOFF * sigma;
    let residue =
        |q2: f64| NC / (8.0 * PI * PI) * simpson(1.0, 96, |u| j(1, eff2 + u * (1.0 - u) * q2));
    let z_pole = residue(-4.0 * sigma2);
    let inv_prop = |q2: f64| (q2 + 4.0 * sigma2) * residue(q2);
    let h = 1e-5;
    let z_numeric = (inv_prop(-4.0 * sigma2 + h) - inv_prop(-4.0 * sigma2 - h)) / (2.0 * h);
    let delta_v =
        CUTOFF.powi(4) * (sigma2 * inv_g / 2.0 + a / 2.0 * (j(3, eff2) - j(3, MASS * MASS)));
    assert!(pole < threshold && z_pole > 0.0 && (z_numeric - z_pole).abs() < 1e-8);
    // Two equally massive charged Dirac constituents have charges +1 and -1.
    // Normalize the two-photon couplings as -g/4 times the respective invariant.
    let tau = sigma2 / eff2;
    let f = tau.sqrt().asin().powi(2);
    let form_s = 2.0 * (tau + (tau - 1.0) * f) / tau.powi(2);
    let form_p = 2.0 * f / tau;
    let alpha = 0.1;
    let common = alpha / (PI * CUTOFF * eff2 * z_pole.sqrt());
    let gs = common * sigma * form_s;
    let gp = common * MASS * form_p;
    // In the back-to-back linear polarization basis (xx, xy, yx, yy),
    // scalar and dual field strengths have orthogonal polarization tensors.
    let scalar = [1, 0, 0, 1];
    let dual = [0, 1, -1, 0];
    assert_eq!(
        scalar
            .into_iter()
            .zip(dual)
            .map(|(a, b)| a * b)
            .sum::<i32>(),
        0
    );
    let width = (gs * gs + gp * gp) * pole.powi(3) / (64.0 * PI);
    let dark_initial = 0.05 * CUTOFF;
    let temperature_gamma = dark_initial / T_RATIO;
    let h_free =
        (4.0 * PI.powi(3) * ENTROPY_COUNT / 45.0).sqrt() * temperature_gamma.powi(2) / 1.2209e19;
    let yield_number = momentum_density(pole, dark_initial) / entropy(temperature_gamma);
    let hypothetical = CONVERSION * pole * yield_number;
    // Late thermal production bound under the specified inverse-decay-only
    // hypothesis. E>= (m+p)/sqrt(2), E>=m, and Td/Tgamma<=0.5.
    let dark_max = 2.348e-13;
    let gamma_ratio = 0.5;
    let visible_entropy_lower_count = 3.91;
    let n_pref = (2.0_f64.sqrt() * gamma_ratio).powi(3)
        / (PI * PI * (2.0 * PI * PI * visible_entropy_lower_count / 45.0));
    // For E/T > log(2), the Bose factor is at most 2 exp(-E/T).
    let log_eq = n_pref.ln() + 2.0_f64.ln() - pole / (2.0_f64.sqrt() * dark_max);
    let hubble0 = 100.0 * 0.674 / (3.0856775814913673e19) * 6.582119569e-25;
    let vacuum = 0.685_f64;
    let reference_vacuum = vacuum * 0.674_f64.powi(2) * 1.053672e-5 * (1.973269804e-14_f64).powi(3);
    let matching_ratio = reference_vacuum / delta_v.abs();
    assert!((matching_ratio / 1e-55 - 1.11).abs() < 0.02);

    let matter = 1.0 - vacuum;
    let age_argument = (vacuum / matter).sqrt();
    let dt = 2.0 / (3.0 * hubble0 * vacuum.sqrt())
        * (age_argument.asinh() - (age_argument / 2.0_f64.powf(1.5)).asinh());
    let log_primordial = -width * dt / 2.0;
    let upper_log_omega =
        (log_eq.max(log_primordial) + 2.0_f64.ln() + (CONVERSION * pole).ln()) / 10.0_f64.ln();
    if std::env::args().nth(1).as_deref() == Some("--curve") {
        println!("dark_z,stationary_yield");
        for i in 0..=70 {
            let temperature = 10.0 + f64::from(i);
            // This density treats the zero-temperature pole as fixed.
            println!(
                "{:.8},{:.12e}",
                pole / temperature,
                momentum_density(pole, temperature) / entropy(temperature / T_RATIO)
            );
        }
        return;
    }
    assert!(width / h_free > 1e9 && upper_log_omega < -1e14);
    println!("DS-G99a sigma={sigma:.12} pole_gev={pole:.9} threshold_gev={threshold:.9} pole_kinetic_Z={z_pole:.12} delta_v_gev4={delta_v:.9e}");

    println!("DS-G99a reference_vacuum_density_gev4={reference_vacuum:.12e} ratio_to_contact_difference={matching_ratio:.12e}");
    println!("DS-G99b scalar_coupling_gev_inv={gs:.12e} pseudoscalar_coupling_gev_inv={gp:.12e} width_gev={width:.12e} width_over_h={:.12e}",width/h_free);
    println!("DS-G99c reference_equilibrium_yield={yield_number:.12e} hypothetical_stable_omega_h2={hypothetical:.12e} late_log10_omega_h2_upper={upper_log_omega:.9e}");
}
