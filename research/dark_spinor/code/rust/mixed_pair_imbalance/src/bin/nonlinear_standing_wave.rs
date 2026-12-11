//! The two-harmonic energy using tridiagonal Bloch chains and a centered shell.
use std::f64::consts::PI;

type Quadrature = Vec<(f64, f64)>;

#[derive(Clone, Copy)]
struct Complex {
    re: f64,
    im: f64,
}

impl Complex {
    fn inverse_times(self, scale: f64) -> Self {
        let factor = scale / (self.re * self.re + self.im * self.im);
        Self {
            re: factor * self.re,
            im: -factor * self.im,
        }
    }

    fn difference(self, other: Self) -> Self {
        Self {
            re: self.re - other.re,
            im: self.im - other.im,
        }
    }

    fn log_modulus(self) -> f64 {
        0.5 * (self.re * self.re + self.im * self.im).ln()
    }
}

// Use identical diagonal subtractions for the full chain and isolated dimers.
// Their difference retains only terms containing both pair harmonics.
fn chain_interference(
    first: i32,
    last: i32,
    center: f64,
    spacing: f64,
    b: f64,
    omega: f64,
    mixing: [f64; 2],
) -> f64 {
    let mut answer = 0.0;
    for chain in 0..2 {
        let diagonal = |n: i32| {
            let parity = (n + chain).rem_euclid(2);
            let energy = center + f64::from(n) * spacing;
            Complex {
                re: if parity == 0 { b - energy } else { b + energy },
                im: omega,
            }
        };
        let mut previous_diagonal = diagonal(first);
        let mut previous_pivot = previous_diagonal;
        for n in first..last {
            let next = diagonal(n + 1);
            let coupling = mixing[(n + chain).rem_euclid(2) as usize];
            let pivot = next.difference(previous_pivot.inverse_times(coupling));
            let isolated = next.difference(previous_diagonal.inverse_times(coupling));
            answer += pivot.log_modulus() - isolated.log_modulus();
            previous_diagonal = next;
            previous_pivot = pivot;
        }
    }
    answer
}

fn gauss_legendre(order: u32) -> Quadrature {
    let mut nodes = Vec::with_capacity(order as usize);
    for i in 1..=order {
        let mut x = (PI * (f64::from(i) - 0.25) / (f64::from(order) + 0.5)).cos();
        let weight = loop {
            let (mut p_nm1, mut p_n) = (1.0, x);
            for n in 2..=order {
                let n = f64::from(n);
                (p_nm1, p_n) = (p_n, ((2.0 * n - 1.0) * x * p_n - (n - 1.0) * p_nm1) / n);
            }
            let slope = f64::from(order) * (p_nm1 - x * p_n) / (1.0 - x * x);
            let step = p_n / slope;
            if step.abs() < 2e-15 {
                break 1.0 / ((1.0 - x * x) * slope * slope);
            }
            x -= step;
        };
        nodes.push((0.5 * (x + 1.0), weight));
    }
    nodes
}

fn on_interval(nodes: &[(f64, f64)], lo: f64, hi: f64) -> impl Iterator<Item = (f64, f64)> + '_ {
    nodes
        .iter()
        .map(move |&(node, weight)| (lo + node * (hi - lo), (hi - lo) * weight))
}

fn frequencies(nodes: &[(f64, f64)]) -> Quadrature {
    let edges = [0.0, 0.015, 0.05, 0.2, 0.8, 3.2, 12.8, 51.2];
    let mut grid = Vec::new();
    for pair in edges.windows(2) {
        grid.extend(on_interval(nodes, pair[0], pair[1]));
    }
    let tail = edges[edges.len() - 1];
    grid.extend(
        nodes
            .iter()
            .map(|&(x, weight)| (tail / x, weight * tail / (x * x))),
    );
    grid
}

