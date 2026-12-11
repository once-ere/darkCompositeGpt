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
    if std::env::args().nth(1).as_deref() == Some("--external-frequency") {
        external_frequency();
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--continuous-transfer") {
        continuous_transfer();
        return;
    }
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

// DS-B95. Remove the representative transfer from the scalar gap
// projection. The gap itself is still a constant on the radial shell.
#[derive(Clone, Copy)]
struct Mesh {
    radial: u32,
    frequency: u32,
    transfer: u32,
    patch: u32,
}

fn screened_transfer(gap: f64, q2: f64, nu2: f64, panels: u32) -> (f64, f64, f64) {
    let ratio = 1.0 / (4.0 * gap * gap);
    let w2 = V * V * q2 * ratio;
    let alpha2 = nu2 * ratio;
    let direction_scale = (1.0 + alpha2).sqrt() / w2.sqrt();
    let step = direction_scale.recip().asinh() / f64::from(panels);
    let (mut chi, mut kt, mut left) = (0.0, 0.0, 0.0);
    // The angular current response can be concentrated at x much
    // smaller than a uniform mesh step. Map x=x_scale*sinh(t) to
    // resolve the gap or frequency scale, and use exact cell lengths.
    for i in 0..panels {
        let base = f64::from(i) * step;
        let x2 = (direction_scale * (base + 0.5 * step).sinh()).powi(2);
        let right = direction_scale * (base + step).sinh();
        let weight = right - left;
        let d2 = w2 * x2;
        let patch = paired_patch_factor(alpha2 + d2);
        chi += weight * d2 * patch;
        kt += weight * 1.5 * (1.0 - x2) * alpha2 * patch;
        left = right;
    }
    let screened_density = 1.0 / (q2 + CHI_N * chi);
    let current = K_DIA * kt;
    let f = 0.7 / (1.0 + nu2 / (0.15_f64 * 0.15));
    let free_covariance = 1.0 / (q2 + nu2) + f;
    let screened_current = free_covariance / (1.0 + free_covariance * current);
    let vertex = 1.0 / (1.0 + f * current);
    (screened_density, screened_current, vertex)
}

fn projected_exchange(gap: f64, xi: f64, nu2: f64, mesh: Mesh) -> (f64, f64) {
    let momentum = (KF * KF + 2.0 * MASS * xi).sqrt();
    let q_max = KF + momentum;
    // Use the exact energy difference to avoid cancellation at the Fermi surface.
    let q_min = 2.0 * MASS * xi.abs() / q_max;
    let log_min = 2.0 * q_min.ln();
    let log_max = 2.0 * q_max.ln();
    let step = (log_max - log_min) / f64::from(mesh.transfer);
    let (mut longitudinal, mut transverse) = (0.0, 0.0);
    // ds=s d(log s) absorbs the explicit unscreened s^-1 singularity.
    for i in 0..mesh.transfer {
        let s = (log_min + (f64::from(i) + 0.5) * step).exp();
        let (density, current, _) = screened_transfer(gap, s, nu2, mesh.patch);
        longitudinal += s * density;
        transverse += s * current;
    }
    let factor = step * G2 * DOS / (4.0 * KF * momentum);
    (
        factor * longitudinal,
        factor * COUPLING_ANGLE * V * V * transverse,
    )
}

fn continuous_strength(log_gap: f64, mesh: Mesh) -> (f64, f64) {
    frequency_strength(log_gap, 0.0, mesh)
}

// Keep the internal fermion frequency in the denominator, but evaluate
// both signed transfer frequencies in the exchange propagators.
fn frequency_strength(log_gap: f64, omega: f64, mesh: Mesh) -> (f64, f64) {
    let gap = SHELL * (-log_gap).exp();
    // xi=gap*sinh(u) and nu=sqrt(xi^2+gap^2)*tan(theta) cancel
    // the anomalous propagator weight in the projected gap integral.
    let extent = (SHELL / gap).asinh();
    let step = 1.0 / f64::from(mesh.radial);
    let frequency_step = PI / (2.0 * f64::from(mesh.frequency));
    let (mut longitudinal, mut transverse) = (0.0, 0.0);
    for i in 0..mesh.radial {
        // u=extent*t^2 resolves the remaining integrable logarithm at xi=0.
        let t = (f64::from(i) + 0.5) * step;
        let u = extent * t * t;
        let radial_weight = 2.0 * extent * t * step;
        let xi = gap * u.sinh();
        let energy = gap * u.cosh();
        for j in 0..mesh.frequency {
            let theta = (f64::from(j) + 0.5) * frequency_step;
            let internal = energy * theta.tan();
            let transfers = [(internal - omega).powi(2), (internal + omega).powi(2)];
            let cases = if omega == 0.0 { 1 } else { 2 };
            for transfer in &transfers[..cases] {
                let plus = projected_exchange(gap, xi, *transfer, mesh);
                let minus = projected_exchange(gap, -xi, *transfer, mesh);
                longitudinal += radial_weight * (plus.0 + minus.0) / cases as f64;
                transverse += radial_weight * (plus.1 + minus.1) / cases as f64;
            }
        }
    }
    let scale = 1.0 / (2.0 * f64::from(mesh.frequency));
    (scale * longitudinal, scale * transverse)
}

