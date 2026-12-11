use std::f64::consts::PI;
use std::ops::{Add, Mul, Sub};

const TEMPERATURE: f64 = 0.045;
const MASSIVE: f64 = 4.2;
const ABELIAN: f64 = 0.15;
const CHEMICAL_OFFSET: f64 = 0.12;

#[derive(Clone, Copy, Default)]
struct C(f64, f64);
impl C {
    fn norm(self) -> f64 {
        self.0.hypot(self.1)
    }
    fn over(self, rhs: Self) -> Self {
        let d = rhs.0 * rhs.0 + rhs.1 * rhs.1;
        Self(
            (self.0 * rhs.0 + self.1 * rhs.1) / d,
            (self.1 * rhs.0 - self.0 * rhs.1) / d,
        )
    }
    fn scale(self, s: f64) -> Self {
        Self(self.0 * s, self.1 * s)
    }
}
impl Add for C {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1)
    }
}
impl Sub for C {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1)
    }
}
impl Mul for C {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        Self(self.0 * b.0 - self.1 * b.1, self.0 * b.1 + self.1 * b.0)
    }
}

#[derive(Clone, Copy, Default)]
struct M([C; 4]);
impl M {
    fn diag(a: C, b: C) -> Self {
        Self([a, C::default(), C::default(), b])
    }
    fn i() -> Self {
        Self::diag(C(1.0, 0.0), C(1.0, 0.0))
    }
    fn scale(self, s: f64) -> Self {
        Self(self.0.map(|x| x.scale(s)))
    }
    fn cmul(self, s: C) -> Self {
        Self(self.0.map(|x| x * s))
    }
    fn norm(self) -> f64 {
        self.0.into_iter().map(C::norm).fold(0.0, f64::max)
    }
    fn inv(self) -> Self {
        let [a, b, c, d] = self.0;
        let det = a * d - b * c;
        Self([
            d.over(det),
            b.scale(-1.0).over(det),
            c.scale(-1.0).over(det),
            a.over(det),
        ])
    }
    fn trace_product(self, r: Self) -> C {
        let [a, b, c, d] = self.0;
        let [e, f, g, h] = r.0;
        a * e + b * g + c * f + d * h
    }
}
impl Add for M {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] + b.0[i]))
    }
}
impl Sub for M {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] - b.0[i]))
    }
}
impl Mul for M {
    type Output = Self;
    fn mul(self, r: Self) -> Self {
        let [a, b, c, d] = self.0;
        let [e, f, g, h] = r.0;
        Self([a * e + b * g, a * f + b * h, c * e + d * g, c * f + d * h])
    }
}

const REFERENCE_SIDE: usize = 4;

struct Lattice {
    spacing: f64,
    normal_ordered: bool,
    vacuum_shift: f64,
    renormalized_mu: f64,
    subtract: Vec<Vec<usize>>,
    add: Vec<Vec<usize>>,
    bare_h: Vec<M>,
    instantaneous: Vec<f64>,
    d0: Vec<f64>,
}

