//! Momentum-dependent balanced gap with a static paired-screening closure.
#[path = "off_shell_gap/common_phase.rs"]
mod common_phase;
#[path = "off_shell_gap/retarded.rs"]
mod retarded;

use std::f64::consts::PI;

const N0: f64 = 5.0 / (2.0 * PI * PI);
const V_F: f64 = 0.2;
const SHELL: f64 = 0.02;
const G2: f64 = 0.4 * PI;
const M_D2: f64 = 8.0 * G2 * N0;

#[derive(Clone, Copy)]
enum Screen {
    Massive,
    Normal,
    Paired,
}

fn lindhard(q: f64) -> f64 {
    let t = q / 2.0;
    if t < 1e-4 {
        return 1.0 - t * t / 3.0;
    }
    if (t - 1.0).abs() < 1e-12 {
        return 0.5;
    }
    0.5 + (1.0 - t * t) / (4.0 * t) * ((1.0 + t) / (1.0 - t).abs()).ln()
}

fn wide_shell(x: f64) -> f64 {
    if x < 0.15 {
        return x * x * (1.0 / 18.0 - x * x / 150.0 + x.powi(4) / 980.0);
    }
    let length = (x / 2.0).asinh();
    let n = 48;
    let mut sum = 1.0 + length / length.sinh();
    for i in 1..n {
        let z = length * f64::from(i) / f64::from(n);
        let weight = if i % 2 == 0 { 2.0 } else { 4.0 };
        sum += weight * z / z.sinh();
    }
    1.0 - 2.0 / x * sum * length / (3.0 * f64::from(n))
}

fn interpolate(values: &[f64], point: f64) -> f64 {
    let index = (point.floor() as usize).min(values.len() - 2);
    values[index] + (point - index as f64) * (values[index + 1] - values[index])
}

struct Kernel {
    screening: Vec<f64>,
    log_step: f64,
}

impl Kernel {
    fn new(screen: Screen, gap_at_surface: f64) -> Self {
        let n = 2048;
        let step = (35.0 + 2.3_f64.ln()) / f64::from(n);
        let quotient = |log_q: f64| {
            let q = log_q.exp();
            let suppression = match screen {
                Screen::Massive => return 0.0,
                Screen::Normal => 1.0,
                Screen::Paired => wide_shell(V_F * q / gap_at_surface),
            };
            1.0 / (1.0 + M_D2 * lindhard(q) * suppression / (q * q))
        };
        let mut primitive = vec![0.0];
        let mut left = quotient(-35.0);
        for i in 1..=n {
            let x = -35.0 + f64::from(i) * step;
            let right = quotient(x);
            let area = step * (left + 4.0 * quotient(x - step / 2.0) + right) / 6.0;
            primitive.push(primitive.last().unwrap() + area);
            left = right;
        }
        Self {
            screening: primitive,
            log_step: step,
        }
    }

    fn integral(&self, q: f64) -> f64 {
        interpolate(&self.screening, (q.ln() + 35.0) / self.log_step)
    }

    fn at(&self, p: f64, k: f64, transfer_minimum: f64) -> f64 {
        let transfer_maximum = p + k;
        let massive = (4.0 * p * k / (1.0 + transfer_minimum.powi(2))).ln_1p() / (4.0 * p * k);
        let screened =
            (self.integral(transfer_maximum) - self.integral(transfer_minimum)) / (2.0 * p * k);
        G2 * (4.0 * massive / 3.0 + 2.0 * screened / 3.0)
    }
}

struct Grid {
    u: Vec<f64>,
    xi: Vec<f64>,
    weight: Vec<f64>,
    unit: f64,
    width: f64,
}

impl Grid {
    fn new(n: u32) -> Self {
        assert!(n % 2 == 0);
        let unit = SHELL / (3.0 * PI / 5.0_f64.ln()).sinh();
        let span = (SHELL / unit).asinh();
        let width = 2.0 * span / f64::from(n);
        let u: Vec<_> = (0..n)
            .map(|i| -span + (f64::from(i) + 0.5) * width)
            .collect();
        let xi = u.iter().map(|x| unit * x.sinh()).collect();
        let weight = u.iter().map(|x| unit * x.cosh() * width).collect();
        Self {
            u,
            xi,
            weight,
            unit,
            width,
        }
    }

    fn surface(values: &[f64]) -> f64 {
        let middle = values.len() / 2;
        (values[middle - 1] + values[middle]) / 2.0
    }

    fn radial_kernel(&self, kernel: &Kernel, i: usize, j: usize) -> f64 {
        let p = 1.0 + self.xi[i] / V_F;
        let k = 1.0 + self.xi[j] / V_F;
        if i != j {
            return kernel.at(p, k, (p - k).abs());
        }
        // Average the singular diagonal over the internal radial cell.
        // Map each half of that cell with z² and avoid the endpoint.
        let n = 32;
        let mut total = 0.0;
        for m in 0..n {
            let z = (f64::from(m) + 0.5) / f64::from(n);
            for direction in [-1.0, 1.0] {
                let u = self.u[j] + direction * 0.5 * self.width * z * z;
                let other = 1.0 + self.unit * u.sinh() / V_F;
                total += z * kernel.at(p, other, (p - other).abs());
            }
        }
        total / f64::from(n)
    }

