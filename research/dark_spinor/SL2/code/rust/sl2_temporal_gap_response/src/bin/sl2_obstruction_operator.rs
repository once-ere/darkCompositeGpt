//! Independent finite-volume covariance bracketing witness.

use std::f64::consts::{FRAC_PI_2, PI};

use sl2_temporal_gap_response::quadrature::gauss;
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

const COMPONENTS: f64 = 3.0;
const MAX_MASS_SQUARED: f64 = 4.0;

/// Integrate only the positive amplitude spectral weights below 4.
/// The reference threshold is 1; z is log of squared spectral mass.
fn partial_mass() -> f64 {
    gauss(96, 0.0, MAX_MASS_SQUARED.ln())
        .into_iter()
        .map(|(z, w)| {
            let beta = (-(-z).exp_m1()).sqrt();
            let re = 0.02
                - 0.05 * (-z).exp()
                - beta.powi(2) * (-2.0 + beta * (z + 2.0 * beta.ln_1p())) / (8.0 * PI.powi(2));
            let im = beta.powi(3) / (8.0 * PI);
            w * im / (PI * (re * re + im * im))
        })
        .sum()
}

/// Fourier coefficient of normalized cos(x) on [-π/2,π/2], extended
/// by zero to the torus. The zero-denominator case is evaluated by limit.
fn coefficient(k: usize) -> f64 {
    let sinc_integral = |q: f64| {
        if q == 0.0 {
            FRAC_PI_2
        } else {
            (q * FRAC_PI_2).sin() / q
        }
    };
    (sinc_integral(k as f64 - 1.0) + sinc_integral(k as f64 + 1.0)) / PI
}

/// Count all distinct signed permutations of a sorted integer tuple.
fn multiplicity(mode: [usize; 4], signs: bool) -> f64 {
    let mut distinct = 24_u32;
    let mut repeated = 1;
    for i in 1..4 {
        if mode[i] == mode[i - 1] {
            repeated += 1;
            distinct /= repeated;
        } else {
            repeated = 1;
        }
    }
    if signs {
        distinct <<= mode.iter().filter(|&&v| v != 0).count();
    }
    f64::from(distinct)
}

fn main() {
    let mass = partial_mass();
    let lower = mass / (COMPONENTS * (MAX_MASS_SQUARED + 4.0));
    println!("Partial spectral weight (1<=nu<=4) = {mass:.12}");
    println!("First Dirichlet Rayleigh lower bound = {lower:.12}");
    let spectra = REFERENCE.quadrature(144);
    for size in [4, 8, 16, 32] {
        let v: Vec<_> = (0..=size).map(|k| coefficient(k).powi(2)).collect();
        let choose_covariance = |q: f64| {
            spectra
                .iter()
                .filter(|(_, w)| w[0] > 0.0)
                .map(|(nu, w)| w[0] / (q + nu))
                .sum::<f64>()
                / COMPONENTS
        };
        let mut rayleigh = 0.0;
        let mut eigen_bound = 0.0;
        for a in 0..=size {
            for b in a..=size {
                for c in b..=size {
                    for d in c..=size {
                        let mode = [a, b, c, d];
                        let q = mode.iter().map(|k| k * k).sum::<usize>() as f64;
                        let weight: f64 = mode.iter().map(|&k| v[k]).product();
                        if weight > 1e-35 {
                            rayleigh += multiplicity(mode, true) * weight * choose_covariance(q);
                        }
                        if a > 0 {
                            eigen_bound +=
                                multiplicity(mode, false) / (q + MAX_MASS_SQUARED).powi(2);
                        }
                    }
                }
            }
        }
        assert!(rayleigh > lower);
        println!(
            "Radius={size}: cutoff Rayleigh={rayleigh:.12}, Dirichlet lower partial sum={:.12}",
            (mass / COMPONENTS).powi(2) * eigen_bound
        );
    }
}
