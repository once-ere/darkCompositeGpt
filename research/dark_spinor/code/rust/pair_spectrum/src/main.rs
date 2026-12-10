//! Independent quadrature and closed-form checks for the homogeneous pair response.
use std::f64::consts::PI;

fn kernel(u: f64, s: f64) -> (f64, f64) {
    if u == 0.0 {
        return (2.0 * s, 0.0);
    }
    let root = ((1.0 - u) * (1.0 + u)).sqrt();
    let angle = (s * u / root).atan();
    (2.0 * root * angle / u, -2.0 * u * angle / root)
}

fn integral(u: f64, s: f64) -> f64 {
    // This is midpoint quadrature of an algebraic integrand, not ODE evolution.
    const GRID: usize = 16384;
    let step = s / GRID as f64;
    let sum: f64 = (0..GRID)
        .map(|index| {
            let v = (index as f64 + 0.5) * step;
            1.0 / (1.0 - u * u + u * u * v * v)
        })
        .sum();
    2.0 * step * sum
}

fn main() {
    let lambda = 5.0 / (2.0 * PI * PI) * (4.0 * PI / 30.0) * 5_f64.ln();
    let d = (1.0 / lambda).sinh().recip();
    let s = 1.0_f64.hypot(d).recip();
    assert_eq!(kernel(0.0, s), (2.0 * s, 0.0));
    for u in [0.25, 0.5, 0.75, 0.9] {
        let (radial, phase) = kernel(u, s);
        let common = integral(u, s);
        assert!(radial > 0.0 && phase < 0.0);
        assert!((radial - (1.0 - u * u) * common).abs() < 1e-7);
        assert!((phase + u * u * common).abs() < 1e-7);
    }
    println!("DS-B11 closed real-frequency radial and phase kernel signs: PASS");

    let u = 1.0 - 1e-10;
    let root = ((1.0_f64 - u) * (1.0 + u)).sqrt();
    let (radial, phase) = kernel(u, s);
    assert!((radial / root - PI).abs() < 1e-4);
    assert!((phase * root + PI).abs() < 1e-4);
    println!("DS-B12 static phase zero and square-root threshold coefficients: PASS");
    println!(
        "Normalized single quasiparticle threshold d/wc={d:.12}; 2d/wc={:.12}",
        2.0 * d
    );
}