impl Lattice {
    fn new(side: usize, normal_ordered: bool) -> Self {
        // Physical box, free mass and Yukawa parameters match the side-4 lattice.
        let spacing = REFERENCE_SIDE as f64 / side as f64;
        let points = side.pow(3);
        let decode = |i: usize| [i / (side * side), i / side % side, i % side];
        let shifted = |p, q, sign: isize| {
            decode(p).into_iter().zip(decode(q)).fold(0, |i, (a, b)| {
                i * side + (a as isize + sign * b as isize).rem_euclid(side as isize) as usize
            })
        };
        let angles = |i| decode(i).map(|j| 2.0 * PI * j as f64 / side as f64);
        let q2 = |i| {
            angles(i)
                .map(|x| 4.0 * (x / 2.0).sin().powi(2))
                .iter()
                .sum::<f64>()
        };
        let abelian = |hat_squared: f64, a: f64| ABELIAN / a / (0.25 * a * a + hat_squared);
        let exchange = |hat_squared: f64, a: f64| {
            MASSIVE / a / (a * a + hat_squared) + abelian(hat_squared, a)
        };
        let d0: Vec<_> = (0..points).map(|i| abelian(q2(i), spacing)).collect();
        let instantaneous: Vec<_> = (0..points).map(|i| exchange(q2(i), spacing)).collect();
        let vacuum_shift = instantaneous.iter().sum::<f64>() / (2.0 * points as f64);
        let reference_shift = if normal_ordered && side != REFERENCE_SIDE {
            let sums: [f64; REFERENCE_SIDE] = std::array::from_fn(|i| {
                4.0 * (PI * i as f64 / REFERENCE_SIDE as f64).sin().powi(2)
            });
            let mut reference_total = 0.0;
            for x in sums {
                for y in sums {
                    for z in sums {
                        reference_total += exchange(x + y + z, 1.0);
                    }
                }
            }
            reference_total / (2 * REFERENCE_SIDE.pow(3)) as f64
        } else {
            vacuum_shift
        };
        let renormalized_mu = (1.0 + CHEMICAL_OFFSET) - reference_shift;
        let bare_mu = if normal_ordered {
            renormalized_mu
        } else {
            1.0 + CHEMICAL_OFFSET
        };
        Self {
            spacing,
            normal_ordered,
            vacuum_shift,
            renormalized_mu,
            subtract: (0..points)
                .map(|p| (0..points).map(|q| shifted(p, q, -1)).collect())
                .collect(),
            add: (0..points)
                .map(|p| (0..points).map(|q| shifted(p, q, 1)).collect())
                .collect(),
            bare_h: (0..points)
                .map(|i| {
                    let xi = if side == REFERENCE_SIDE && !normal_ordered {
                        -angles(i).map(f64::cos).iter().sum::<f64>() / 3.0 - CHEMICAL_OFFSET
                    } else {
                        q2(i) / (6.0 * spacing.powi(2)) - bare_mu
                    };
                    M::diag(C(xi, 0.0), C(-xi, 0.0))
                })
                .collect(),
            instantaneous,
            d0,
        }
    }
}

struct Reference {
    energy: f64,
    h: M,
    projectors: [M; 2],
    occupation: [f64; 2],
}

impl Reference {
    fn new(h: M) -> Self {
        let [a, b, c, d] = h.0;
        assert!((a + d).norm() < 1e-12 && a.1.abs() < 1e-12);
        assert!((b - C(c.0, -c.1)).norm() < 1e-12);
        let energy = h.0[0].0.hypot(h.0[1].norm());
        let direction = h.scale(1.0 / energy);
        Self {
            energy,
            h,
            projectors: [
                (M::i() - direction).scale(0.5),
                (M::i() + direction).scale(0.5),
            ],
            occupation: [
                1.0 / (1.0 + (-energy / TEMPERATURE).exp()),
                1.0 / (1.0 + (energy / TEMPERATURE).exp()),
            ],
        }
    }

    fn green(&self, n: i32) -> M {
        let frequency = omega(n);
        (M::i().cmul(C(0.0, frequency)) + self.h)
            .scale(-1.0 / (frequency * frequency + self.energy * self.energy))
    }

    fn sum(&self) -> M {
        self.h
            .scale(-(self.energy / (2.0 * TEMPERATURE)).tanh() / (2.0 * self.energy))
    }

    fn bubble(&self, other: &Self, m: i32) -> f64 {
        let boson = 2.0 * PI * TEMPERATURE * f64::from(m);
        let mut value = 0.0;
        for (a, sign_a) in [-1.0, 1.0].into_iter().enumerate() {
            for (b, sign_b) in [-1.0, 1.0].into_iter().enumerate() {
                let energy_difference = sign_b * other.energy - sign_a * self.energy;
                let fa = self.occupation[a];
                let quotient = if m == 0 && energy_difference.abs() < 1e-10 {
                    fa * (1.0 - fa) / TEMPERATURE
                } else {
                    (fa - other.occupation[b]) * energy_difference
                        / (energy_difference.powi(2) + boson.powi(2))
                };
                value += self.projectors[a].trace_product(other.projectors[b]).0 * quotient;
            }
        }
        value
    }
}

fn omega(n: i32) -> f64 {
    PI * TEMPERATURE * f64::from(2 * n + 1)
}

fn anomalous(source: f64) -> M {
    M([C::default(), C(source, 0.0), C(source, 0.0), C::default()])
}

