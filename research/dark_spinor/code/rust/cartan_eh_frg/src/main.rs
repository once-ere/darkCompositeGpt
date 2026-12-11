// Einstein–Hilbert functional renormalization group calculation in a two-
// coupling truncation. The dimensionless Newton and cosmological parameters
// are g and lambda.
use std::f64::consts::PI;

// Integrate the cutoff threshold functions on 0<=y<=1 using composite
// Simpson quadrature. The weighted variant inserts an extra factor 1-y.
fn threshold(n: i32, p: i32, w: f64, a: f64, weighted: bool, panels: usize) -> f64 {
    let step = 1.0 / panels as f64;
    let mut sum = 0.0;
    for i in 0..=panels {
        let y = i as f64 * step;
        let numerator = if weighted { a * (1.0 - y) } else { a };
        let weight = if i == 0 || i == panels {
            1.0
        } else if i % 2 == 0 {
            2.0
        } else {
            4.0
        };
        sum += weight * y.powi(n - 1) * numerator / (a + (1.0 - a) * y + w).powi(p);
    }
    sum * step / 3.0
}

// The admissibility bound keeps the denominator positive throughout the
// integration interval. Assemble the auxiliary coefficients for the
// anomalous dimension and both beta functions.
fn coefficients(lambda: f64, a: f64, panels: usize) -> [f64; 4] {
    assert!(2.0 * lambda < a.min(1.0));
    let threshold = |n, p, w| threshold(n, p, w, a, false, panels);
    let weighted = |n, p, w| self::threshold(n, p, w, a, true, panels);
    let w = -2.0 * lambda;
    let b1 = (-16.0 * threshold(1, 1, 0.0) - 24.0 * threshold(2, 2, 0.0)
        + 20.0 * threshold(1, 1, w)
        - 72.0 * threshold(2, 2, w))
        / (12.0 * PI);
    let b2 = -(20.0 * weighted(1, 1, w) - 72.0 * weighted(2, 2, w)) / (24.0 * PI);
    let l1 = (20.0 * threshold(2, 1, w) - 16.0 * threshold(2, 1, 0.0)) / (4.0 * PI);
    let l2 = -20.0 * weighted(2, 1, w) / (8.0 * PI);
    [b1, b2, l1, l2]
}

fn beta(g: f64, lambda: f64, a: f64, panels: usize) -> [f64; 2] {
    let [b1, b2, l1, l2] = coefficients(lambda, a, panels);
    let eta = g * b1 / (1.0 - g * b2);
    [(2.0 + eta) * g, g * (l1 + eta * l2) - (2.0 - eta) * lambda]
}

// For a nonzero Newton coupling its beta function vanishes when eta=-2.
// Eliminate g analytically and bisect only in lambda.
fn fixed_point(a: f64, panels: usize) -> (f64, f64) {
    let eliminate_g = |lambda| {
        let [b1, b2, l1, l2] = coefficients(lambda, a, panels);
        let g = -2.0 / (b1 - 2.0 * b2);
        (g, g * (l1 - 2.0 * l2) - 4.0 * lambda)
    };
    let (mut lower, mut upper) = (0.10, 0.30);
    assert!(eliminate_g(lower).1 > 0.0 && eliminate_g(upper).1 < 0.0);
    for _ in 0..50 {
        let mid = (lower + upper) / 2.0;
        if eliminate_g(mid).1 > 0.0 {
            lower = mid;
        } else {
            upper = mid;
        }
    }
    let lambda = (lower + upper) / 2.0;
    (eliminate_g(lambda).0, lambda)
}

// Central differences estimate the Jacobian of the beta functions. The
// critical exponents are the negatives of its eigenvalues; this benchmark
// has a complex conjugate pair.
fn stability(g: f64, lambda: f64, a: f64, panels: usize, step: f64) -> (f64, f64) {
    let gp = beta(g + step, lambda, a, panels);
    let gm = beta(g - step, lambda, a, panels);
    let lp = beta(g, lambda + step, a, panels);
    let lm = beta(g, lambda - step, a, panels);
    let m00 = (gp[0] - gm[0]) / (2.0 * step);
    let m10 = (gp[1] - gm[1]) / (2.0 * step);
    let m01 = (lp[0] - lm[0]) / (2.0 * step);
    let m11 = (lp[1] - lm[1]) / (2.0 * step);
    let half_trace = (m00 + m11) / 2.0;
    let determinant = m00 * m11 - m01 * m10;
    assert!(determinant > half_trace.powi(2));
    (-half_trace, (determinant - half_trace.powi(2)).sqrt())
}

fn main() {
    println!("regulator_amplitude,g,lambda,g_lambda,theta_real,theta_imag_abs,max_beta_abs,quadrature_difference,step_difference");
    for a in [0.75, 0.9, 1.0, 1.1, 1.25] {
        let (g, lambda) = fixed_point(a, 512);
        let (g_coarse, lambda_coarse) = fixed_point(a, 256);
        let (real, imag) = stability(g, lambda, a, 512, 0.000001);
        let (real_coarse, imag_coarse) = stability(g, lambda, a, 512, 0.000002);
        let quadrature = (g - g_coarse).abs().max((lambda - lambda_coarse).abs());
        let differentiation = (real - real_coarse).abs().max((imag - imag_coarse).abs());
        let residual = beta(g, lambda, a, 512)
            .into_iter()
            .map(f64::abs)
            .fold(0.0, f64::max);
        assert!(residual < 1e-12 && quadrature < 1e-9 && differentiation < 1e-7);
        println!("{a:.2},{g:.12},{lambda:.12},{:.12},{real:.12},{imag:.12},{residual:.4e},{quadrature:.4e},{differentiation:.4e}", g * lambda);
    }
}
