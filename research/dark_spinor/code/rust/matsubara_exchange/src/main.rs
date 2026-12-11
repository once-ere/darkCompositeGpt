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

const L: usize = 4;
const MOMENTA: usize = L * L * L;

struct Lattice {
    subtract: [[usize; MOMENTA]; MOMENTA],
    add: [[usize; MOMENTA]; MOMENTA],
    bare_h: [M; MOMENTA],
    instantaneous: [f64; MOMENTA],
    d0: [f64; MOMENTA],
}

impl Lattice {
    fn new() -> Self {
        let decode = |i: usize| [i / (L * L), i / L % L, i % L];
        let shifted = |p, q, sign: isize| {
            decode(p).into_iter().zip(decode(q)).fold(0, |i, (a, b)| {
                i * L + (a as isize + sign * b as isize).rem_euclid(L as isize) as usize
            })
        };
        let points = |i| decode(i).map(|j| 2.0 * PI * j as f64 / L as f64);
        let q2 = |i| {
            points(i)
                .map(|x| 4.0 * (x / 2.0).sin().powi(2))
                .iter()
                .sum::<f64>()
        };
        let d0 = std::array::from_fn(|i| ABELIAN / (0.25 + q2(i)));
        Self {
            subtract: std::array::from_fn(|p| std::array::from_fn(|q| shifted(p, q, -1))),
            add: std::array::from_fn(|p| std::array::from_fn(|q| shifted(p, q, 1))),
            bare_h: std::array::from_fn(|i| {
                let xi = -points(i).map(f64::cos).iter().sum::<f64>() / 3.0 - CHEMICAL_OFFSET;
                M::diag(C(xi, 0.0), C(-xi, 0.0))
            }),
            instantaneous: std::array::from_fn(|i| MASSIVE / (1.0 + q2(i)) + d0[i]),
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
    let mut static_sigma = warm.map_or_else(
        || vec![anomalous(0.23); MOMENTA],
        |s| s.static_sigma.clone(),
    );
    let mut dynamic_sigma = warm.map_or_else(
        || vec![M::default(); MOMENTA * half as usize],
        |s| s.dynamic_sigma.clone(),
    );
    let stride = (4 * half) as usize;
    let ext = |p: usize, n: i32| p * stride + (n + 2 * half) as usize;
    let pos = |p: usize, n: i32| p * half as usize + n as usize;
    let transfer = |q: usize, m: i32| q * (half as usize + 1) + m.unsigned_abs() as usize;
    let weight = TEMPERATURE / MOMENTA as f64;
    let mut reference = vec![M::default(); MOMENTA * stride];
    let mut green = reference.clone();
    let mut dynamic_d = vec![0.0; MOMENTA * (half as usize + 1)];
    let mut polarization = dynamic_d.clone();
    for _ in 0..320 {
        let h: Vec<_> = lattice
            .bare_h
            .iter()
            .zip(&static_sigma)
            .map(|(&bare, &sigma)| Reference::new(bare + sigma + anomalous(source)))
            .collect();
        for p in 0..MOMENTA {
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
        let density: Vec<_> = (0..MOMENTA)
            .map(|p| {
                let mut density = h[p].sum();
                for n in -half..half {
                    let i = ext(p, n);
                    density = density + (green[i] - reference[i]).scale(TEMPERATURE);
                }
                density
            })
            .collect();
        let mut new_static = vec![M::default(); MOMENTA];
        for (p, value) in new_static.iter_mut().enumerate() {
            for q in 0..MOMENTA {
                *value = *value
                    + density[lattice.subtract[p][q]]
                        .scale(-lattice.instantaneous[q] / MOMENTA as f64);
            }
        }

        for q in 0..MOMENTA {
            for m in 0..=half {
                let mut pi = 0.0;
                let mut imaginary_pi = 0.0;
                for p in 0..MOMENTA {
                    let pq = lattice.add[p][q];
                    pi += h[p].bubble(&h[pq], m) / MOMENTA as f64;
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
        for p in 0..MOMENTA {
            for n in 0..half {
                let mut sigma = M::default();
                for q in 0..MOMENTA {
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
        if residual < 1e-13 {
            let charge = M::diag(C(1.0, 0.0), C(-1.0, 0.0));
            let gauge = |left: M, right: M| (charge * left - right * charge).cmul(C(0.0, 1.0));
            // External transfer is one boson quantum with zero spatial momentum.
            // The reference bubble is evaluated on its infinite frequency domain.
            let mut ward_pi_error: f64 = 0.0;
            for q in 0..MOMENTA {
                for m in 0..half {
                    let mut ward_pi = C::default();
                    for p in 0..MOMENTA {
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
            for p in 0..MOMENTA {
                for n in 0..half - 1 {
                    let mut ds = M::default();
                    for q in 0..MOMENTA {
                        let pq = lattice.subtract[p][q];
                        ds = ds
                            + gauge(density[pq], density[pq])
                                .scale(-lattice.instantaneous[q] / MOMENTA as f64);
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
        for (old, next) in static_sigma
            .iter_mut()
            .chain(&mut dynamic_sigma)
            .zip(new_static.into_iter().chain(new_dynamic))
        {
            *old = old.scale(0.45) + next.scale(0.55);
        }
    }
    panic!("self-consistency did not converge at half-window {half}");
}

fn main() {
    let lattice = Lattice::new();
    // Choose the same representative of the near-Fermi-level modes on every host.
    // It has spatial momentum (3*pi/2, 3*pi/2, 3*pi/2) and fermion index zero.
    let p = MOMENTA - 1;
    println!("half_window,gap_low,pi_static,pi_q1_m1,screen_static,static_amplitude_vertex,screen_response,nonlinear_residual,ward_sigma_error,ward_pi_error");
    let mut windows: Vec<_> = std::env::args()
        .skip(1)
        .map(|s| s.parse::<i32>().expect("positive integer half-window"))
        .collect();
    if windows.is_empty() {
        windows = vec![4, 8, 16, 24, 32];
    }
    for half in windows {
        assert!((2..=128).contains(&half));
        let solution = equilibrium(&lattice, half, 0.0, None);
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
