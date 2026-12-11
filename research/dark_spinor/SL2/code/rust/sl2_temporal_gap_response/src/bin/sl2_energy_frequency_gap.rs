//! DS-B99d. Solve a projected shell equation with both an energy and a
//! frequency profile. Polarization retains the Fermi-surface patch.

use sl2_temporal_gap_response::all_transfer::{Mesh, SHELL};
use sl2_temporal_gap_response::profile_grid::Tabulated;
use sl2_temporal_gap_response::transfer::{Transfer, DOS, VELOCITY};
use std::f64::consts::PI;

const MASS: f64 = 3.0;
const KF: f64 = 2.0;
const G2: f64 = 0.16;
const CENTER: usize = 5;

struct Profile {
    low: f64,
    energies: Vec<f64>,
    rows: Vec<Tabulated>,
}

fn energies(a: f64) -> Vec<f64> {
    vec![
        -SHELL,
        -0.012,
        -0.0002,
        -2000.0 * a,
        -10.0 * a,
        0.0,
        10.0 * a,
        2000.0 * a,
        0.0002,
        0.012,
        SHELL,
    ]
}

fn frequencies(a: f64) -> Vec<f64> {
    vec![
        0.0,
        a,
        300.0 * a,
        1.0e5 * a,
        1.0e-4,
        0.002,
        0.012,
        0.035,
        0.07,
        0.13,
        0.25,
        0.6,
        1.8,
        7.0,
    ]
}

impl Profile {
    fn new(a: f64) -> Self {
        let row = Tabulated {
            low: a,
            nodes: frequencies(a),
            ratios: vec![
                1.0, 0.9997, 0.989, 0.94, 0.88, 0.86, 0.867, 1.04, 1.47, 2.10, 2.85, 3.20, 3.23,
                3.218,
            ],
            limit: 3.213,
            refined: false,
        };
        Self {
            low: a,
            energies: energies(a),
            rows: vec![row; 11],
        }
    }

    /// Interpolate between shell values on the signed asinh coordinate.
    fn ratio(&self, xi: f64, nu: Option<f64>) -> f64 {
        let i = self
            .energies
            .partition_point(|&x| x <= xi)
            .saturating_sub(1);
        let at = |j: usize| match nu {
            Some(w) => self.rows[j].ratio(w.abs()),
            None => self.rows[j].limit,
        };
        if i + 1 == self.energies.len() {
            return at(i);
        }
        let a = (self.energies[i] / self.low).asinh();
        let b = (self.energies[i + 1] / self.low).asinh();
        let t = ((xi / self.low).asinh() - a) / (b - a);
        (1.0 - t) * at(i) + t * at(i + 1)
    }
}

/// Outgoing-frequency evaluation reuses these incoming samples across
/// all outgoing momenta. Break panels at the chosen outgoing energies
/// to integrate the logarithmic forward singularity.
fn incoming(profile: &Profile, outgoing: &[f64], mesh: Mesh) -> Vec<(f64, f64, f64)> {
    let a = profile.low;
    let span = (SHELL / a).asinh();
    let mut t: Vec<_> = (0..=mesh.radial)
        .map(|i| i as f64 / mesh.radial as f64)
        .collect();
    t.extend(
        outgoing
            .iter()
            .map(|e| ((e.abs() / a).asinh() / span).sqrt()),
    );
    t.sort_unstable_by(f64::total_cmp);
    t.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
    let mut samples = Vec::new();
    for w in t.windows(2) {
        let mid = 0.5 * (w[0] + w[1]);
        let u = span * mid * mid;
        let xi = a * u.sinh();
        let e = a * u.cosh();
        let du = 2.0 * span * mid * (w[1] - w[0]);
        for j in 0..mesh.frequency {
            let nu = e * ((j as f64 + 0.5) * PI / (2.0 * mesh.frequency as f64)).tan();
            for side in [-1.0, 1.0] {
                let signed = side * xi;
                let shape = profile.ratio(signed, Some(nu));
                let weight = du / (2.0 * mesh.frequency as f64) * shape * (nu * nu + e * e)
                    / (nu * nu + xi * xi + (a * shape).powi(2));
                samples.push((signed, nu, weight));
            }
        }
    }
    samples
}

