//! Curvature response of the constant neutral contact condensate.
use std::f64::consts::PI;

const M2: f64 = 0.01;
const A: f64 = 3.0 / (4.0 * PI * PI);

fn j(n: i32, a: f64) -> f64 {
    // Map the proper-time integral [1,infinity) to the reciprocal variable.
    let panels = 16384;
    let mut sum = (-a).exp();
    for i in 1..panels {
        let u = f64::from(i) / f64::from(panels);
        let weight = if i % 2 == 0 { 2.0 } else { 4.0 };
        sum += weight * u.powi(n - 2) * (-a / u).exp();
    }
    sum / (3.0 * f64::from(panels))
}

fn saddle(curvature: f64, coupling: f64) -> f64 {
    let equation = |s2| A * (j(2, M2 + s2) - curvature / 12.0 * j(1, M2 + s2)) - 1.0 / coupling;
    let (mut lo, mut hi) = (0.0, 1.0);
    assert!(equation(lo) > 0.0 && equation(hi) < 0.0);
    for _ in 0..49 {
        let x = (lo + hi) / 2.0;
        if equation(x) > 0.0 {
            lo = x;
        } else {
            hi = x;
        }
    }
    (lo + hi) / 2.0
}

fn sphere_slope(epsilon: f64) -> f64 {
    // Normalize the squared Dirac heat trace by its flat leading term.
    // The integer index n=2,3,... adds the two Dirac signs.
    let heat = (2..=2400)
        .map(|n| {
            let n = f64::from(n);
            (n.powi(3) - n) * (-epsilon * n * n).exp()
        })
        .sum::<f64>();
    (2.0 * epsilon.powi(2) * heat - 1.0) / epsilon
}

fn main() {
    let g = 1.25 / (A * j(2, M2));
    let s2 = saddle(0.0, g);
    let sigma = s2.sqrt();
    let v = s2 / (2.0 * g) + A / 2.0 * (j(3, M2 + s2) - j(3, M2));
    let c_r = A / 24.0 * (j(2, M2) - j(2, M2 + s2));
    let step = 1e-4;
    let derivative = (saddle(step, g) - saddle(-step, g)) / (2.0 * step);
    let slope = sphere_slope(0.001);
    assert!((slope + 1.0).abs() < 0.001);
    assert!((sphere_slope(0.00025) + 1.0).abs() < (slope + 1.0).abs());
    assert!(v < 0.0 && c_r > 0.0 && (derivative + 1.0 / 12.0).abs() < 1e-7);
    if std::env::args().nth(1).as_deref() == Some("--curve") {
        println!("curvature,source_squared,linear_source_squared");
        for i in -24..=24 {
            let rho = f64::from(i) * 0.0001;
            println!("{rho:.12},{:.12},{:.12}", saddle(rho, g), s2 - rho / 12.0);
        }
        return;
    }
    println!(
        "DS-G80 normalized_sphere_heat_slope={slope:.12} local_coefficient_per_r=-0.083333333333"
    );
    println!("DS-G81 source={sigma:.12} vacuum_difference={v:.12} curvature_coefficient={c_r:.12} response_d_sigma2_d_r={derivative:.12}");
}
