//! Transverse response of a fixed paired profile with straight pair Wilson links.
use super::{grid, Problem, EXCHANGES, MASS, MU};
use std::f64::consts::PI;

// Return the interaction and its first two external-radius derivatives.
// Near k=0, the radial expansion keeps the finite second derivative
// without taking differences of large terms.
fn yukawa_derivatives(k: f64, p: f64) -> [f64; 3] {
    let mut sum = [0.0; 3];
    for (coupling, mass) in EXCHANGES {
        if k < 1e-5 {
            let d = p * p + mass * mass;
            let quadratic = coupling * (-1.0 / d.powi(2) + 4.0 * p * p / (3.0 * d.powi(3)));
            sum[0] += coupling / d + k * k * quadratic;
            sum[1] += 2.0 * k * quadratic;
            sum[2] += 2.0 * quadratic;
            continue;
        }
        let (plus, minus) = (k + p, k - p);
        let (a, b) = (plus * plus + mass * mass, minus * minus + mass * mass);
        let log = (4.0 * k * p / b).ln_1p();
        let prime = 2.0 * (plus / a - minus / b);
        let second =
            2.0 * ((mass * mass - plus * plus) / (a * a) - (mass * mass - minus * minus) / (b * b));
        let coef = coupling / (4.0 * k * p);
        sum[0] += coef * log;
        sum[1] += coef * (prime - log / k);
        sum[2] += coef * (second - 2.0 * prime / k + 2.0 * log / (k * k));
    }
    sum
}

struct Curve<'a> {
    problem: &'a Problem,
    input: Vec<f64>,
    step: f64,
    samples: Vec<[f64; 3]>,
}
impl<'a> Curve<'a> {
    // Apply each derivative of the interaction to the fixed anomalous
    // density to obtain successive derivatives of the solved gap.
    fn integral(&self, k: f64) -> [f64; 3] {
        let mut out = [0.0; 3];
        for (&p, &weight) in self.problem.momenta.iter().zip(&self.input) {
            let derivative = yukawa_derivatives(k, p);
            for (value, delta) in out.iter_mut().zip(derivative) {
                *value += weight * delta;
            }
        }
        out
    }

    fn new(problem: &'a Problem, g: &[f64], step: f64) -> Self {
        let mut curve = Self {
            problem,
            input: problem.pair_input(g, 0.0),
            step,
            samples: Vec::new(),
        };
        curve.samples = (0..=((30.0 / step).round() as usize))
            .map(|i| curve.integral(i as f64 * step))
            .collect();
        curve
    }

    // Interpolate the radial table inside its range and evaluate the
    // original quadrature beyond it.
    fn at(&self, k: f64) -> [f64; 3] {
        let index = k / self.step;
        let i = index as usize;
        if i + 1 >= self.samples.len() {
            return self.integral(k);
        }
        let u = index - i as f64;
        std::array::from_fn(|j| self.samples[i][j] * (1.0 - u) + self.samples[i + 1][j] * u)
    }
}

fn simpson(f: impl Fn(f64) -> f64, lo: f64, hi: f64) -> f64 {
    const PANELS: usize = 12;
    let step = (hi - lo) / PANELS as f64;
    let mut sum = f(lo) + f(hi);
    for i in 1..PANELS {
        sum += if i % 2 == 0 { 2.0 } else { 4.0 } * f(lo + i as f64 * step);
    }
    sum * step / 3.0
}

