//! One-loop asymptotically-free rays with an allowed adjoint Yukawa term.
use std::f64::consts::PI;

fn main() {
    let curve = std::env::args().nth(1).as_deref() == Some("--curve");
    if curve {
        println!("adjoints,log_scale,gauge_alpha,yukawa_alpha,quartic_alpha");
    }
    // The ratios z and r are Yukawa coupling squared and quartic coupling
    // divided by gauge coupling squared. Solve their one-loop beta functions
    // on a fixed ray, for n Dirac adjoints.
    for n in [1.0_f64, 2.0] {
        let b = (21.0 - 8.0 * n) / 3.0;
        let z = (12.0 - b) / (4.0 + 4.0 * n);
        let q = 2.0 * b - 24.0 + 16.0 * n * z;
        let c = 12.0 - 16.0 * n * z * z;
        // Use the positive root of the scalar quadratic. The slopes are
        // derivatives of the reduced beta functions at that root and the
        // Yukawa fixed ratio.
        let discriminant = q * q - 88.0 * c;
        assert!(b > 0.0 && z > 0.0 && c < 0.0);
        let r = (-q + discriminant.sqrt()) / 44.0;
        let derivative_r = 44.0 * r + q;
        let derivative_z = 2.0 * (12.0 - b);
        assert!(r > 0.0 && derivative_r > 0.0 && derivative_z > 0.0);
        assert!((22.0 * r * r + q * r + c).abs() < 1e-13);
        let g0 = 0.4 * PI;
        // Integrate the gauge coupling analytically against the log scale t
        // and multiply by z and r to follow the ray.
        if curve {
            for point in 0..=120 {
                let t = f64::from(point);
                let gauge = g0 / (1.0 + b * g0 * t / (8.0 * PI * PI)) / (4.0 * PI);
                println!("{n},{t:.3},{gauge:.12},{:.12},{:.12}", z * gauge, r * gauge);
            }
            continue;
        }
        let g_late = g0 / (1.0 + b * g0 * 40.0 / (8.0 * PI * PI));
        assert!(g_late < g0 && r * g_late < r * g0 && z * g_late < z * g0);
        println!("DS-G83 adjoints={n} b={b:.12} z={z:.12} r={r:.12}");
        println!("DS-G84 adjoints={n} uv_slope_yukawa={derivative_z:.12} uv_slope_quartic={derivative_r:.12} mass_split_over_mz={:.12}", z.sqrt());
    }
}
