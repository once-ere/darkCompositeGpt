// DS-B80. Dynamical transverse feedback in a two-momentum-patch projection.
use std::f64::consts::PI;

const T: f64 = 0.006;
const Q: f64 = 0.8;
const PATCH_XI: f64 = 0.18;
const LAMBDA: f64 = 0.0015;
const F_ZERO: f64 = 0.7;
const F_ROLLOFF: f64 = 0.15;
const CHARGE_SQUARED: f64 = 0.15;
const SPEED: f64 = 4.0;
const DIAMAGNETIC: f64 = 0.25;
const CURRENT_WEIGHT: f64 = 0.01;
const TARGET: f64 = 0.025;

// The two unknowns are the projected anomalous self-energy (gap field) and
// Z, the coefficient multiplying the fermion frequency. Their ratio gives
// the reported projected gap.
#[derive(Clone, Copy)]
struct Saddle {
    gap: f64,
    z: f64,
}

// The exchange is the quadratic form of the two-field propagator against the
// common current. The photon is its gauge-field diagonal entry. The vertex
// is the induced current factor.
struct Screen {
    exchange: f64,
    photon: f64,
    vertex: f64,
}

fn screen(index: usize, s: Saddle) -> Screen {
    let nu = 2.0 * PI * T * index as f64;
    let e = s.gap.hypot(PATCH_XI) / s.z;
    let chi = (s.gap * s.gap - PATCH_XI * PATCH_XI) / (s.gap * s.gap + PATCH_XI * PATCH_XI);
    let thermal = e / (2.0 * T);
    // The spectral trace uses opposite shifted dispersions. The equal-
    // energy terms reduce to the derivative of occupation at index zero.
    let opposite = -(1.0 - chi) * 2.0 * e * thermal.tanh() / (nu * nu + 4.0 * e * e);
    let same = if index == 0 {
        -(1.0 + chi) / (4.0 * T * thermal.cosh().powi(2))
    } else {
        0.0
    };
    let ring = DIAMAGNETIC + CURRENT_WEIGHT * (opposite + same) / (s.z * s.z);
    assert!(ring > 0.0);
    // Invert the coupled transverse quadratic form using its scalar Schur
    // complement. The symbols m and f denote the bare inverse gauge
    // propagator and the auxiliary current kernel.
    let m = (Q * Q + (nu / SPEED).powi(2)) / (4.0 * PI * CHARGE_SQUARED);
    let f = F_ZERO / (1.0 + (nu / F_ROLLOFF).powi(2));
    let vertex = 1.0 / (1.0 + f * ring);
    Screen {
        exchange: 1.0 / (1.0 / (1.0 / m + f) + ring),
        photon: 1.0 / (m + vertex * ring),
        vertex,
    }
}

// Evaluate one iteration at the first external fermion frequency. The
// comparison mode fixes the screening at the reference state while updating
// the same two fermion unknowns.
fn forward(n: usize, s: Saddle, frozen: bool) -> Saddle {
    let g0 = 2.0 * TARGET / (TARGET / (2.0 * T)).tanh();
    let reference = if frozen {
        Saddle {
            gap: TARGET,
            z: 1.0,
        }
    } else {
        s
    };
    let summed_pair = (s.gap / (2.0 * T * s.z)).tanh() / (2.0 * s.z);
    let mut anomalous = 0.0;
    let mut normal = 0.0;
    let mut w = screen(0, reference).exchange;
    // Combine positive and negative fermion frequencies before summing: the
    // anomalous numerator is even and adds adjacent exchanges, while the
    // normal numerator is odd and subtracts them.
    for pos in 0..n {
        let next = screen(pos + 1, reference).exchange;
        assert!(w >= next);
        let frequency = (2 * pos + 1) as f64 * PI * T;
        let denominator = (frequency * s.z).powi(2) + s.gap * s.gap;
        anomalous += (w + next) * s.gap / denominator;
        normal += (w - next) * frequency * s.z / denominator;
        w = next;
    }
    Saddle {
        gap: g0 * summed_pair - LAMBDA * T * anomalous,
        z: 1.0 + LAMBDA * normal / PI,
    }
}

// Begin at the instantaneous saddle and iterate until both coordinates
// change by less than the specified tolerance. The infinite-sum error is
// bounded separately.
fn solve(n: usize, frozen: bool) -> Saddle {
    let mut s = Saddle {
        gap: TARGET,
        z: 1.0,
    };
    for _ in 0..100 {
        let next = forward(n, s, frozen);
        if (s.gap - next.gap).abs().max((s.z - next.z).abs()) < 2e-14 {
            return s;
        }
        s = next;
    }
    panic!("iteration did not converge");
}

