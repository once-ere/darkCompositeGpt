//! Covariantly regulated constant neutral-pseudoscalar saddle and vacuum stress.
use std::f64::consts::PI;

const COLORS: f64 = 3.0;
const BARE_MASS: f64 = 0.1;

// After mapping the proper-time interval to the unit interval, apply
// composite Simpson quadrature with an even panel count.
fn integrate(f: impl Fn(f64) -> f64) -> f64 {
    let n = 16_384;
    let mut sum = f(0.0) + f(1.0);
    for i in 1..n {
        let weight = if i % 2 == 0 { 2.0 } else { 4.0 };
        sum += weight * f(f64::from(i) / f64::from(n));
    }
    sum / (3.0 * f64::from(n))
}

// Evaluate the cutoff exponential integral of order two. Its value at zero
// order parameter fixes the critical inverse coupling.
fn j_two(mass_squared: f64) -> f64 {
    integrate(|x| {
        if x == 0.0 {
            0.0
        } else {
            (-mass_squared / x).exp()
        }
    })
}

// The first derivative of the order-two integral with respect to mass
// squared gives minus the order-one integral.
fn j_one(mass_squared: f64) -> f64 {
    integrate(|x| {
        if x == 0.0 {
            0.0
        } else {
            (-mass_squared / x).exp() / x
        }
    })
}

// Use the normal-phase loop integral as the additive reference. Combine the
// exponential difference before quadrature.
fn potential(s: f64, g: f64) -> f64 {
    let loop_difference = integrate(|x| {
        if x == 0.0 {
            0.0
        } else {
            x * (-BARE_MASS.powi(2) / x).exp() * (-s * s / x).exp_m1()
        }
    });
    s * s / (2.0 * g) + COLORS / (8.0 * PI * PI) * loop_difference
}

fn main() {
    let m2 = BARE_MASS * BARE_MASS;
    let a = COLORS / (4.0 * PI * PI);
    let critical = 1.0 / (a * j_two(m2));
    let g = 1.25 * critical;
    // Bisect in squared pseudoscalar amplitude. Check the analytic Hessian
    // against nearby potential values at the resulting saddle.
    let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
    assert!(a * j_two(m2 + hi) < 1.0 / g);
    for _ in 0..50 {
        let t = (lo + hi) / 2.0;
        if a * j_two(m2 + t) > 1.0 / g {
            lo = t;
        } else {
            hi = t;
        }
    }
    let s2 = (lo + hi) / 2.0;
    let gap = s2.sqrt();
    let curvature = 2.0 * a * s2 * j_one(m2 + s2);
    let energy = potential(gap, g);
    let phase_split = 1e-4;
    let numerical_curvature = (potential(gap + phase_split, g) - 2.0 * energy
        + potential(gap - phase_split, g))
        / phase_split.powi(2);
    assert!(potential(gap, 0.95 * critical) > 0.0);
    assert!(energy < 0.0 && curvature > 0.0);
    assert!((curvature - numerical_curvature).abs() < 1e-7);
    assert!(potential(0.0, g) == 0.0 && potential(-gap, g) == energy);
    if std::env::args().nth(1).as_deref() == Some("--curve") {
        println!("s,below_critical,above_critical");
        for i in -72..=72 {
            let s = f64::from(i) / 100.0;
            println!(
                "{s:.4},{:.12},{:.12}",
                potential(s, 0.95 * critical),
                potential(s, g)
            );
        }
        return;
    }
    println!("DS-G68 critical_g={critical:.12} saddle={gap:.12} curvature={curvature:.12}");
    println!(
        "DS-G69 relative_energy={energy:.12} relative_pressure={:.12}",
        -energy
    );
}
