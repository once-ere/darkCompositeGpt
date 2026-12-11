//! DS-B99e/DS-B99g. Integrate a finite polarization difference using the
//! straight Wilson segment vertices and contact term of DS-B99c.

use crate::quadrature::{gauss, half_line};
use std::f64::consts::PI;

type Point = [f64; 4];
pub const BASE_GAP: f64 = 0.03;
const MASS: f64 = 3.0;
const KF: f64 = 2.0;

/// Real coefficients of i I, tau_1 and tau_3 respectively. The product of
/// two such matrices has real identity coefficient and imaginary Pauli
/// coefficients, so four-matrix traces can be computed with real numbers.
type Coeff = [f64; 3];

fn multiply_pair(a: Coeff, b: Coeff) -> [f64; 4] {
    let [i, x, z] = a;
    let [j, y, w] = b;
    [
        -i * j + x * y + z * w,
        i * y + j * x,
        z * y - x * w,
        i * w + j * z,
    ]
}

fn trace2(a: Coeff, b: Coeff) -> f64 {
    2.0 * multiply_pair(a, b)[0]
}

fn trace4(a: Coeff, b: Coeff, c: Coeff, d: Coeff) -> f64 {
    let p = multiply_pair(a, b);
    let q = multiply_pair(c, d);
    2.0 * (p[0] * q[0] - p[1] * q[1] - p[2] * q[2] - p[3] * q[3])
}

fn shift(p: Point, q: Point, t: f64) -> Point {
    std::array::from_fn(|j| p[j] + q[j] * t)
}

fn deformation(p: Point, amplitude: f64) -> f64 {
    amplitude * (-p.iter().map(|x| x * x).sum::<f64>()).exp()
}

fn propagator(p: Point, d: f64) -> Coeff {
    let xi = (p[1] * p[1] + p[2] * p[2] + p[3] * p[3] - KF * KF) / (2.0 * MASS);
    let gap = BASE_GAP + d;
    let den = p[0] * p[0] + xi * xi + gap * gap;
    [-p[0] / den, -gap / den, -xi / den]
}

/// Build the full and bare-substitution differences, in the order
/// 00, 01, 11, 22. The subtraction is made before the integration.
pub fn integrand(p: Point, q: Point, unit: &[(f64, f64)], amplitude: f64) -> ([f64; 4], [f64; 4]) {
    let indices = [(0, 0), (0, 1), (1, 1), (2, 2)];
    let mut vertex = [
        [1.0, 0.0, 0.0],
        [0.0, 0.0, -p[1] / MASS],
        [0.0, 0.0, -p[2] / MASS],
    ];
    let bare = vertex;
    let mut contact = [0.0; 4];
    for &(t, w) in unit {
        let point = shift(p, q, t - 0.5);
        let g = 2.0 * w * deformation(point, amplitude);
        for j in 0..3 {
            vertex[j][1] += g * point[j];
        }
        // At opposite external transfers the distribution of the
        // difference of two segment parameters has weight 1-|t|.
        for side in [-1.0, 1.0] {
            let x = shift(p, q, side * t);
            let g = w * (1.0 - t) * deformation(x, amplitude);
            for (i, &(a, b)) in indices.iter().enumerate() {
                contact[i] += g * (2.0 * f64::from(a == b) - 4.0 * x[a] * x[b]);
            }
        }
    }
    let pp = shift(p, q, 0.5);
    let pm = shift(p, q, -0.5);
    let (gp, gm, g0) = (
        propagator(pp, deformation(pp, amplitude)),
        propagator(pm, deformation(pm, amplitude)),
        propagator(p, deformation(p, amplitude)),
    );
    let (bp, bm, b0) = (propagator(pp, 0.0), propagator(pm, 0.0), propagator(p, 0.0));
    let mut full = [0.0; 4];
    let mut dropped = [0.0; 4];
    for (i, &(a, b)) in indices.iter().enumerate() {
        let kinetic_contact = [0.0, 0.0, if a == b && a != 0 { -1.0 / MASS } else { 0.0 }];
        let base = trace4(bp, bare[a], bm, bare[b]) - trace2(b0, kinetic_contact);
        full[i] = trace4(gp, vertex[a], gm, vertex[b])
            - trace2(g0, [0.0, contact[i], kinetic_contact[2]])
            - base;
        dropped[i] = trace4(gp, bare[a], gm, bare[b]) - trace2(g0, kinetic_contact) - base;
    }
    (full, dropped)
}

pub fn integral(eta: f64, q: f64, n: usize, amplitude: f64) -> ([f64; 4], [f64; 4]) {
    if amplitude == 0.0 {
        return ([0.0; 4], [0.0; 4]);
    }
    // Preserve the original replay mesh at its probe points. At larger
    // transfers place panels around both displaced Fermi spheres.
    let radial = if q < 1.2 {
        half_line(n, &[0.0, KF - q, KF, KF + q, 3.3])
    } else {
        let mut breaks = [0.0, (KF - q / 2.0).abs(), KF, KF + q / 2.0, 3.3 + q / 2.0];
        breaks.sort_unstable_by(f64::total_cmp);
        half_line(n, &breaks)
    };
    let mut temporal_breaks = [0.0, eta / 2.0, eta / 2.0 + 0.15, 0.8];
    temporal_breaks.sort_unstable_by(f64::total_cmp);
    let temporal = half_line(n, &temporal_breaks);
    let polar = gauss(n, -1.0, 1.0);
    let unit = gauss(14, 0.0, 1.0);
    let mut full = [0.0; 4];
    let mut dropped = [0.0; 4];
    for &(r, wr) in &radial {
        for &(x, wx) in &polar {
            // Only even powers up to p_y^2 enter these components.
            // This value is its exact azimuthal mean.
            let py = r * ((1.0 - x * x) / 2.0).sqrt();
            let space_weight = wr * wx * r * r / (8.0 * PI.powi(3));
            for &(nu, wn) in &temporal {
                for side in [-1.0, 1.0] {
                    let (a, b) = integrand(
                        [side * nu, r * x, py, py],
                        [eta, q, 0.0, 0.0],
                        &unit,
                        amplitude,
                    );
                    for j in 0..4 {
                        full[j] += space_weight * wn * a[j];
                        dropped[j] += space_weight * wn * b[j];
                    }
                }
            }
        }
    }
    (full, dropped)
}

pub fn ward(p: [f64; 4], eta: f64, q: f64) -> f64 {
    (eta * p[0] + q * p[1])
        .abs()
        .max((eta * p[1] + q * p[2]).abs())
}