fn response(curve: &Curve<'_>, panels: usize, angles: usize, q: f64, omega: f64) -> [f64; 5] {
    let (mut density, mut bare, mut paramagnetic, mut seagull) = (0.0, 0.0, 0.0, 0.0);
    for (k, dk) in grid(panels, None) {
        let xi = k * k / (2.0 * MASS) - MU;
        let delta = curve.at(k)[0];
        let energy = xi.hypot(delta);
        let filling = if xi > 0.0 {
            delta.powi(2) / (energy * (energy + xi))
        } else {
            1.0 - xi / energy
        };
        let weight = k * k * dk / (2.0 * PI * PI);
        density += weight * filling;
        for j in 0..angles {
            // Reflection in kz leaves the contracted kernel invariant.
            let u = (j as f64 + 0.5) / angles as f64;
            let kz = k * u;
            let transverse_sq = k * k * (1.0 - u * u);
            let radial = |shift: f64| transverse_sq.sqrt().hypot(kz + q * shift);
            let slope = |shift: f64| {
                let r = radial(shift);
                curve.at(r)[1] / r
            };
            // W_x / k_x, with the straight paths to each endpoint.
            let vertex = simpson(|s| slope(s) - slope(-s), 0.0, 0.5);
            let hessian = |shift: f64| {
                let r = radial(shift);
                let [_, first, second] = curve.at(r);
                let average_x_sq = transverse_sq / 2.0;
                second * average_x_sq / (r * r) + first / r * (1.0 - average_x_sq / (r * r))
            };
            let paired_hessian = |s| hessian(s) + hessian(-s);
            // The two Wilson integrals at q and -q reduce to one triangular convolution.
            let delta_second = -simpson(|s| (3.0 * s - 1.0) * paired_hessian(s), 0.0, 0.5)
                - simpson(|s| (1.0 - s) * paired_hessian(s), 0.5, 1.0);

            let r_plus = radial(0.5);
            let r_minus = radial(-0.5);
            let xi_plus = r_plus * r_plus / (2.0 * MASS) - MU;
            let xi_minus = r_minus * r_minus / (2.0 * MASS) - MU;
            let d_plus = curve.at(r_plus)[0];
            let d_minus = curve.at(r_minus)[0];
            // The difference of the two rotation angles diagonalizing the
            // paired Hamiltonian gives the interband matrix element. Add
            // the straight-path insertion before squaring.
            let half_angle = (d_plus.atan2(xi_plus) - d_minus.atan2(xi_minus)) / 2.0;
            let transition = -half_angle.sin() / MASS;
            let with_wilson = transition + vertex * half_angle.cos();
            let total = xi_plus.hypot(d_plus) + xi_minus.hypot(d_minus);
            let measure = weight / angles as f64;
            let kinematic = measure * transverse_sq * total / (total * total + omega * omega);
            bare += kinematic * transition.powi(2);
            paramagnetic += kinematic * with_wilson.powi(2);
            // The quadratic pair insertion is contracted with the
            // anomalous expectation delta/E. Its contribution accompanies
            // the number-field diamagnetic and interband terms.
            seagull -= measure * (delta / energy) * delta_second;
        }
    }
    [
        density,
        bare,
        paramagnetic,
        seagull,
        density / MASS + seagull - paramagnetic,
    ]
}

pub(super) fn run() {
    let problem = Problem::new(384, None);
    let (gap, _) = problem.solve(0.0);
    println!("radial_panels_per_side,angular_panels,curve_step,q,omega,n,bare_para,gauged_para,pair_seagull,K_T,D_T");
    for (radial, angles, step) in [(96, 48, 0.025), (192, 96, 0.0125), (384, 192, 0.00625)] {
        let curve = Curve::new(&problem, &gap, step);
        for (q, omega) in [
            (0.0, 0.0),
            (0.04, 0.0),
            (0.4, 0.0),
            (0.8, 0.0),
            (0.8, 0.6),
            (1.2, 0.6),
        ] {
            let [n, bare, para, seagull, kernel] = response(&curve, radial, angles, q, omega);
            if q == 0.0 {
                assert!(para < 1e-20 && seagull.abs() < 1e-15 && (kernel - n / MASS).abs() < 1e-15);
            }
            assert!(kernel.is_finite() && kernel > 0.0);
            let screened = 1.0 / ((q * q + (omega / 4.0).powi(2)) / (4.0 * PI * 0.15) + kernel);
            println!("{radial},{angles},{step},{q},{omega},{n:.12},{bare:.12},{para:.12},{seagull:.12},{kernel:.12},{screened:.12}");
        }
    }
}
