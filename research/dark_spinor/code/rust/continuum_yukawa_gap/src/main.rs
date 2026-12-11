use std::f64::consts::PI;

const MASS: f64 = 3.0;
const MU: f64 = 0.7356548841607255;
const EXCHANGES: [(f64, f64); 2] = [(4.2, 1.0), (0.15, 0.5)];

fn potential(k: f64, p: f64) -> f64 {
    EXCHANGES
        .iter()
        .map(|&(coupling, mass)| {
            let denominator = (k - p).powi(2) + mass * mass;
            if k * p < 1e-12 {
                coupling / (k * k + p * p + mass * mass)
            } else {
                coupling * (4.0 * k * p / denominator).ln_1p() / (4.0 * k * p)
            }
        })
        .sum()
}

fn grid(panels: usize, cutoff: Option<f64>) -> Vec<(f64, f64)> {
    let fermi = (2.0 * MASS * MU).sqrt();
    let upper = cutoff.map_or(1.0, |p| (p - fermi) / (1.0 + p - fermi));
    (0..panels)
        .map(|i| {
            (
                (i as f64 + 0.5) * fermi / panels as f64,
                fermi / panels as f64,
            )
        })
        .chain((0..panels).map(|i| {
            let x = (i as f64 + 0.5) * upper / panels as f64;
            (
                fermi + x / (1.0 - x),
                upper / (panels as f64 * (1.0 - x).powi(2)),
            )
        }))
        .collect()
}

fn norm_max(values: &[f64]) -> f64 {
    values.iter().copied().map(f64::abs).fold(0.0, f64::max)
}

struct Problem {
    momenta: Vec<f64>,
    weights: Vec<f64>,
    xi: Vec<f64>,
    kernel: Vec<f64>,
}

impl Problem {
    fn new(panels: usize, cutoff: Option<f64>) -> Self {
        let points = grid(panels, cutoff);
        let momenta: Vec<_> = points.iter().map(|&(p, _)| p).collect();
        let weights: Vec<_> = points
            .iter()
            .map(|&(p, weight)| weight * p * p / (2.0 * PI * PI))
            .collect();
        let xi = momenta.iter().map(|p| p * p / (2.0 * MASS) - MU).collect();
        let kernel = momenta
            .iter()
            .flat_map(|&k| momenta.iter().map(move |&p| potential(k, p)))
            .collect();
        Self {
            momenta,
            weights,
            xi,
            kernel,
        }
    }

    fn pair_weight(energy: f64, temperature: f64) -> f64 {
        if temperature == 0.0 {
            0.5 / energy
        } else if energy == 0.0 {
            0.25 / temperature
        } else {
            (energy / (2.0 * temperature)).tanh() / (2.0 * energy)
        }
    }

    fn multiply(&self, input: &[f64]) -> Vec<f64> {
        self.kernel
            .chunks_exact(input.len())
            .map(|row| row.iter().zip(input).map(|(&v, &p)| v * p).sum())
            .collect()
    }

    fn leading_eigenvalue(&self, temperature: f64) -> f64 {
        let weighted: Vec<_> = self
            .xi
            .iter()
            .zip(&self.weights)
            .map(|(&xi, &weight)| weight * Self::pair_weight(xi.abs(), temperature))
            .collect();
        let mut v = vec![1.0; self.xi.len()];
        for _ in 0..180 {
            let input: Vec<_> = v.iter().zip(&weighted).map(|(v, w)| v * w).collect();
            let y = self.multiply(&input);
            let scale = norm_max(&y);
            let next: Vec<_> = y.into_iter().map(|value| value / scale).collect();
            if v.iter().zip(&next).all(|(&a, &b)| (a - b).abs() < 5e-13) {
                return scale;
            }
            v = next;
        }
        panic!("normal eigenproblem did not converge");
    }

    fn pair_input(&self, delta: &[f64], temperature: f64) -> Vec<f64> {
        self.xi
            .iter()
            .zip(&self.weights)
            .zip(delta)
            .map(|((&xi, &w), &d)| w * d * Self::pair_weight(xi.hypot(d), temperature))
            .collect()
    }

    fn solve(&self, temperature: f64) -> (Vec<f64>, f64) {
        let mut delta: Vec<_> = self
            .momenta
            .iter()
            .map(|k| 0.35 / (1.0 + (k / 6.0).powi(2)))
            .collect();
        for _ in 0..650 {
            let next = self.multiply(&self.pair_input(&delta, temperature));
            let residual = delta
                .iter()
                .zip(&next)
                .map(|(&a, &b)| (a - b).abs())
                .fold(0.0, f64::max);
            if residual < 2e-12 {
                return (delta, residual);
            }
            delta = next;
        }
        panic!("paired equation did not converge");
    }

    fn at(&self, k: f64, input: &[f64]) -> f64 {
        self.momenta
            .iter()
            .zip(input)
            .map(|(&p, &value)| potential(k, p) * value)
            .sum()
    }
}

fn main() {
    println!("cutoff,panels_per_side,gap_k0,gap_kF,gap_k4,gap_k8,gap_k16,gap_k32,max_residual,normal_eig_T045,critical_temperature");
    for (cutoff, panels) in [
        (Some(8.0), 192),
        (Some(16.0), 192),
        (Some(32.0), 192),
        (Some(64.0), 192),
        (None, 96),
        (None, 192),
        (None, 384),
    ] {
        let problem = Problem::new(panels, cutoff);
        let (delta, residual) = problem.solve(0.0);
        let input = problem.pair_input(&delta, 0.0);
        let fermi = (2.0 * MASS * MU).sqrt();
        let eig = problem.leading_eigenvalue(0.045);
        let (mut lo, mut hi) = (0.0001, 0.2);
        assert!(problem.leading_eigenvalue(lo) > 1.0 && problem.leading_eigenvalue(hi) < 1.0);
        for _ in 0..31 {
            let trial = (lo + hi) / 2.0;
            if problem.leading_eigenvalue(trial) > 1.0 {
                lo = trial;
            } else {
                hi = trial;
            }
        }
        let tc = (lo + hi) / 2.0;
        let label = cutoff.map_or_else(|| "infinite".to_owned(), |x| x.to_string());
        println!("{label},{panels},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{residual:.3e},{eig:.12},{tc:.12}",
            problem.at(0.0,&input),problem.at(fermi,&input),problem.at(4.0,&input),
            problem.at(8.0,&input),problem.at(16.0,&input),problem.at(32.0,&input));
    }
}
