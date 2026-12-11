// DS-B94. Constant-gap, fixed-transfer gauge exchange projection.
// Every polarization at the solution is recomputed with that gap.
use sl2_normal_response::paired_patch_factor;
use std::f64::consts::PI;

const MASS: f64 = 3.0;
const KF: f64 = 2.0;
const G2: f64 = 0.16;
const V: f64 = KF / MASS;
const DOS: f64 = MASS * KF / (2.0 * PI * PI);
const CHI_N: f64 = 2.0 * G2 * DOS;
const K_DIA: f64 = CHI_N * V * V / 3.0;
const Q: f64 = 0.4;
const NU: f64 = 0.08;
const COUPLING_ANGLE: f64 = 0.5;
const SHELL: f64 = 0.1;
const MAXWELL: f64 = Q * Q + NU * NU;
const AUXILIARY: f64 = 0.7 / (1.0 + (NU / 0.15) * (NU / 0.15));
const FREE_TRANSVERSE: f64 = 1.0 / MAXWELL + AUXILIARY;

fn midpoint(f: impl Fn(f64) -> f64) -> f64 {
    let n = 8192;
    let h = 1.0 / f64::from(n);
    (0..n).map(|i| f((f64::from(i) + 0.5) * h)).sum::<f64>() * h
}

fn polarization(gap: f64) -> (f64, f64) {
    // The zero-gap limits avoid multiplying zero and infinity at the
    // endpoint of the angular integral.
    if gap == 0.0 {
        return (
            CHI_N,
            K_DIA
                * midpoint(|x| {
                    let d = V * Q * x;
                    1.5 * (1.0 - x * x) * NU * NU / (NU * NU + d * d)
                }),
        );
    }
    let w = V * Q / (2.0 * gap);
    let alpha = NU / (2.0 * gap);
    let density = midpoint(|x| {
        let d = w * x;
        d * d * paired_patch_factor(d * d)
    });
    let transverse = midpoint(|x| {
        let d = w * x;
        1.5 * alpha * alpha * (1.0 - x * x) * paired_patch_factor(alpha * alpha + d * d)
    });
    (CHI_N * density, K_DIA * transverse)
}

struct Response {
    density: f64,
    current: f64,
    longitudinal: f64,
    transverse: f64,
    current_covariance: f64,
    vertex: f64,
    strength: f64,
}

fn strength(longitudinal: f64, current_covariance: f64) -> f64 {
    G2 * DOS * (longitudinal + COUPLING_ANGLE * V * V * current_covariance)
}

fn response(gap: f64) -> Response {
    let (density, current) = polarization(gap);
    let longitudinal = 1.0 / (Q * Q + density);
    // Integrating the auxiliary transverse field gives a reduced
    // Maxwell polarization and a conditional vertex multiplier.
    let vertex = 1.0 / (1.0 + AUXILIARY * current);
    let transverse = 1.0 / (MAXWELL + vertex * current);
    let current_covariance = 1.0 / (1.0 / FREE_TRANSVERSE + current);
    Response {
        density,
        current,
        longitudinal,
        transverse,
        current_covariance,
        vertex,
        strength: strength(longitudinal, current_covariance),
    }
}

fn residual(gap: f64) -> f64 {
    response(gap).strength * (SHELL / gap).asinh() - 1.0
}

fn main() {
    // Uniform polarization bounds confine every nonzero root. On the
    // enclosing interval compare log derivatives to certify uniqueness.
    let min_strength = strength(1.0 / (Q * Q + CHI_N), 1.0 / (1.0 / FREE_TRANSVERSE + K_DIA));
    let max_strength = strength(1.0 / (Q * Q), FREE_TRANSVERSE);
    let min_gap = SHELL / min_strength.recip().sinh();
    let max_gap = SHELL / max_strength.recip().sinh();
    let (mut low, mut high): (f64, f64) = (0.0038, 0.015);
    assert!(low < min_gap && max_gap < high);
    let deficit = CHI_N * (2.0 * high / (V * Q)) * PI * PI / 4.0;
    let density_bound = 2.0 * deficit / (Q * Q + CHI_N - deficit);
    let x = NU / (2.0 * high);
    let transverse_bound = 2.0 * FREE_TRANSVERSE * K_DIA * x.asinh() / (x * (1.0 + x * x).sqrt());
    let susceptibility_bound = SHELL / SHELL.hypot(high) / (SHELL / low).asinh();
    assert!(density_bound.max(transverse_bound) < susceptibility_bound);
    assert!(residual(low) > 0.0 && residual(high) < 0.0);
    println!("DS-B94 admissible_gap={min_gap:.12},{max_gap:.12}");
    println!("DS-B94 logarithmic_derivatives={density_bound:.12},{transverse_bound:.12},{susceptibility_bound:.12}");
    for _ in 0..42 {
        let mid = (low + high) / 2.0;
        if residual(mid) > 0.0 {
            low = mid;
        } else {
            high = mid;
        }
    }
    let gap = (low + high) / 2.0;
    let r = response(gap);
    assert!(
        (r.current_covariance - (r.vertex * r.vertex * r.transverse + AUXILIARY * r.vertex)).abs()
            < 1e-12
    );
    let (frozen_density, _) = polarization(0.0);
    let frozen = SHELL / response(0.0).strength.recip().sinh();
    assert!(residual(gap).abs() < 1.0e-11 && gap > frozen && r.density < frozen_density);
    println!("DS-B94 gap={gap:.12} chi={:.12} K_T={:.12} D00={:.12} D_T={:.12} W_T={:.12} vertex={:.12} frozen_gap={frozen:.12}",
        r.density, r.current, r.longitudinal, r.transverse, r.current_covariance, r.vertex);
    println!("gap,residual,vertex,K_T");
    for i in 0..=24 {
        let gap = 0.0038 + f64::from(i) * (0.015 - 0.0038) / 24.0;
        let r = response(gap);
        println!(
            "{gap:.9},{:.12},{:.12},{:.12}",
            residual(gap),
            r.vertex,
            r.current
        );
    }
}