    fn update(&self, values: &[f64], screen: Screen) -> Vec<f64> {
        let kernel = Kernel::new(screen, Self::surface(values));
        self.apply(values, &kernel)
    }

    fn apply(&self, values: &[f64], kernel: &Kernel) -> Vec<f64> {
        let response: Vec<_> = self
            .xi
            .iter()
            .zip(values)
            .zip(&self.weight)
            .map(|((&xi, &gap), &w)| 0.5 * N0 * w * gap / xi.hypot(gap))
            .collect();
        (0..self.xi.len())
            .map(|i| {
                response
                    .iter()
                    .enumerate()
                    .map(|(j, &value)| value * self.radial_kernel(kernel, i, j))
                    .sum()
            })
            .collect()
    }

    fn solve(&self, screen: Screen, seed: f64) -> (Vec<f64>, f64) {
        let mut last = vec![seed; self.xi.len()];
        for _ in 0..260 {
            let next = self.update(&last, screen);
            let relative = next
                .iter()
                .zip(&last)
                .map(|(new, old)| ((new - old) / new).abs())
                .fold(0.0, f64::max);
            if relative < 2e-10 {
                return (next, relative);
            }
            last = next;
        }
        panic!("positive gap profile did not converge");
    }

    fn potential(&self, values: &[f64]) -> f64 {
        // Fermion determinant plus the stationary quadratic pairing cost,
        // with the output interaction held fixed in the variation.
        -self
            .xi
            .iter()
            .zip(values)
            .zip(&self.weight)
            .map(|((&xi, &gap), &w)| {
                let e = xi.hypot(gap);
                let shift = gap * gap / (e + xi.abs());
                0.5 * N0 * w * shift * shift / e
            })
            .sum::<f64>()
    }

    fn feedback(&self, values: &[f64], epsilon: f64) -> f64 {
        let perturb = |sign: f64| {
            values
                .iter()
                .map(|d| d * (1.0 + sign * epsilon))
                .collect::<Vec<_>>()
        };
        let plus = self.update(&perturb(1.0), Screen::Paired);
        let minus = self.update(&perturb(-1.0), Screen::Paired);
        plus.iter()
            .zip(&minus)
            .zip(values)
            .map(|((a, b), d)| (a - b) / (2.0 * epsilon * d))
            .fold(0.0, f64::max)
    }
}

// Solve the static linearized equation for a uniform rescaling of the kernel.
fn linear_response(matrix: &[Vec<f64>], source: &[f64]) -> Vec<f64> {
    let mut state = source.to_vec();
    for _ in 0..260 {
        let next: Vec<_> = matrix
            .iter()
            .zip(source)
            .map(|(row, drive)| drive + row.iter().zip(&state).map(|(a, b)| a * b).sum::<f64>())
            .collect();
        let step = next
            .iter()
            .zip(&state)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        state = next;
        if step < 1e-14 {
            return state;
        }
    }
    panic!("static linear response did not converge");
}

// Cross-check the linearization by solving the full nonlinear problem at
// positive and negative source values. The perturbation scales only the
// output kernel, so the Debye-mass normalization inside it is fixed.
fn resolve(grid: &Grid, baseline: &[f64], strength: f64, feedback: bool) -> Vec<f64> {
    let frozen = Kernel::new(Screen::Paired, Grid::surface(baseline));
    let mut state = baseline.to_vec();
    for _ in 0..260 {
        let mut next = if feedback {
            grid.update(&state, Screen::Paired)
        } else {
            grid.apply(&state, &frozen)
        };
        for value in &mut next {
            *value *= strength;
        }
        let step = next
            .iter()
            .zip(&state)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        state = next;
        if step < 1e-15 {
            return state;
        }
    }
    panic!("perturbed gap profile did not converge");
}

