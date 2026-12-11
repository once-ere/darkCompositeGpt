//! Match the additive vacuum term to the specified late Friedmann geometry.
use std::f64::consts::PI;
const A: f64 = 3.0 / (4.0 * PI * PI);
const MASS2: f64 = 0.01;
const CUT: f64 = 1000.0;

fn j(n: i32, x: f64) -> f64 {
    // u is the reciprocal of dimensionless proper time.
    let panels = 8192;
    let integrand = |u: f64| {
        if u == 0.0 {
            0.0
        } else {
            u.powi(n - 2) * (-x / u).exp()
        }
    };
    let mut total = integrand(1.0);
    for i in 1..panels {
        total += if i % 2 == 0 { 2.0 } else { 4.0 } * integrand(f64::from(i) / f64::from(panels));
    }
    total / (3.0 * f64::from(panels))
}

fn stationary(inv_g: f64) -> f64 {
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..49 {
        let s = (lo + hi) / 2.0;
        if a_force(s, inv_g) < 0.0 {
            lo = s;
        } else {
            hi = s;
        }
    }
    (lo + hi) / 2.0
}

fn a_force(s: f64, inv_g: f64) -> f64 {
    inv_g - A * j(2, MASS2 + s)
}

fn low_loop(s: f64, q: f64) -> f64 {
    // q=mu/Lambda; below the separation scale uses t>=1/q².
    let lower = 1.0 / (q * q);
    A / 2.0 * lower.powi(-2) * (j(3, lower * (MASS2 + s)) - j(3, lower * MASS2))
}

fn main() {
    let inv_g = A * j(2, MASS2) / 1.25;
    let s = stationary(inv_g);
    let delta = CUT.powi(4) * (s * inv_g / 2.0 + low_loop(s, 1.0));
    let h0 = 67.4 / 3.0856775814913673e19 * 6.582119569e-25;
    let reduced = (1.2209e19_f64 / (8.0 * PI).sqrt()).powi(2);
    let target = 3.0 * reduced * h0 * h0 * 0.685;
    let reference = -delta + target;
    let c = CUT.powi(2) * A / 24.0 * (j(2, MASS2) - j(2, MASS2 + s));
    let q = 0.5_f64;
    let lower = 1.0 / q.powi(2);
    let slope = A * lower.powi(-2) * ((-lower * (MASS2 + s)).exp() - (-lower * MASS2).exp());
    let e = 1e-5_f64;
    let numeric = (low_loop(s, q * e.exp()) - low_loop(s, q * (-e).exp())) / (2.0 * e);
    assert!((slope - numeric).abs() < 1e-11 && target > 0.0 && delta < 0.0);
    if std::env::args().nth(1).as_deref() == Some("--curve") {
        println!("mu_over_cutoff,low_loop,matching_compensation");
        for i in 5..=100 {
            let q = f64::from(i) / 100.0;
            let l = low_loop(s, q);
            println!("{q:.6},{l:.12e},{:.12e}", target / CUT.powi(4) - l);
        }
        return;
    }
    println!("DS-G99d rho_target_gev4={target:.12e} contact_shift_gev4={delta:.12e} symmetric_reference_leading_gev4={reference:.12e} relative_precision={:.12e}",target/delta.abs());
    println!(
        "DS-G99e dimensionless_low_loop_slope_at_half={slope:.12e} compensation_slope={:.12e}",
        -slope
    );
    println!("DS-G99f curvature_coefficient_gev2={c:.12e} bare_to_physical_planck_squared_offset_fraction={:.12e}",2.0*c/reduced);
}