fn continuous_transfer() {
    let grids = [
        Mesh {
            radial: 20,
            frequency: 12,
            transfer: 24,
            patch: 12,
        },
        Mesh {
            radial: 32,
            frequency: 20,
            transfer: 36,
            patch: 18,
        },
        Mesh {
            radial: 44,
            frequency: 28,
            transfer: 56,
            patch: 28,
        },
        Mesh {
            radial: 64,
            frequency: 48,
            transfer: 80,
            patch: 40,
        },
        Mesh {
            radial: 96,
            frequency: 72,
            transfer: 112,
            patch: 56,
        },
        Mesh {
            radial: 128,
            frequency: 96,
            transfer: 160,
            patch: 72,
        },
    ];
    println!("DS-B95 mesh,log_gap,gap,longitudinal,transverse,probe_vertex");
    for (index, grid) in grids.into_iter().enumerate() {
        let (mut low, mut high) = (8.0, 90.0);
        let below = continuous_strength(low, grid);
        let above = continuous_strength(high, grid);
        assert!(below.0 + below.1 < 1.0 && above.0 + above.1 > 1.0);
        for _ in 0..18 {
            let log_gap = (low + high) / 2.0;
            let r = continuous_strength(log_gap, grid);
            if r.0 + r.1 < 1.0 {
                low = log_gap;
            } else {
                high = log_gap;
            }
        }
        let log_gap = (low + high) / 2.0;
        let gap = SHELL * (-log_gap).exp();
        let (longitudinal, transverse) = continuous_strength(log_gap, grid);
        let vertex = screened_transfer(gap, Q * Q, NU * NU, 1024).2;
        println!(
            "{},{log_gap:.9},{gap:.12e},{longitudinal:.9},{transverse:.9},{vertex:.12}",
            index + 1
        );
    }
    println!("DS-B95 log_gap,longitudinal,transverse,total");
    for l in [8.0, 16.0, 24.0, 32.0, 40.0, 48.0, 56.0] {
        let (dl, dt) = continuous_strength(l, grids[1]);
        println!("{l:.0},{dl:.9},{dt:.9},{:.9}", dl + dt);
    }
}

/// DS-B96. In the large-external-frequency limit the density exchange
/// is the bare Coulomb covariance and the transverse term goes to zero.
/// Integrate the transfer and internal frequency analytically first.
fn high_frequency_limit(gap: f64, panels: u32) -> f64 {
    let extent = (SHELL / gap).asinh();
    let dt = 1.0 / f64::from(panels);
    let mut integral = 0.0;
    for i in 0..panels {
        let t = (f64::from(i) + 0.5) * dt;
        let xi = gap * (extent * t * t).sinh();
        for sign in [-1.0, 1.0] {
            let p = (KF * KF + 2.0 * MASS * sign * xi).sqrt();
            let log_ratio = 4.0 * (KF + p).ln() - 2.0 * (2.0 * MASS * xi).ln();
            integral += 2.0 * extent * t * dt * G2 * DOS / (8.0 * KF * p) * log_ratio;
        }
    }
    integral
}

/// Replace p by its upper bound in the positive weight, replace KF+p
/// by its lower bound in the logarithm, and use sinh(u) <= exp(u)/2.
fn high_frequency_lower_bound(gap: f64) -> f64 {
    let extent = (SHELL / gap).asinh();
    let max_p = (KF * KF + 2.0 * MASS * SHELL).sqrt();
    let min_sum = KF + (KF * KF - 2.0 * MASS * SHELL).sqrt();
    let log_constant = 4.0 * min_sum.ln() - 2.0 * (MASS * gap).ln();
    G2 * DOS / (4.0 * KF * max_p) * extent * (log_constant - extent)
}

fn external_frequency() {
    // Freeze the reference trial gap at the independently computed DS-B95 root.
    let log_gap: f64 = 28.638;
    let gap = SHELL * (-log_gap).exp();
    let mesh = Mesh {
        radial: 56,
        frequency: 40,
        transfer: 68,
        patch: 36,
    };
    println!("omega_over_gap,omega,longitudinal,transverse,total");
    for ratio in [
        0.0,
        0.1,
        1.0,
        10.0,
        100.0,
        1.0e4,
        1.0e8,
        0.1 / gap,
        10.0 / gap,
    ] {
        let omega = gap * ratio;
        let (l, t) = frequency_strength(log_gap, omega, mesh);
        println!("{ratio:.12e},{omega:.12e},{l:.12},{t:.12},{:.12}", l + t);
    }
    let limit = high_frequency_limit(gap, 65_536);
    let bound = high_frequency_lower_bound(gap);
    assert!((limit - high_frequency_limit(gap, 32_768)).abs() < 1e-7);
    assert!(limit > bound && bound > 1.0);
    println!("large-frequency ratio {limit:.12}, analytic lower bound {bound:.12}");
}