fn static_response(mode: &str) {
    let grid = Grid::new(96);
    let (gap, _) = grid.solve(Screen::Paired, 0.001);
    let n = gap.len();
    let surface = Grid::surface(&gap);
    let baseline = Kernel::new(Screen::Paired, surface);
    let delta = surface * 1e-4;
    let positive = grid.apply(&gap, &Kernel::new(Screen::Paired, surface + delta));
    let negative = grid.apply(&gap, &Kernel::new(Screen::Paired, surface - delta));
    let frozen: Vec<Vec<_>> = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| {
                    let xi = grid.xi[j];
                    let derivative =
                        0.5 * N0 * grid.weight[j] * xi.powi(2) / xi.hypot(gap[j]).powi(3);
                    grid.radial_kernel(&baseline, i, j) * derivative
                })
                .collect()
        })
        .collect();
    let mut feedback = frozen.clone();
    // The screening only sees the average of the two central grid gaps.
    for i in 0..n {
        let derivative = (positive[i] - negative[i]) / (4.0 * delta);
        feedback[i][n / 2 - 1] += derivative;
        feedback[i][n / 2] += derivative;
    }
    let fixed_response = linear_response(&frozen, &gap);
    let full_response = linear_response(&feedback, &gap);
    let weighted_norm = |matrix: &[Vec<f64>]| {
        matrix
            .iter()
            .zip(&gap)
            .map(|(row, d)| {
                row.iter()
                    .zip(&gap)
                    .map(|(value, weight)| value.abs() * weight)
                    .sum::<f64>()
                    / d
            })
            .fold(0.0, f64::max)
    };
    let frozen_norm = weighted_norm(&frozen);
    let full_norm = weighted_norm(&feedback);
    assert!(frozen_norm < full_norm && full_norm < 1.0);
    if mode == "--static-matrix" {
        println!("i,j,source,frozen,feedback");
        for i in 0..n {
            for j in 0..n {
                println!(
                    "{i},{j},{:.15e},{:.15e},{:.15e}",
                    gap[i], frozen[i][j], feedback[i][j]
                );
            }
        }
    } else if mode == "--static-curve" {
        println!("xi,frozen,feedback");
        for i in 0..n {
            println!(
                "{:.14e},{:.14e},{:.14e}",
                grid.xi[i],
                fixed_response[i] / gap[i],
                full_response[i] / gap[i]
            );
        }
    } else {
        let normalized = |response: &[f64]| Grid::surface(response) / surface;
        let exact = |active| {
            let step = 5e-5;
            let high = Grid::surface(&resolve(&grid, &gap, 1.0 + step, active));
            let low = Grid::surface(&resolve(&grid, &gap, 1.0 - step, active));
            (high - low) / (2.0 * step * surface)
        };
        let fixed = normalized(&fixed_response);
        let full = normalized(&full_response);
        let fixed_difference = exact(false);
        let full_difference = exact(true);
        assert!((fixed - fixed_difference).abs() < 2e-5);
        assert!((full - full_difference).abs() < 2e-5);
        println!("DS-B48 frozen_log_response={fixed:.12} feedback_log_response={full:.12} frozen_resolve={fixed_difference:.12} feedback_resolve={full_difference:.12}");
        println!(
            "DS-B49 frozen_weighted_norm={frozen_norm:.12} feedback_weighted_norm={full_norm:.12}"
        );
    }
}

fn main() {
    if let Some(mode @ ("--common-phase" | "--common-phase-curve")) =
        std::env::args().nth(1).as_deref()
    {
        common_phase::run(mode == "--common-phase-curve");
        return;
    }
    if let Some(mode @ ("--retarded-charge" | "--retarded-charge-curve")) =
        std::env::args().nth(1).as_deref()
    {
        retarded::run(mode == "--retarded-charge-curve");
        return;
    }
    if let Some(mode @ ("--static-response" | "--static-matrix" | "--static-curve")) =
        std::env::args().nth(1).as_deref()
    {
        static_response(mode);
        return;
    }
    assert!((wide_shell(1.0) - 0.049760394883).abs() < 2e-8);
    let coarse = Grid::new(48);
    let grid = Grid::new(96);
    let (coarse_gap, _) = coarse.solve(Screen::Paired, 0.001);
    let (massive, _) = grid.solve(Screen::Massive, 0.001);
    let (normal, _) = grid.solve(Screen::Normal, 0.001);
    let (paired, residual) = grid.solve(Screen::Paired, 0.001);
    let (second_seed, _) = grid.solve(Screen::Paired, 0.00003);
    let gap = Grid::surface(&paired);
    assert!((Grid::surface(&second_seed) / gap - 1.0).abs() < 1e-7);
    assert!((Grid::surface(&coarse_gap) / gap - 1.0).abs() < 2e-3);
    assert!(gap > Grid::surface(&normal) && Grid::surface(&normal) > Grid::surface(&massive));
    let feedback = grid.feedback(&paired, 1e-4);
    assert!((feedback - grid.feedback(&paired, 5e-5)).abs() < 2e-5);
    assert!(feedback < 1.0 && grid.potential(&paired) < 0.0);
    if std::env::args().nth(1).as_deref() == Some("--curve") {
        println!("xi,massive,normal,paired");
        for (i, xi) in grid.xi.iter().enumerate() {
            println!(
                "{xi:.12},{:.12},{:.12},{:.12}",
                massive[i], normal[i], paired[i]
            );
        }
        return;
    }
    println!("DS-B44 massive_gap={:.12} normal_screened_gap={:.12} paired_feedback_gap={gap:.12} coarse_paired_gap={:.12}",
        Grid::surface(&massive), Grid::surface(&normal), Grid::surface(&coarse_gap));
    println!("DS-B45 relative_residual={residual:.4e} max_weighted_linear_response={feedback:.12} fixed_interaction_grand_potential={:.12}",
        grid.potential(&paired));
}