#[derive(Clone, Copy)]
struct Bounds {
    lo: f64,
    hi: f64,
    factor: f64,
}

fn bounds(xi: f64, xo: f64) -> Bounds {
    let p = (KF * KF + 2.0 * MASS * xi).sqrt();
    let k = (KF * KF + 2.0 * MASS * xo).sqrt();
    let high = k + p;
    let low = 2.0 * MASS * (xo - xi).abs() / high;
    assert!(low > 0.0);
    Bounds {
        lo: 2.0 * low.ln(),
        hi: 2.0 * high.ln(),
        factor: G2 * DOS / (4.0 * k * p),
    }
}

/// Primitive for the explicitly bracketed angular integral in log(s).
/// A piecewise-linear integrand gives a piecewise-quadratic primitive.
fn angle_average(transfer: &Transfer, cuts: &[Bounds], panels: usize, out: &mut [f64]) {
    let lo = cuts.iter().map(|c| c.lo).fold(f64::INFINITY, f64::min);
    let hi = cuts.iter().map(|c| c.hi).fold(f64::NEG_INFINITY, f64::max);
    let step = (hi - lo) / panels as f64;
    let values: Vec<_> = (0..=panels)
        .map(|j| {
            let s = (lo + step * j as f64).exp();
            let (d00, wt, _) = transfer.screened(s.sqrt(), G2);
            s * (d00 + 0.5 * VELOCITY * VELOCITY * wt)
        })
        .collect();
    let mut primitive = vec![0.0; panels + 1];
    for j in 1..=panels {
        primitive[j] = primitive[j - 1] + 0.5 * step * (values[j - 1] + values[j]);
    }
    let primitive_at = |s: f64| {
        let t = ((s - lo) / step).clamp(0.0, panels as f64);
        let j = (t.floor() as usize).min(panels - 1);
        let d = t - j as f64;
        primitive[j] + step * d * (values[j] + 0.5 * d * (values[j + 1] - values[j]))
    };
    for (sum, b) in out.iter_mut().zip(cuts) {
        *sum += b.factor * (primitive_at(b.hi) - primitive_at(b.lo));
    }
}

/// The polarization is defined only with the central row, evaluated
/// at the Fermi surface. The anomalous weight uses the full radial grid.
fn map(profile: &Profile, xo: &[f64], w: Option<f64>, mesh: Mesh) -> Vec<f64> {
    let surface = &profile.rows[CENTER];
    let mut output = vec![0.0; xo.len()];
    let mut exchange = output.clone();
    for (xi, nu, weight) in incoming(profile, xo, mesh) {
        let cuts: Vec<_> = xo.iter().map(|&out| bounds(xi, out)).collect();
        exchange.fill(0.0);
        match w {
            None => {
                for (value, c) in exchange.iter_mut().zip(&cuts) {
                    *value = c.factor * (c.hi - c.lo);
                }
            }
            Some(0.0) => angle_average(
                &Transfer::from_gap(nu, surface, mesh.response),
                &cuts,
                mesh.momentum,
                &mut exchange,
            ),
            Some(omega) => {
                for eta in [nu - omega, nu + omega] {
                    angle_average(
                        &Transfer::from_gap(eta, surface, mesh.response),
                        &cuts,
                        mesh.momentum,
                        &mut exchange,
                    );
                }
                for e in &mut exchange {
                    *e *= 0.5;
                }
            }
        }
        for (result, val) in output.iter_mut().zip(&exchange) {
            *result += weight * val;
        }
    }
    output
}

