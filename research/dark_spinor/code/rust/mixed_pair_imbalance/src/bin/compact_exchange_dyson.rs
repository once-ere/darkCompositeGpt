//! Finite-temperature compact temporal-exchange benchmark.
//! The polarization and source vertex use the same gauge-covariant map.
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

struct Grid {
    n: usize,
    nt: usize,
    minus: Vec<usize>,
    neg: Vec<usize>,
    omega: Vec<f64>,
    xi: Vec<f64>,
    massive: Vec<f64>,
    inverse_bare: Vec<f64>,
    weight: f64,
}
impl Grid {
    fn new(l: usize, nt: usize, neutral_coulomb: bool) -> Self {
        assert_eq!(nt % 2, 0);
        let n = l * l * l * nt;
        let encode = |[x, y, z, t]: [usize; 4]| ((x * l + y) * l + z) * nt + t;
        let decode = |i: usize| [i / (nt * l * l), (i / (nt * l)) % l, (i / nt) % l, i % nt];
        let dims = [l, l, l, nt];
        let mut grid = Self {
            n,
            nt,
            minus: vec![0; n * n],
            neg: vec![0; n],
            omega: vec![0.0; n],
            xi: vec![0.0; n],
            massive: vec![0.0; n],
            inverse_bare: vec![0.0; n],
            weight: TEMPERATURE / (l * l * l) as f64,
        };
        for i in 0..n {
            let p = decode(i);
            let k = p[..3].iter().map(|&x| 2.0 * PI * x as f64 / l as f64);
            let q2 = k
                .clone()
                .map(|x| 4.0 * (x / 2.0).sin().powi(2))
                .sum::<f64>();
            grid.xi[i] = -k.map(f64::cos).sum::<f64>() / 3.0 - CHEMICAL_OFFSET;
            grid.omega[i] = ((2 * p[3] + 1) as f64 - nt as f64) * PI * TEMPERATURE;
            grid.massive[i] = MASSIVE / (1.0 + q2);
            grid.inverse_bare[i] = if neutral_coulomb {
                if q2 == 0.0 {
                    f64::INFINITY
                } else {
                    q2 / ABELIAN
                }
            } else {
                (0.50_f64.powi(2) + q2) / ABELIAN
            };
            for j in 0..n {
                let q = decode(j);
                grid.minus[i * n + j] =
                    encode(std::array::from_fn(|a| (p[a] + dims[a] - q[a]) % dims[a]));
            }
            grid.neg[i] = grid.minus[i];
        }
        grid
    }
    fn sub(&self, p: usize, q: usize) -> usize {
        self.minus[p * self.n + q]
    }
    fn add(&self, p: usize, q: usize) -> usize {
        self.sub(p, self.neg[q])
    }
    fn bare(&self, p: usize) -> M {
        M::diag(C(-self.xi[p], self.omega[p]), C(self.xi[p], self.omega[p]))
    }
    fn bubble(&self, g: &[M]) -> Vec<C> {
        (0..self.n)
            .map(|q| {
                let mut sum = C::default();
                for p in 0..self.n {
                    sum = sum + g[self.add(p, q)].trace_product(g[p]);
                }
                sum.scale(-self.weight)
            })
            .collect()
    }
    fn fock(&self, g: &[M], d: &[C]) -> Vec<M> {
        (0..self.n)
            .map(|p| {
                let mut sum = M::default();
                for q in 0..self.n {
                    sum = sum + g[self.sub(p, q)].cmul(C(self.massive[q], 0.0) + d[q]);
                }
                sum.scale(-self.weight)
            })
            .collect()
    }
    // Restore the full free Matsubara contribution, after subtracting the
    // finite-grid free bubble. The remaining interacting difference still
    // has a finite frequency cutoff.
    fn reference_correction(&self) -> Vec<C> {
        let bare: Vec<_> = (0..self.n).map(|p| self.bare(p).inv()).collect();
        let finite = self.bubble(&bare);
        (0..self.n)
            .map(|q| {
                let n = (q % self.nt).min(self.nt - q % self.nt);
                let freq = 2.0 * PI * TEMPERATURE * n as f64;
                let thermal = |e: f64| 1.0 / (1.0 + (e / TEMPERATURE).exp());
                let mut sum = 0.0;
                for p in (0..self.n).step_by(self.nt) {
                    let xp = self.xi[self.add(p, q)];
                    let x = self.xi[p];
                    for sign in [-1.0, 1.0] {
                        let (a, b) = (sign * x, sign * xp);
                        let delta = b - a;
                        let fa = thermal(a);
                        let piece = if n == 0 && delta.abs() < 1e-12 {
                            fa * (1.0 - fa) / TEMPERATURE
                        } else {
                            (fa - thermal(b)) * delta / (delta * delta + freq * freq)
                        };
                        sum += piece;
                    }
                }
                C(sum / (self.n / self.nt) as f64, 0.0) - finite[q]
            })
            .collect()
    }

