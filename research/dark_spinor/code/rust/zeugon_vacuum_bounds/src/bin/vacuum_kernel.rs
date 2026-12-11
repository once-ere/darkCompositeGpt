//! The finite-transfer S-wave kernel and static two-channel energy bounds.
use std::f64::consts::SQRT_2;

const ALPHA: f64 = 0.1;
const MU: f64 = 2.5;

// Momenta and transferred mediator mass are in units of m_Z.
fn s_projection(p: f64, k: f64, mass: f64) -> f64 {
    let diagonal = (p - k).powi(2) + mass * mass;
    let spread = 4.0 * p * k;
    if spread == 0.0 {
        return 1.0 / diagonal;
    }
    (spread / diagonal).ln_1p() / spread
}

fn trial(p: f64, n: f64) -> (f64, f64) {
    let charged = p * p / (2.0 * MU) - ALPHA * p;
    let neutral = n * n / (2.0 * MU);
    let mixing = -4.0 * SQRT_2 * ALPHA * (p * n).powf(1.5) / (p + n + 1.0).powi(2);
    let lowest = 0.5 * (charged + neutral - (charged - neutral).hypot(2.0 * mixing));
    let ratio = (lowest - charged) / mixing;
    (lowest, ratio * ratio / (1.0 + ratio * ratio))
}

fn search() -> (f64, f64) {
    let mut best = (f64::INFINITY, 0.25, 0.65);
    for i in 0..=80 {
        let p = 0.11 + 0.0075 * f64::from(i);
        for j in 0..=80 {
            let n = 0.10 + 0.025 * f64::from(j);
            let (energy, _) = trial(p, n);
            if energy < best.0 {
                best = (energy, p, n);
            }
        }
    }
    let mut step = 0.01;
    while step >= 1e-8 {
        let old = best;
        for dp in [-step, 0.0, step] {
            for dn in [-step, 0.0, step] {
                let (p, n) = (old.1 + dp, old.2 + dn);
                let (energy, _) = trial(p, n);
                if energy < best.0 {
                    best = (energy, p, n);
                }
            }
        }
        if old == best {
            step *= 0.5;
        }
    }
    (best.1, best.2)
}

fn main() {
    let (p, k) = (0.3, 0.5);
    let (massive, massless) = (s_projection(p, k, 1.0), s_projection(p, k, 0.0));
    assert!(massive < 1.0 && massless > 1.0);
    assert!((s_projection(0.0, k, 1.0) - 0.8).abs() < 1e-15);
    assert!(s_projection(p, p, 0.0).is_infinite());
    println!("DS-B36 p={p} k={k} massive={massive:.12} massless={massless:.12}");

    let massive_form_strength = 2.0 * MU * SQRT_2 * ALPHA;
    assert!(massive_form_strength < 1.0);
    let pure_coulomb = -MU * ALPHA * ALPHA / 2.0;
    let lower = pure_coulomb / (1.0 - massive_form_strength.powi(2));
    let (p, n) = search();
    let (upper, neutral_fraction) = trial(p, n);
    assert!(lower < upper && upper < pure_coulomb);
    println!("DS-B37 lower={lower:.12} trial_upper={upper:.12} charged_range={p:.8} neutral_range={n:.8} trial_neutral_fraction={neutral_fraction:.8} coulomb_only={pure_coulomb:.12}");
}