fn run_iterations(profile: &mut Profile, mesh: Mesh, iterations: usize) {
    for step in 0..iterations {
        let f = frequencies(profile.low);
        let mut images: Vec<_> = f
            .iter()
            .map(|&w| map(profile, &profile.energies, Some(w), mesh))
            .collect();
        images.push(map(profile, &profile.energies, None, mesh));
        let zero = images[0][CENTER];
        let mut residual = 0.0_f64;
        for (i, row) in profile.rows.iter().enumerate() {
            for (j, &g) in row
                .ratios
                .iter()
                .chain(std::iter::once(&row.limit))
                .enumerate()
            {
                residual = residual.max((images[j][i] - g).abs());
            }
        }
        println!(
            "iteration {step}, gap {:.12e}, residual {:.7e}",
            profile.low, residual
        );
        if residual < 0.0008 {
            break;
        }
        profile.low *= ((zero - 1.0) / 0.045).clamp(-0.7, 0.7).exp();
        profile.energies = energies(profile.low);
        let f = frequencies(profile.low);
        for (i, row) in profile.rows.iter_mut().enumerate() {
            row.low = profile.low;
            row.nodes.clone_from(&f);
            for (j, ratio) in row
                .ratios
                .iter_mut()
                .chain(std::iter::once(&mut row.limit))
                .enumerate()
            {
                *ratio = 0.25 * *ratio + 0.75 * images[j][i] / zero;
            }
        }
    }
}

fn main() {
    let mut profile = Profile::new(2.2025749337736e-14);
    let coarse = Mesh {
        radial: 17,
        frequency: 15,
        momentum: 54,
        response: 20,
    };
    let fine = Mesh {
        radial: 25,
        frequency: 22,
        momentum: 80,
        response: 31,
    };
    run_iterations(&mut profile, coarse, 10);
    run_iterations(&mut profile, fine, 10);
    let fine = Mesh {
        radial: 36,
        frequency: 29,
        momentum: 106,
        response: 42,
    };
    run_iterations(&mut profile, fine, 8);
    println!("gap0 {:.13e}", profile.low);
    let mut max_node = 0.0_f64;
    for (j, w) in frequencies(profile.low)
        .into_iter()
        .map(Some)
        .chain(std::iter::once(None))
        .enumerate()
    {
        let rhs = map(&profile, &profile.energies, w, fine);
        for (i, row) in profile.rows.iter().enumerate() {
            let trial = *row.ratios.get(j).unwrap_or(&row.limit);
            max_node = max_node.max((rhs[i] - trial).abs());
        }
    }
    println!("largest node residual {:.12}", max_node);
    println!("energy,zero_freq_ratio,mid_freq_ratio,asymptotic_ratio");
    for j in 0..=40 {
        let e = (f64::from(j) - 20.0) * SHELL / 20.0;
        println!(
            "{e:.8},{:.12},{:.12},{:.12}",
            profile.ratio(e, Some(0.0)),
            profile.ratio(e, Some(0.035)),
            profile.ratio(e, None)
        );
    }
    println!("held_out_energy,held_out_frequency,trial,map,residual");
    for w in [0.0, 0.018, 0.09, 0.42] {
        let es = [-0.055, -0.002, 0.002, 0.055];
        let outputs = map(&profile, &es, Some(w), fine);
        for (e, rhs) in es.into_iter().zip(outputs) {
            let trial = profile.ratio(e, Some(w));
            println!("{e:.8},{w:.8},{trial:.12},{rhs:.12},{:.12}", rhs - trial);
        }
    }
    // Emit fitted coefficients for the independent Wolfram quadrature.
    println!("profile_energy,profile_frequency,profile_ratio");
    for (energy, row) in profile.energies.iter().zip(&profile.rows) {
        for (w, ratio) in row.nodes.iter().zip(&row.ratios) {
            println!("{energy:.13e},{w:.13e},{ratio:.12}");
        }
        println!("{energy:.13e},inf,{:.12}", row.limit);
    }
}
