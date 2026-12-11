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

#[derive(Clone, Copy)]
struct Saddle {
    gap: f64,
    z: f64,
}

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
    let m = (Q * Q + (nu / SPEED).powi(2)) / (4.0 * PI * CHARGE_SQUARED);
    let f = F_ZERO / (1.0 + (nu / F_ROLLOFF).powi(2));
    let vertex = 1.0 / (1.0 + f * ring);
    Screen {
        exchange: 1.0 / (1.0 / (1.0 / m + f) + ring),
        photon: 1.0 / (m + vertex * ring),
        vertex,
    }
}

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

fn main() {
    let b = 2.0 * PI * T;
    let w_bound =
        (4.0 * PI * CHARGE_SQUARED * SPEED * SPEED + F_ZERO * F_ROLLOFF * F_ROLLOFF) / (b * b);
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
