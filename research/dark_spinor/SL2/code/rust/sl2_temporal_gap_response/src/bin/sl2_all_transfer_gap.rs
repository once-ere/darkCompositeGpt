//! DS-B99a. Two outgoing-frequency conditions with continuous transfer feedback.

use sl2_temporal_gap_response::all_transfer::{map, Mesh, SHELL};
use sl2_temporal_gap_response::Profile;

const SCALE: f64 = 0.006;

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
        let next = map(&profile, None, mesh) - 1.0;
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
    let mut f = x.map(|log| map(&profile_at(log, mesh), Some(0.0), mesh) - 1.0);
    // Widen the bracket if changes in the candidate profile or mesh shift
    // the root outside the starting interval.
    for _ in 0..5 {
        if f[0] < 0.0 && f[1] > 0.0 {
            break;
        }
        let edge = if f[0] >= 0.0 { 0 } else { 1 };
        x[edge] += if edge == 0 { -0.8 } else { 0.8 };
        f[edge] = map(&profile_at(x[edge], mesh), Some(0.0), mesh) - 1.0;
    }
    assert!(f[0] < 0.0 && f[1] > 0.0, "bracket {x:?}, residuals {f:?}");
    for _ in 0..10 {
        let next = x[1] - f[1] * (x[1] - x[0]) / (f[1] - f[0]);
        let profile = profile_at(next, mesh);
        let residual = map(&profile, Some(0.0), mesh) - 1.0;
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
        let limit = map(&profile, None, mesh);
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
        map(&scalar, Some(0.0), grids)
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
        let mapped = map(&final_profile, Some(omega), mesh);
        println!(
            "{omega:.8e},{trial:.12},{mapped:.12},{:.12}",
            mapped - trial
        );
    }
}