fn interference(cutoff: f64, b: f64, u: f64, gaps: [f64; 2], orders: [u32; 3]) -> f64 {
    let directions = gauss_legendre(orders[0]);
    let bloch = gauss_legendre(orders[1]);
    let frequency = frequencies(&gauss_legendre(orders[2]));
    let mixing = gaps.map(|d| d * d);
    let mut correction = 0.0;
    for (direction, angle_weight) in directions {
        let spacing = 2.0 * u * direction;
        // An edge is retained when its midpoint is within the same radial shell as a single wave.
        let cutoff_break = |energy: f64| energy.rem_euclid(spacing) - 0.5 * spacing;
        let mut breaks = [
            -0.5 * spacing,
            cutoff_break(cutoff),
            cutoff_break(-cutoff),
            0.5 * spacing,
        ];
        breaks.sort_by(f64::total_cmp);
        for bounds in breaks.windows(2) {
            for (center, bloch_weight) in on_interval(&bloch, bounds[0], bounds[1]) {
                let first = ((-cutoff - center) / spacing - 0.5).ceil() as i32;
                let last = ((cutoff - center) / spacing - 0.5).floor() as i32 + 1;
                let frequency_integral: f64 = frequency
                    .iter()
                    .map(|&(omega, weight)| {
                        weight * chain_interference(first, last, center, spacing, b, omega, mixing)
                    })
                    .sum();
                correction += angle_weight * bloch_weight * frequency_integral;
            }
        }
    }
    -correction / PI
}

// Integrate the single-wave blocking term independently at both thresholds.
fn wave_energy(cutoff: f64, inverse_coupling: f64, b: f64, u: f64, d: f64) -> f64 {
    if d == 0.0 {
        return 0.0;
    }
    let pairing =
        d * d * (inverse_coupling - (cutoff / d).asinh() - cutoff / (cutoff.hypot(d) + cutoff));
    let nodes = gauss_legendre(64);
    let mut bounds = [
        -1.0,
        ((b - d) / u).clamp(-1.0, 1.0),
        ((b + d) / u).clamp(-1.0, 1.0),
        1.0,
    ];
    bounds.sort_by(f64::total_cmp);
    let mut blocking = 0.0;
    for pair in bounds.windows(2) {
        for (y, weight) in on_interval(&nodes, pair[0], pair[1]) {
            let mismatch = (b - u * y).abs();
            if mismatch > d {
                let root = ((mismatch - d) * (mismatch + d)).sqrt();
                blocking += 0.5 * weight * (mismatch * root - d * d * (root / d).asinh());
            }
        }
    }
    pairing + b * b + u * u / 3.0 - blocking
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let arg = |index: usize, default: f64| {
        args.get(index)
            .map_or(default, |value| value.parse().expect("expected a number"))
    };
    let inverse_coupling = 3.0 * PI / 5.0_f64.ln();
    let physical_cutoff = inverse_coupling.sinh();
    let cutoff = arg(1, physical_cutoff);
    let b = arg(2, 0.73);
    let u = arg(3, 0.907);
    let d = arg(4, 0.22);
    let angular = arg(5, 28.0) as u32;
    let bloch = arg(6, 16.0) as u32;
    let frequency = arg(7, 12.0) as u32;
    assert!(cutoff >= 1.0 && b > 0.0 && u > 0.0 && d >= 0.0);
    assert!(b + u < physical_cutoff, "pair blocking must fit the shell");
    assert!(angular >= 2 && bloch >= 2 && frequency >= 2);
    let isolated = chain_interference(-3, 4, 0.17, 0.64, 0.73, 0.039, [0.13_f64.powi(2), 0.0]);
    assert!(
        isolated.abs() < 2e-14,
        "one harmonic must factor into dimers"
    );
    let spot = chain_interference(-3, 4, 0.17, 0.64, 0.73, 0.039, [0.13_f64.powi(2); 2]);
    println!("DS-B34 determinant_test={spot:.12}");
    let spectral_spot: f64 = frequencies(&gauss_legendre(26))
        .iter()
        .map(|&(omega, weight)| {
            weight * chain_interference(-3, 4, 0.17, 0.64, 0.73, omega, [0.13_f64.powi(2); 2])
        })
        .sum::<f64>()
        / -PI;
    assert!((spectral_spot + 0.000062582302767).abs() < 2e-11);
    println!("DS-B34 spectral_test={spectral_spot:.12}");
    let correction = interference(cutoff, b, u, [d; 2], [angular, bloch, frequency]);
    let reference = 2.0 * wave_energy(physical_cutoff, inverse_coupling, b, u, d);
    println!("DS-B35 correction_cutoff={cutoff:.9} b={b:.6} u={u:.6} d={d:.6} orders={angular}/{bloch}/{frequency} reference={reference:.12} interference={correction:.12} total={:.12}", reference + correction);
}