    fn screened(&self, pi: &[C]) -> Vec<C> {
        pi.iter()
            .enumerate()
            .map(|(i, &p)| {
                if self.inverse_bare[i].is_infinite() {
                    C::default()
                } else {
                    C(1.0, 0.0).over(C(self.inverse_bare[i], 0.0) + p)
                }
            })
            .collect()
    }
    fn equilibrium(&self) -> (Vec<M>, Vec<C>, Vec<C>, f64) {
        let mut sigma = vec![M([C::default(), C(0.22, 0.0), C(0.22, 0.0), C::default()]); self.n];
        let correction = self.reference_correction();
        for _ in 0..700 {
            let g: Vec<_> = (0..self.n)
                .map(|p| (self.bare(p) - sigma[p]).inv())
                .collect();
            let bubble = self.bubble(&g);
            let pi: Vec<_> = bubble
                .iter()
                .zip(&correction)
                .map(|(&a, &b)| a + b)
                .collect();
            let d = self.screened(&pi);
            let next = self.fock(&g, &d);
            let residual = next
                .iter()
                .zip(&sigma)
                .map(|(&a, &b)| (a - b).norm())
                .fold(0.0, f64::max);
            if residual < 3e-11 {
                return (g, d, pi, residual);
            }
            for (value, new) in sigma.iter_mut().zip(next) {
                *value = value.scale(0.62) + new.scale(0.38);
            }
        }
        panic!("paired fixed point did not converge");
    }

    fn induced(
        &self,
        g: &[M],
        d: &[C],
        x: &[M],
        probe: usize,
        update_screen: bool,
    ) -> (Vec<M>, Vec<C>) {
        let dp: Vec<_> = (0..self.n)
            .map(|q| {
                let mut acc = C::default();
                for p in 0..self.n {
                    let pq = self.add(p, q);
                    acc = acc
                        + x[pq].trace_product(g[p])
                        + g[self.add(pq, probe)].trace_product(x[p]);
                }
                acc.scale(-self.weight)
            })
            .collect();
        let dd: Vec<_> = (0..self.n)
            .map(|q| {
                if update_screen {
                    (d[self.add(q, probe)] * dp[q] * d[q]).scale(-1.0)
                } else {
                    C::default()
                }
            })
            .collect();
        let ds: Vec<_> = (0..self.n)
            .map(|p| {
                let mut acc = M::default();
                for q in 0..self.n {
                    let k = self.sub(p, q);
                    acc = acc + x[k].cmul(C(self.massive[q], 0.0) + d[q]) + g[k].cmul(dd[q]);
                }
                acc.scale(-self.weight)
            })
            .collect();
        (ds, dp)
    }

    fn vertex(
        &self,
        g: &[M],
        d: &[C],
        source: &[M],
        probe: usize,
        update_screen: bool,
    ) -> (Vec<M>, Vec<C>, f64) {
        let mut x = vec![M::default(); self.n];
        for _ in 0..340 {
            let (ds, dp) = self.induced(g, d, &x, probe, update_screen);
            let next: Vec<_> = (0..self.n)
                .map(|p| g[self.add(p, probe)] * (ds[p] - source[p]) * g[p])
                .collect();
            let residual = next
                .iter()
                .zip(&x)
                .map(|(&a, &b)| (a - b).norm())
                .fold(0.0, f64::max);
            if residual < 3e-10 {
                return (ds, dp, residual);
            }
            for (value, new) in x.iter_mut().zip(next) {
                *value = value.scale(0.50) + new.scale(0.50);
            }
        }
        panic!("induced response did not converge");
    }
}

