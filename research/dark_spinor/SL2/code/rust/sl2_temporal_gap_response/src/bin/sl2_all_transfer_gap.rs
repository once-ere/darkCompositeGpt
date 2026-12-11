//! DS-B99a. Two outgoing-frequency conditions with a fully integrated
//! momentum and frequency transfer in the prescribed quadratic model.

use sl2_temporal_gap_response::transfer::{Transfer, DOS, VELOCITY};
use sl2_temporal_gap_response::Profile;
use std::f64::consts::PI;

const KF: f64 = 2.0;
const MASS: f64 = 3.0;
const SHELL: f64 = 0.1;
const CHARGE2: f64 = 0.16;
const SCALE: f64 = 0.006;

#[derive(Clone, Copy)]
struct Mesh {
    radial: usize,
    frequency: usize,
    momentum: usize,
    response: usize,
}

#[derive(Clone, Copy)]
struct ShellSide {
    log_min: f64,
    log_max: f64,
    factor: f64,
}

impl ShellSide {
    fn new(xi: f64) -> Self {
        let p = (KF * KF + 2.0 * MASS * xi).sqrt();
        let q_max = KF + p;
        // Compute the forward endpoint without subtracting close momenta.
        let q_min = 2.0 * MASS * xi.abs() / q_max;
        Self {
            log_min: 2.0 * q_min.ln(),
            log_max: 2.0 * q_max.ln(),
            factor: CHARGE2 * DOS / (4.0 * KF * p),
        }
    }

    /// Evaluate the full solid-angle average. The variable s=q^2 and the
    /// use of log(s) absorb the Coulomb factor at small transfer.
    fn exchange(self, transfer: &Transfer, panels: usize) -> f64 {
        let step = (self.log_max - self.log_min) / panels as f64;
        let mut result = 0.0;
        for i in 0..panels {
            let s = (self.log_min + (i as f64 + 0.5) * step).exp();
            let (d00, wt, _) = transfer.screened(s.sqrt(), CHARGE2);
            result += s * (d00 + 0.5 * VELOCITY * VELOCITY * wt);
        }
        self.factor * step * result
    }

    /// At infinite outgoing frequency only the bare Coulomb term remains.
    fn instant(self) -> f64 {
        self.factor * (self.log_max - self.log_min)
    }
}

/// Gap-map output divided by a=Delta(0). None denotes the exact
/// large-outgoing-frequency limit of this map, not a frequency cutoff.
fn map(profile: Profile, outgoing: Option<f64>, mesh: Mesh) -> f64 {
    let span = (SHELL / profile.low).asinh();
    let dt = 1.0 / mesh.radial as f64;
    let dtheta = PI / (2.0 * mesh.frequency as f64);
    let mut result = 0.0;
    for i in 0..mesh.radial {
        let t = (i as f64 + 0.5) * dt;
        let u = span * t * t;
        let xi = profile.low * u.sinh();
        let energy = profile.low * u.cosh();
        let legs = [ShellSide::new(xi), ShellSide::new(-xi)];
        let du = 2.0 * span * t * dt;
        for j in 0..mesh.frequency {
            // The substitutions for u and theta integrate all frequencies
            // and cancel the constant-a anomalous weight analytically.
            let nu = energy * ((j as f64 + 0.5) * dtheta).tan();
            let g = profile.gap(nu);
            let weight =
                g / profile.low * (nu * nu + energy * energy) / (nu * nu + xi * xi + g * g);
            let exchange = match outgoing {
                None => legs[0].instant() + legs[1].instant(),
                Some(0.0) => {
                    let response = Transfer::new(nu, profile, mesh.response);
                    legs.iter()
                        .map(|side| side.exchange(&response, mesh.momentum))
                        .sum()
                }
                Some(omega) => {
                    let mut sum = 0.0;
                    for eta in [nu - omega, nu + omega] {
                        let response = Transfer::new(eta, profile, mesh.response);
                        sum += legs
                            .iter()
                            .map(|side| side.exchange(&response, mesh.momentum))
                            .sum::<f64>();
                    }
                    0.5 * sum
                }
            };
            result += du * weight * exchange;
        }
    }
    result / (2.0 * mesh.frequency as f64)
}