struct Solution {
    static_sigma: Vec<M>,
    dynamic_sigma: Vec<M>,
    pi_static: f64,
    pi_transfer: f64,
    screened_static: f64,
    residual: f64,
    ward_sigma_error: f64,
    ward_pi_error: f64,
}

impl Solution {
    fn gap(&self, p: usize, half: i32) -> f64 {
        (self.static_sigma[p] + self.dynamic_sigma[p * half as usize]).0[1].0
    }
}

fn equilibrium(lattice: &Lattice, half: i32, source: f64, warm: Option<&Solution>) -> Solution {
    let momenta = lattice.bare_h.len();
    let mut static_sigma = warm.map_or_else(
        || vec![anomalous(0.23); momenta],
        |s| s.static_sigma.clone(),
    );
    let mut dynamic_sigma = warm.map_or_else(
        || vec![M::default(); momenta * half as usize],
        |s| s.dynamic_sigma.clone(),
    );
    let stride = (4 * half) as usize;
    let ext = |p: usize, n: i32| p * stride + (n + 2 * half) as usize;
    let pos = |p: usize, n: i32| p * half as usize + n as usize;
    let transfer = |q: usize, m: i32| q * (half as usize + 1) + m.unsigned_abs() as usize;
    let weight = TEMPERATURE / momenta as f64;
    let mut reference = vec![M::default(); momenta * stride];
    let mut green = reference.clone();
    let mut dynamic_d = vec![0.0; momenta * (half as usize + 1)];
    let mut polarization = dynamic_d.clone();
    let accelerated = lattice.normal_ordered && lattice.spacing < 1.0;
    let mut previous: Option<(Vec<M>, Vec<M>)> = None;
    let mut last_residual = f64::INFINITY;
    for _ in 0..320 {
        let h: Vec<_> = lattice
            .bare_h
            .iter()
            .zip(&static_sigma)
            .map(|(&bare, &sigma)| Reference::new(bare + sigma + anomalous(source)))
            .collect();
        for p in 0..momenta {
            for n in -2 * half..2 * half {
                let g_ref = h[p].green(n);
                reference[ext(p, n)] = g_ref;
                let positive = if n < 0 { -n - 1 } else { n };
                green[ext(p, n)] = if positive >= half {
                    g_ref
                } else {
                    let M(mut sigma) = dynamic_sigma[pos(p, positive)];
                    if n < 0 {
                        for entry in &mut sigma {
                            entry.1 = -entry.1;
                        }
                    }
                    (M::i().cmul(C(0.0, omega(n))) - h[p].h - M(sigma)).inv()
                };
            }
        }

        // Match the instantaneous exchange to the exact equal-time reference sum.
        let density: Vec<_> = (0..momenta)
            .map(|p| {
                let mut density = h[p].sum();
                if lattice.normal_ordered {
                    density = density + M::diag(C(0.5, 0.0), C(-0.5, 0.0));
                }
                for n in -half..half {
                    let i = ext(p, n);
                    density = density + (green[i] - reference[i]).scale(TEMPERATURE);
                }
                density
            })
            .collect();
        let mut new_static = vec![M::default(); momenta];
        for (p, value) in new_static.iter_mut().enumerate() {
            for q in 0..momenta {
                *value = *value
                    + density[lattice.subtract[p][q]]
                        .scale(-lattice.instantaneous[q] / momenta as f64);
            }
        }

        for q in 0..momenta {
            for m in 0..=half {
                let mut pi = 0.0;
                let mut imaginary_pi = 0.0;
                for p in 0..momenta {
                    let pq = lattice.add[p][q];
                    pi += h[p].bubble(&h[pq], m) / momenta as f64;
                    // The difference vanishes outside the union of both windows.
                    for n in -half - m..half {
                        let old = ext(p, n);
                        let new = ext(pq, n + m);
                        let difference = green[old].trace_product(green[new])
                            - reference[old].trace_product(reference[new]);
                        pi -= weight * difference.0;
                        imaginary_pi -= weight * difference.1;
                    }
                }
                assert!(imaginary_pi.abs() < 1e-12);
                let index = transfer(q, m);
                assert!(1.0 + lattice.d0[q] * pi > 0.0);
                polarization[index] = pi;
                dynamic_d[index] = -lattice.d0[q].powi(2) * pi / (1.0 + lattice.d0[q] * pi);
            }
        }

        let mut new_dynamic = vec![M::default(); dynamic_sigma.len()];
        for p in 0..momenta {
            for n in 0..half {
                let mut sigma = M::default();
                for q in 0..momenta {
                    let pq = lattice.subtract[p][q];
                    for m in -half..=half {
                        sigma = sigma
                            + green[ext(pq, n - m)].scale(-weight * dynamic_d[transfer(q, m)]);
                    }
                }
                new_dynamic[pos(p, n)] = sigma;
            }
        }

        let residual = static_sigma
            .iter()
            .chain(&dynamic_sigma)
            .zip(new_static.iter().chain(&new_dynamic))
            .map(|(&a, &b)| (a - b).norm())
            .fold(0.0, f64::max);
        last_residual = residual;
        if residual < 1e-13 {
            let charge = M::diag(C(1.0, 0.0), C(-1.0, 0.0));
            let gauge = |left: M, right: M| (charge * left - right * charge).cmul(C(0.0, 1.0));
            // External transfer is one boson quantum with zero spatial momentum.
            // The reference bubble is evaluated on its infinite frequency domain.
            let mut ward_pi_error: f64 = 0.0;
            for q in 0..momenta {
                for m in 0..half {
                    let mut ward_pi = C::default();
                    for p in 0..momenta {
                        let pq = lattice.add[p][q];
                        // The four terms can differ from their reference only on this union.
                        for n in -half - m - 1..half {
                            let a = ext(p, n);
                            let ap = ext(p, n + 1);
                            let b = ext(pq, n + m);
                            let bp = ext(pq, n + m + 1);
                            let insertion = |g: &[M]| {
                                gauge(g[b], g[bp]).trace_product(g[a])
                                    + g[bp].trace_product(gauge(g[a], g[ap]))
                            };
                            ward_pi = ward_pi + (insertion(&green) - insertion(&reference));
                        }
                    }
                    ward_pi_error = ward_pi_error.max(ward_pi.scale(weight).norm());
                }
            }
            let mut ward_sigma_error: f64 = 0.0;
            for p in 0..momenta {
                for n in 0..half - 1 {
                    let mut ds = M::default();
                    for q in 0..momenta {
                        let pq = lattice.subtract[p][q];
                        ds = ds
                            + gauge(density[pq], density[pq])
                                .scale(-lattice.instantaneous[q] / momenta as f64);
                        for m in -half..=half {
                            let x = gauge(green[ext(pq, n - m)], green[ext(pq, n - m + 1)]);
                            ds = ds + x.scale(-weight * dynamic_d[transfer(q, m)]);
                        }
                    }
                    let expected = gauge(
                        static_sigma[p] + dynamic_sigma[pos(p, n)],
                        static_sigma[p] + dynamic_sigma[pos(p, n + 1)],
                    );
                    ward_sigma_error = ward_sigma_error.max((ds - expected).norm());
                }
            }
            assert!(ward_sigma_error < 3e-13 && ward_pi_error < 1e-12);
            return Solution {
                static_sigma,
                dynamic_sigma,
                pi_static: polarization[0],
                pi_transfer: polarization[transfer(1, 1)],
                screened_static: lattice.d0[0] + dynamic_d[0],
                residual,
                ward_sigma_error,
                ward_pi_error,
            };
        }
        let next = new_static.into_iter().chain(new_dynamic);
        if accelerated {
            // Depth-one Anderson mixing. Limit the extrapolation near a
            // branch change, where a secant estimated from the last residual
            // need not describe the next one.
            let residuals: Vec<_> = static_sigma
                .iter()
                .chain(&dynamic_sigma)
                .zip(next)
                .map(|(&old, next)| next - old)
                .collect();
            let mixed: Vec<_> = static_sigma
                .iter()
                .chain(&dynamic_sigma)
                .zip(&residuals)
                .map(|(&old, &difference)| old + difference.scale(0.55))
                .collect();
            let coefficient = previous.as_ref().map_or(0.0, |(previous_residues, _)| {
                let (cross, square) = residuals.iter().zip(previous_residues).fold(
                    (0.0, 0.0),
                    |(mut cross, mut square), (&r, &p)| {
                        for (r, d) in r.0.into_iter().zip((r - p).0) {
                            cross += r.0 * d.0 + r.1 * d.1;
                            square += d.0 * d.0 + d.1 * d.1;
                        }
                        (cross, square)
                    },
                );
                (cross / square.max(f64::MIN_POSITIVE)).clamp(-4.0, 1.0)
            });
            let all = static_sigma.iter_mut().chain(&mut dynamic_sigma);
            if let Some((_, prior)) = previous {
                for ((target, &current), &old) in all.zip(&mixed).zip(&prior) {
                    *target = current + (old - current).scale(coefficient);
                }
            } else {
                for (target, &current) in all.zip(&mixed) {
                    *target = current;
                }
            }
            previous = Some((residuals, mixed));
        } else {
            for (old, next) in static_sigma.iter_mut().chain(&mut dynamic_sigma).zip(next) {
                *old = old.scale(0.45) + next.scale(0.55);
            }
        }
    }
    panic!("self-consistency did not converge at half-window {half}: residual {last_residual:.6e}");
}