fn main() {
    let mode = std::env::args().nth(1);
    if mode.as_deref() == Some("--higher-cutoff") {
        for nt in [20, 24, 32] {
            let grid = Grid::new(4, nt, false);
            let (green, _, pi, residual) = grid.equilibrium();
            let selected = (0..grid.n)
                .min_by(|&i, &j| {
                    (grid.omega[i].abs() + grid.xi[i].abs())
                        .total_cmp(&(grid.omega[j].abs() + grid.xi[j].abs()))
                })
                .unwrap();
            let gap = (grid.bare(selected) - green[selected].inv()).0[1].0;
            println!(
                "DS-B61 matsubara={nt} gap_low={gap:.12} residual={residual:.6e} pi_static={:.12}",
                pi[0].0
            );
        }
        return;
    }

    let nt = if mode.as_deref() == Some("--fine") {
        16
    } else {
        12
    };
    let l = 4;
    let neutral_coulomb = mode.as_deref() == Some("--neutral-coulomb");
    let grid = Grid::new(l, nt, neutral_coulomb);
    let (g, d, pi, res) = grid.equilibrium();
    if neutral_coulomb {
        assert!(d[..nt].iter().all(|x| x.norm() == 0.0));
    }

    if mode.as_deref() == Some("--state") {
        println!("i,d_re,d_im,p_re,p_im,g00_re,g00_im,g01_re,g01_im,g10_re,g10_im,g11_re,g11_im");
        for i in 0..grid.n {
            print!(
                "{i},{:.16e},{:.16e},{:.16e},{:.16e}",
                d[i].0, d[i].1, pi[i].0, pi[i].1
            );
            for entry in g[i].0 {
                print!(",{:.16e},{:.16e}", entry.0, entry.1);
            }
            println!();
        }
        return;
    }

    let mut nearby: Vec<_> = (0..grid.n).collect();
    nearby.sort_by(|&i, &j| {
        (grid.omega[i].abs() + grid.xi[i].abs())
            .total_cmp(&(grid.omega[j].abs() + grid.xi[j].abs()))
    });
    let p = nearby[0];
    let phi = (grid.bare(p) - g[p].inv()).0[1];
    assert!(pi[1].0.abs() < 0.12);
    if mode.as_deref() == Some("--curve") {
        println!("omega,gap,d_ratio");
        let spatial_idx = p / nt * nt;
        for i in nt / 2..nt {
            let f = (grid.bare(spatial_idx + i) - g[spatial_idx + i].inv()).0[1].0;
            println!(
                "{:.8},{:.12},{:.12}",
                grid.omega[spatial_idx + i],
                f,
                d[i - nt / 2].0 * grid.inverse_bare[0]
            );
        }
        return;
    }
    println!("DS-B58 lattice={l} cubed matsubara={nt} gap_low={:.12} residual={res:.6e} pi_static={:.12} pi_next_frequency={:.12}",phi.0,pi[0].0,pi[1].0);
    assert!(phi.0 > 0.01);
    let probe = (l * l) * nt + 1;
    let base: Vec<_> = (0..grid.n)
        .map(|p| grid.bare(grid.add(p, probe)) - grid.bare(p))
        .collect();
    let temporal: Vec<_> = (0..grid.n)
        .map(|p| M::i().cmul(C(0.0, grid.omega[grid.add(p, probe)] - grid.omega[p])))
        .collect();
    let spatial: Vec<_> = (0..grid.n).map(|p| base[p] - temporal[p]).collect();
    let (v_t, p_t, r_t) = grid.vertex(&g, &d, &temporal, probe, true);
    let (v_l, p_l, r_l) = grid.vertex(&g, &d, &spatial, probe, true);
    let ward = (0..grid.n)
        .map(|p| {
            let full = base[p] - v_t[p] - v_l[p];
            (full - (g[grid.add(p, probe)].inv() - g[p].inv())).norm()
        })
        .fold(0.0, f64::max);
    let pol_ward = p_t
        .iter()
        .zip(&p_l)
        .map(|(&a, &b)| (a + b).norm())
        .fold(0.0, f64::max);
    assert!(ward < 2e-8 && pol_ward < 2e-8);
    let source = vec![M([C::default(), C(1.0, 0.0), C(1.0, 0.0), C::default()]); grid.n];
    let (dv, dp, r) = grid.vertex(&g, &d, &source, probe, true);
    let (frozen, _, _) = grid.vertex(&g, &d, &source, probe, false);
    let screening_vertex = dv
        .iter()
        .zip(&frozen)
        .map(|(&a, &b)| (a - b).norm())
        .fold(0.0, f64::max);
    assert!(screening_vertex > 1e-5);

    let dressed = (0..grid.n).map(|p| dv[p].norm()).fold(0.0, f64::max);
    let induced = dp.iter().map(|z| z.norm()).fold(0.0, f64::max);
    println!("DS-B59 finite_transfer_vertex_ward={ward:.6e} polarization_pure_gauge={pol_ward:.6e} linear_residual={:.6e}",r.max(r_t).max(r_l));
    println!("DS-B60 pair_source_induced_vertex_max={dressed:.12} pair_source_induced_polarization_max={induced:.12} frozen_screen_vertex_difference={screening_vertex:.12}");
    if neutral_coulomb {
        println!("DS-B62 massless_nonzero_mode_gap={:.12} nonzero_spatial_screen={:.12} projected_uniform_screen={:.12}",phi.0,d[l*l*nt].0,d[0].0);
    }
}
