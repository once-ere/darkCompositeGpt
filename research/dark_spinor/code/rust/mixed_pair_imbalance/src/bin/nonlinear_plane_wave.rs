//! Zero-temperature variational energy of one finite-momentum pair wave.
use std::f64::consts::PI;

const NORMAL: Trial = Trial { d: 0.0, u: 0.0 };
const UNIFORM: Trial = Trial { d: 1.0, u: 0.0 };

#[derive(Clone, Copy)]
struct Trial {
    d: f64,
    u: f64,
}

struct Shell {
    inverse_coupling: f64,
    gap_over_cutoff: f64,
}

// Compute the primitive of the blocked quasiparticle contribution. The two
// excitation endpoints occur at absolute mismatch equal to the gap.
fn blocking_primitive(mismatch: f64, d: f64) -> f64 {
    let b = mismatch.abs();
    if b <= d {
        return 0.0;
    }
    let edge = ((b - d) * (b + d)).sqrt();
    let d2 = d * d;
    (edge.powi(3) / 3.0 + d2 * (edge - b * (edge / d).asinh())).copysign(mismatch)
}

fn blocking(mismatch: f64, d: f64) -> f64 {
    if mismatch.abs() <= d {
        return 0.0;
    }
    let edge = ((mismatch.abs() - d) * (mismatch.abs() + d)).sqrt();
    mismatch.abs() * edge - d * d * (edge / d).asinh()
}

impl Shell {
    fn benchmark() -> Self {
        let inverse_coupling = 3.0 * PI / 5.0_f64.ln();
        Self {
            inverse_coupling,
            gap_over_cutoff: 1.0 / inverse_coupling.sinh(),
        }
    }

    // Use the normal state as energy zero. At nonzero momentum, the blocking
    // term is the exact average over its linearly shifted mismatch.
    fn energy(&self, trial: Trial, b: f64) -> f64 {
        if trial.d == 0.0 {
            return 0.0;
        }
        let Trial { d, u } = trial;
        let gap = d * self.gap_over_cutoff;
        let condensation = d
            * d
            * (self.inverse_coupling - (1.0 / gap).asinh() - 1.0 / (1.0_f64.hypot(gap) + 1.0));
        let blocked = if u == 0.0 {
            blocking(b, d)
        } else {
            (blocking_primitive(b + u, d) - blocking_primitive(b - u, d)) / (2.0 * u)
        };
        condensation + b * b + u * u / 3.0 - blocked
    }

    // First compare a rectangular grid at fixed mismatch. Refine the best
    // candidate locally, reducing the step lengths when no neighbor improves
    // the energy.
    fn minimize(&self, b: f64, bounds: [(f64, f64); 2], resolution: u32) -> (Trial, f64) {
        let [(d0, d1), (u0, u1)] = bounds;
        let mut ds = (d1 - d0) / f64::from(resolution);
        let mut us = (u1 - u0) / f64::from(resolution);
        let mut trial = Trial { d: d0, u: u0 };
        let mut score = self.energy(trial, b);
        for di in 0..=resolution {
            for ui in 0..=resolution {
                let candidate = Trial {
                    d: d0 + f64::from(di) * ds,
                    u: u0 + f64::from(ui) * us,
                };
                let value = self.energy(candidate, b);
                if value < score {
                    (trial, score) = (candidate, value);
                }
            }
        }
        for _ in 0..220 {
            let mut next = (trial, score);
            for i in [-1.0, 0.0, 1.0] {
                for j in [-1.0, 0.0, 1.0] {
                    let candidate = Trial {
                        d: (trial.d + i * ds).clamp(d0, d1),
                        u: (trial.u + j * us).clamp(u0, u1),
                    };
                    let value = self.energy(candidate, b);
                    if value < next.1 {
                        next = (candidate, value);
                    }
                }
            }
            if next.1 < score {
                (trial, score) = next;
            } else {
                ds *= 0.5;
                us *= 0.5;
                if ds.max(us) < 1e-9 {
                    break;
                }
            }
        }
        (trial, score)
    }
}

const FF_BOUNDS: [(f64, f64); 2] = [(0.0, 0.65), (0.45, 1.45)];
const FULL_BOUNDS: [(f64, f64); 2] = [(0.0, 1.05), (0.0, 2.0)];

fn main() {
    let shell = Shell::benchmark();
    let (mut lo, mut hi) = (0.700, 0.725);
    // Bisect the equality between the bounded plane-wave minimum and the
    // zero-momentum paired trial. A separate fixed mismatch tests
    // convergence of the grid minimum.
    let difference = |b| shell.minimize(b, FF_BOUNDS, 48).1 - shell.energy(UNIFORM, b);
    assert!(difference(lo) > 0.0 && difference(hi) < 0.0);
    for _ in 0..32 {
        let b = (lo + hi) / 2.0;
        if difference(b) > 0.0 {
            lo = b;
        } else {
            hi = b;
        }
    }
    let b_cross = (lo + hi) / 2.0;
    let (cross, e_cross) = shell.minimize(b_cross, FF_BOUNDS, 108);
    let (sample, score) = shell.minimize(0.73, FULL_BOUNDS, 112);
    let (coarse, coarse_score) = shell.minimize(0.73, FULL_BOUNDS, 56);
    assert!(score < shell.energy(UNIFORM, 0.73) && score < shell.energy(NORMAL, 0.73));
    assert!((score - coarse_score).abs() < 3e-12);
    assert!((sample.d - coarse.d).abs() < 4e-5 && (sample.u - coarse.u).abs() < 4e-5);
    assert!((e_cross - shell.energy(UNIFORM, b_cross)).abs() < 3e-11);
    let h_edge = 0.754_433_597_524_586_5;
    let u_edge = 1.199_678_640_257_734 * h_edge;
    let coefficient = |b| {
        shell.energy(
            Trial {
                d: 0.001,
                u: u_edge,
            },
            b,
        ) / 1e-6
    };
    assert!(coefficient(0.75) < 0.0 && coefficient(0.76) > 0.0);
    assert!(coefficient(h_edge).abs() < 2e-6);
    if std::env::args().nth(1).as_deref() == Some("--curve") {
        println!("b,uniform,plane_wave,normal,gap_over_delta0,doppler_over_delta0");
        for i in 0..=112 {
            let b = 0.685 + f64::from(i) * 0.00075;
            let (ff, val) = shell.minimize(b, FF_BOUNDS, 54);
            println!(
                "{b:.8},{:.12},{val:.12},0,{:.10},{:.10}",
                shell.energy(UNIFORM, b),
                ff.d,
                ff.u
            );
        }
        return;
    }
    println!(
        "DS-B32 uniform_ff_cross={b_cross:.12} gap={:.12} shift={:.12} common_energy={e_cross:.12}",
        cross.d, cross.u
    );
    println!("DS-B33 sample=0.73 gap={:.12} shift={:.12} energy={score:.12} normal_coefficient_at_linear_edge={:.12}",sample.d,sample.u,coefficient(h_edge));
}