fn main() {
    let mut args = std::env::args().skip(1).peekable();
    let matched_grid = args.peek().is_some_and(|arg| arg == "--matched-grid");
    let physical_grid = matched_grid || args.peek().is_some_and(|arg| arg == "--raw-grid");
    let side: usize = if physical_grid {
        args.next();
        args.next()
            .expect("side length after --matched-grid or --raw-grid")
            .parse()
            .expect("integer side length")
    } else {
        REFERENCE_SIDE
    };
    assert!((4..=16).contains(&side));
    let lattice = Lattice::new(side, matched_grid);
    // Choose the same representative of the reference spatial grid on every host.
    // It has spatial momentum (3*pi/2, 3*pi/2, 3*pi/2) and fermion index zero.
    let p = lattice.bare_h.len() - 1;
    if physical_grid {
        println!("mode,side,spacing,half_window,vacuum_shift,renormalized_mu,gap_low,pi_static,pi_q1_m1,screen_static,nonlinear_residual,ward_sigma_error,ward_pi_error");
    } else {
        println!("half_window,gap_low,pi_static,pi_q1_m1,screen_static,static_amplitude_vertex,screen_response,nonlinear_residual,ward_sigma_error,ward_pi_error");
    }
    let mut windows: Vec<_> = args
        .map(|s| s.parse::<i32>().expect("positive integer half-window"))
        .collect();
    if windows.is_empty() {
        windows = if physical_grid {
            vec![8]
        } else {
            vec![4, 8, 16, 24, 32]
        };
    }
    for half in windows {
        assert!((2..=128).contains(&half));
        let solution = equilibrium(&lattice, half, 0.0, None);
        if physical_grid {
            let spacing = lattice.spacing;
            let volume_per_site = spacing.powi(3);
            let mode = if matched_grid { "matched" } else { "raw" };
            println!(
                "{mode},{side},{spacing:.12},{half},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.4e},{:.4e},{:.4e}",
                lattice.vacuum_shift,
                lattice.renormalized_mu,
                solution.gap(p, half),
                solution.pi_static / volume_per_site,
                solution.pi_transfer / volume_per_site,
                solution.screened_static * volume_per_site,
                solution.residual,
                solution.ward_sigma_error,
                solution.ward_pi_error / volume_per_site
            );
            continue;
        }
        let h: f64 =
            std::env::var("AMPLITUDE_STEP").map_or(0.0001, |s| s.parse().expect("amplitude step"));
        assert!(h > 0.0 && h.is_finite());
        let plus = equilibrium(&lattice, half, h, Some(&solution));
        let minus = equilibrium(&lattice, half, -h, Some(&solution));
        let vertex = 1.0 + (plus.gap(p, half) - minus.gap(p, half)) / (2.0 * h);
        let response = (plus.screened_static - minus.screened_static) / (2.0 * h);
        println!(
            "{half},{:.12},{:.12},{:.12},{:.12},{vertex:.12},{response:.12},{:.4e},{:.4e},{:.4e}",
            solution.gap(p, half),
            solution.pi_static,
            solution.pi_transfer,
            solution.screened_static,
            solution.residual,
            solution.ward_sigma_error,
            solution.ward_pi_error,
        );
    }
}