/// At fixed logarithmic gap solve the asymptotic amplitude condition
/// by fixed-point iteration. This map is cheap because the exchange
/// kernel no longer contains a polarization.
fn profile_at(log: f64, mesh: Mesh) -> Profile {
    let mut profile = Profile {
        low: SHELL * (-log).exp(),
        scale: SCALE,
        shape: 2.2,
    };
    for _ in 0..15 {
        let next = map(profile, None, mesh) - 1.0;
        if (next - profile.shape).abs() < 2e-10 {
            return profile;
        }
        profile.shape = next;
    }
    panic!("asymptotic gap condition did not converge");
}

/// Solve the remaining zero-frequency condition by a secant iteration.
/// The chosen starting interval is checked on each quadrature resolution.
fn solve(start: f64, mesh: Mesh) -> (f64, Profile, f64) {
    let mut x = [start - 0.3, start + 0.3];
    let mut f = x.map(|log| map(profile_at(log, mesh), Some(0.0), mesh) - 1.0);
    // Widen the bracket if changes in the candidate profile or mesh shift
    // the root outside the starting interval.
    for _ in 0..5 {
        if f[0] < 0.0 && f[1] > 0.0 {
            break;
        }
        let edge = if f[0] >= 0.0 { 0 } else { 1 };
        x[edge] += if edge == 0 { -0.8 } else { 0.8 };
        f[edge] = map(profile_at(x[edge], mesh), Some(0.0), mesh) - 1.0;
    }
    assert!(f[0] < 0.0 && f[1] > 0.0, "bracket {x:?}, residuals {f:?}");
    for _ in 0..10 {
        let next = x[1] - f[1] * (x[1] - x[0]) / (f[1] - f[0]);
        let profile = profile_at(next, mesh);
        let residual = map(profile, Some(0.0), mesh) - 1.0;
        if residual.abs() < 5e-8 {
            return (next, profile, residual);
        }
        x = [x[1], next];
        f = [f[1], residual];
    }
    panic!("zero-frequency gap condition did not converge");
}

fn main() {
    let mut log = 28.64;
    let mut final_profile = profile_at(
        log,
        Mesh {
            radial: 12,
            frequency: 12,
            momentum: 12,
            response: 12,
        },
    );
    println!("radial,frequency,momentum,response,log_gap,gap_low,shape,gap_high,zero_residual,limit_residual");
    for (r, f, q, k) in [(28, 20, 48, 22), (48, 32, 72, 36), (64, 48, 96, 52)] {
        let mesh = Mesh {
            radial: r,
            frequency: f,
            momentum: q,
            response: k,
        };
        let (next, profile, residual) = solve(log, mesh);
        log = next;
        final_profile = profile;
        let limit = map(profile, None, mesh);
        println!(
            "{r},{f},{q},{k},{log:.12},{:.12e},{:.12},{:.12e},{residual:.3e},{:.3e}",
            profile.low,
            profile.shape,
            profile.low * (1.0 + profile.shape),
            limit - 1.0 - profile.shape
        );
    }
    let scalar = Profile {
        low: SHELL * (-28.638_f64).exp(),
        scale: SCALE,
        shape: 0.0,
    };
    let grids = Mesh {
        radial: 64,
        frequency: 48,
        momentum: 96,
        response: 52,
    };
    println!(
        "archived scalar zero-frequency ratio: {:.12}",
        map(scalar, Some(0.0), grids)
    );
    println!("omega,trial_over_a,gap_map_over_a,residual");
    let mesh = Mesh {
        radial: 52,
        frequency: 44,
        momentum: 92,
        response: 44,
    };
    for omega in [
        1.0e-13, 1.0e-10, 1.0e-7, 1.0e-4, 0.001, 0.006, 0.02, 0.1, 1.0,
    ] {
        let trial = final_profile.gap(omega) / final_profile.low;
        let mapped = map(final_profile, Some(omega), mesh);
        println!(
            "{omega:.8e},{trial:.12},{mapped:.12},{:.12}",
            mapped - trial
        );
    }
}
