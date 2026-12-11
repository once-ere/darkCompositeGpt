//! Match two neutral contact regulators at the same saddle and curvature.
use std::f64::consts::PI;

const MASS: f64 = 0.1;
const C: f64 = 3.0 / (PI * PI);

fn root(mut lo: f64, mut hi: f64, f: impl Fn(f64) -> f64) -> f64 {
    assert!(f(lo) > 0.0 && f(hi) < 0.0);
    for _ in 0..52 {
        let mid = (lo + hi) / 2.0;
        if f(mid) > 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) / 2.0
}

fn exponential_integral(n: i32, a: f64) -> f64 {
    // t=1/x in the proper-time integral with lower endpoint one.
    let end = (-a).exp();
    let panels = 32_768;
    let mut total = end;
    for i in 1..panels {
        let x = f64::from(i) / f64::from(panels);
        let weight = if i % 2 == 0 { 2.0 } else { 4.0 };
        total += weight * x.powi(n - 2) * (-a / x).exp();
    }
    total / (3.0 * f64::from(panels))
}

fn spatial_gap_integral(a: f64) -> f64 {
    ((1.0 + a).sqrt() - a * (1.0 / a.sqrt()).asinh()) / 2.0
}

fn spatial_determinant(a: f64) -> f64 {
    ((1.0 + a).sqrt() * (2.0 + a) - a * a * (1.0 / a.sqrt()).asinh()) / 8.0
}

fn main() {
    let m2 = MASS * MASS;
    let g3 = 1.25 / (C * spatial_gap_integral(m2));
    let a = root(m2, 1.0, |a| C * spatial_gap_integral(a) - 1.0 / g3);
    let s2 = a - m2;
    let curvature3 = C * s2 * ((1.0 / a.sqrt()).asinh() - 1.0 / (1.0 + a).sqrt());
    let potential3 = s2 / (2.0 * g3) - C * (spatial_determinant(a) - spatial_determinant(m2));

    let matched_a = root(0.01, 2.0, |z| {
        C * s2 / 2.0 * exponential_integral(1, z) - curvature3
    });
    let scale = (a / matched_a).sqrt();
    let scale_squared = scale * scale;
    let g_pt = 4.0 / (C * scale_squared * exponential_integral(2, matched_a));
    let curvature_pt = C * s2 / 2.0 * exponential_integral(1, matched_a);
    let potential_pt = s2 / (2.0 * g_pt)
        + C * scale.powi(4) / 8.0
            * (exponential_integral(3, matched_a) - exponential_integral(3, m2 / scale_squared));
    assert!((curvature_pt - curvature3).abs() < 2e-13);
    assert!((s2.sqrt() - 0.447798737522).abs() < 1e-12);
    assert!(potential3 < 0.0 && potential_pt < 0.0 && (potential_pt - potential3).abs() > 1e-5);
    println!("DS-G70 source={:.12} common_curvature={curvature3:.12} cutoff_ratio={scale:.12} coupling_spatial={g3:.12} coupling_proper_time_in_spatial_units={g_pt:.12}", s2.sqrt());
    println!("DS-G71 spatial_relative_energy={potential3:.12} proper_time_relative_energy={potential_pt:.12} difference={:.12}", potential_pt - potential3);
}