// A posteriori check in ||(d_phi,d_z)|| = max(|d_phi|,|d_z|/5).
// The constants bound derivatives on [0.023,0.024] x [1,1.01].
// Bound each Jacobian entry on the stated two-dimensional rectangle. Weight
// Z by 1/5 in the maximum norm, so the two row sums bound the contraction
// constant.
fn infinite_fixed_point_bound(w_tail: f64) {
    let omega_step = 2.0 * PI * T;
    let w_max: f64 = 2.2;
    let g0 = 2.0 * TARGET / (TARGET / (2.0 * T)).tanh();
    let min_gap: f64 = 0.023;
    let max_scaled_thermal = 0.024 / (2.0 * T);
    let sech_sq = 1.0 / (min_gap / (2.0 * T * 1.01)).cosh().powi(2);
    let thermal_derivative: f64 = 0.126;
    let inverse_sum =
        1.0 / thermal_derivative + PI / (2.0 * omega_step * thermal_derivative.sqrt());
    assert!(inverse_sum < 126.0);
    let dw_phi = w_max.powi(2) * 0.017 / thermal_derivative;
    let dw_z = w_max.powi(2) * 0.023 / thermal_derivative;
    let instantaneous_phi = g0 * sech_sq / (4.0 * T);
    let instantaneous_z = g0 * (1.0 + max_scaled_thermal * sech_sq) / 2.0;
    let map_phi_phi = instantaneous_phi + LAMBDA * (w_max / min_gap + dw_phi) / 2.0;
    let map_phi_z = instantaneous_z + LAMBDA * (w_max + dw_z / 2.0);
    let variation_phi = 2.0 * w_max.powi(2) * 0.017 * inverse_sum;
    let variation_z = 2.0 * w_max.powi(2) * 0.023 * inverse_sum;
    let map_z_phi = LAMBDA * (w_max * 1250.0 + 22.0 * variation_phi) / PI;
    let map_z_z = LAMBDA * (w_max * 22.0 + 22.0 * variation_z) / PI;
    let contraction = (map_phi_phi + 5.0 * map_phi_z).max(map_z_phi / 5.0 + map_z_z);
    assert!(map_phi_phi < 0.28 && map_phi_z < 0.036);
    assert!(map_z_phi < 1.55 && map_z_z < 0.325 && contraction < 0.65);

    // Evaluate the finite-map defect at the candidate and add majorants for
    // the omitted Matsubara terms. Dividing by 1 minus the contraction bound
    // converts a defect into a distance.
    let center = Saddle {
        gap: 0.02320073178666,
        z: 1.00159591540854,
    };
    let n = 8_192;
    let cap = n as f64;
    let image = forward(n, center, false);
    let finite_defect = (image.gap - center.gap)
        .abs()
        .max((image.z - center.z).abs() / 5.0);
    let tail_phi = 2.0 * LAMBDA * T * w_tail * center.gap
        / (3.0 * omega_step.powi(2) * center.z.powi(2) * (cap - 1.0).powi(3));
    let tail_z = LAMBDA * w_tail / (PI * omega_step * center.z * cap.powi(3));
    let upper_bound = (finite_defect + tail_phi.max(tail_z / 5.0) + 1e-12) / 0.35;
    assert!(upper_bound < 1e-9);
    println!(
        "DS-B81 jacobian_row_bounds={:.8},{:.8} infinite_state_error_bound={upper_bound:.3e}",
        map_phi_phi + 5.0 * map_phi_z,
        map_z_phi / 5.0 + map_z_z
    );
}

fn main() {
    let b = 2.0 * PI * T;
    let w_bound =
        (4.0 * PI * CHARGE_SQUARED * SPEED * SPEED + F_ZERO * F_ROLLOFF * F_ROLLOFF) / (b * b);
    infinite_fixed_point_bound(w_bound);
    for n in [128, 512, 2_048, 32_768] {
        let s = solve(n, false);
        let freeze = solve(n, true);
        let cap = n as f64;
        let tail_anomalous =
            2.0 * LAMBDA * T * w_bound * s.gap / (3.0 * b * b * s.z * s.z * (cap - 1.0).powi(3));
        let tail_normal = LAMBDA * w_bound / (PI * b * s.z * cap.powi(3));
        let r = screen(0, s);
        println!("DS-B80 N={n} phi={:.14} Z={:.14} gap_over_Z={:.14} frozen={:.14} D0={:.12} vertex0={:.12} tails={tail_anomalous:.3e},{tail_normal:.3e}",
            s.gap,s.z,s.gap/s.z,freeze.gap/freeze.z,r.photon,r.vertex);
        if n == 32_768 {
            assert!(tail_anomalous < 1e-12 && tail_normal < 1e-11);
            for m in [1, 4, 16] {
                let r = screen(m, s);
                println!(
                    "DS-B80 transfer={m} W={:.12} D={:.12} vertex={:.12}",
                    r.exchange, r.photon, r.vertex
                );
            }
        }
    }
}
