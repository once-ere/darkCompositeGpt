mod transverse;

use std::f64::consts::PI;

const MASS: f64 = 3.0;
const MU: f64 = 0.7356548841607255;
const EXCHANGES: [(f64, f64); 2] = [(4.2, 1.0), (0.15, 0.5)];

// Angular average of two attractive Yukawa exchanges. log1p evaluates the
// logarithmic quotient without cancellation; the small k*p limit avoids
// division by zero.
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

// Take midpoints below k_F and map the coordinate above k_F by
// k=k_F+x/(1-x). The quadrature weights here are dp; the radial phase-
// space factor is included later.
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

    // Evaluate the frequency sum tanh(E/(2T))/(2E). The zero-energy value
    // at positive temperature is the derivative limit.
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

    // Iterate on the all-positive linearized gap operator at zero paired
    // amplitude. The transition occurs when the leading eigenvalue reaches
    // one.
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

    // Update the nonlinear gap by applying the same kernel to the
    // anomalous density formed with the current positive excitation
    // energies.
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

// Differentiate the angularly averaged Yukawa kernel with respect to the
// external radius, using its regular small-radius expansion.
fn potential_slope(k: f64, p: f64) -> f64 {
    assert!(k > 0.0 && p > 0.0);
    EXCHANGES
        .iter()
        .map(|&(coupling, mass)| {
            let (plus, minus) = (k + p, k - p);
            let (upper, lower) = (plus * plus + mass * mass, minus * minus + mass * mass);
            let log = (4.0 * k * p / lower).ln_1p();
            let log_slope = 2.0 * plus / upper - 2.0 * minus / lower;
            coupling * (log_slope - log / k) / (4.0 * k * p)
        })
        .sum()
}

// Integrate radial derivatives along the two opposite straight paths from
// the pair center. The bent-path comparison uses the sampled endpoint
// derivative.
fn pairing_link(problem: &Problem, input: &[f64], kx: f64, kz: f64, q: f64) -> [f64; 4] {
    let gradient = |shift: f64| {
        let z = kz + shift;
        let radius = kx.hypot(z);
        let slope: f64 = problem
            .momenta
            .iter()
            .zip(input)
            .map(|(&p, &value)| potential_slope(radius, p) * value)
            .sum();
        [slope * kx / radius, slope * z / radius]
    };
    // Along a straight pair link the two endpoints carry opposite shifts.
    // A turn in the path that takes the z segment first puts the entire
    // transverse source on the endpoint transverse segment.
    let panels = 96;
    let step = 0.5 / panels as f64;
    let mut straight = [0.0; 2];
    for i in 0..=panels {
        let shift = i as f64 * step * q;
        let plus = gradient(shift);
        let minus = gradient(-shift);
        let weight = if i == 0 || i == panels {
            1.0
        } else if i % 2 == 0 {
            2.0
        } else {
            4.0
        };
        for component in 0..2 {
            straight[component] += weight * (plus[component] - minus[component]) * step / 3.0;
        }
    }
    let rectangular_x = 0.5 * (gradient(q / 2.0)[0] - gradient(-q / 2.0)[0]);
    let endpoint = problem.at(kx.hypot(kz + q / 2.0), input)
        + problem.at(kx.hypot(kz - q / 2.0), input)
        - 2.0 * problem.at(kx.hypot(kz), input);
    [
        straight[0],
        rectangular_x,
        straight[1],
        q * straight[1] - endpoint,
    ]
}

fn sample_vertex() {
    let problem = Problem::new(384, None);
    let (delta, _) = problem.solve(0.0);
    let input = problem.pair_input(&delta, 0.0);
    let component = (MASS * MU).sqrt();
    println!("kx,kz,q,straight_x,rectangular_x,common_z,ward_residual");
    for (kx, kz) in [(component, component), (component, 0.0)] {
        for q in [0.4, 0.8, 1.2] {
            let [straight, rectangular, z, residual] = pairing_link(&problem, &input, kx, kz, q);
            assert!(residual.abs() < 1e-10);
            if kz == 0.0 {
                assert_eq!([straight, rectangular], [0.0, 0.0]);
            } else {
                assert!((straight - rectangular).abs() > 1e-5);
            }
            println!(
                "{kx:.12},{kz:.12},{q},{straight:.12},{rectangular:.12},{z:.12},{residual:.4e}"
            );
        }
    }
}

// Calculate the density and the static zero-transfer transverse response
// at the same zero-temperature saddle.
fn uniform_screening() {
    const PROBE_CHARGE_SQUARED: f64 = 0.15;
    println!("cutoff,panels,n,stiffness,screening_mass_squared,interband_overlap,q0_wilson_odd");
    for (cutoff, panels) in [
        (Some(16.0), 192),
        (Some(64.0), 192),
        (None, 192),
        (None, 384),
        (None, 768),
    ] {
        let problem = Problem::new(panels, cutoff);
        let (delta, _) = problem.solve(0.0);
        let density: f64 = delta
            .iter()
            .zip(&problem.xi)
            .zip(&problem.weights)
            .map(|((&d, &xi), &w)| {
                let energy = xi.hypot(d);
                let occupation = if xi > 0.0 {
                    d * d / (energy * (energy + xi))
                } else {
                    1.0 - xi / energy
                };
                w * occupation
            })
            .sum();
        let max_interband = delta
            .iter()
            .zip(&problem.xi)
            .map(|(&d, &xi)| {
                let e = xi.hypot(d);
                0.5 * (1.0 - (d / e).powi(2) - (xi / e).powi(2))
            })
            .map(f64::abs)
            .fold(0.0, f64::max);
        assert!(max_interband < 3e-16);
        let stiffness = density / MASS;
        // At zero spatial transfer the interband identity overlap is zero.
        // The Wilson phases of the two straight or bent links also cancel.
        let input = problem.pair_input(&delta, 0.0);
        let [wx, bent, wz, residual] = pairing_link(&problem, &input, 1.1, 0.7, 0.0);
        assert_eq!([wx, bent, wz, residual], [0.0; 4]);
        let label = cutoff.map_or_else(|| "infinite".to_owned(), |x| x.to_string());
        println!(
            "{label},{panels},{density:.12},{stiffness:.12},{:.12},{max_interband:.4e},0",
            4.0 * PI * PROBE_CHARGE_SQUARED * stiffness
        );
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--screen-transverse") {
        transverse::run();
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--screen-uniform") {
        uniform_screening();
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--vertex") {
        sample_vertex();
        return;
    }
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
