// DS-B99v. Pointwise first-exchange screening checks in a real
// Clifford basis g_mu=i gamma_mu with g_mu^2=-1.
use std::ops::{Add, Mul, Neg, Sub};
type Momentum = [f64; 4];

#[derive(Clone, Copy, Default)]
struct Clifford([f64; 16]);

impl Clifford {
    fn basis(mask: usize, value: f64) -> Self {
        let mut c = Self::default();
        c.0[mask] = value;
        c
    }
    fn vector(v: Momentum) -> Self {
        std::array::from_fn::<_, 4, _>(|j| Self::basis(1 << j, v[j]))
            .into_iter()
            .fold(Self::default(), Add::add)
    }
    fn trace(self) -> f64 {
        4.0 * self.0[0]
    }
}
impl Add for Clifford {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] + rhs.0[i]))
    }
}
impl Sub for Clifford {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        self + (-rhs)
    }
}
impl Neg for Clifford {
    type Output = Self;
    fn neg(self) -> Self {
        self * -1.0
    }
}
impl Mul<f64> for Clifford {
    type Output = Self;
    fn mul(self, rhs: f64) -> Self {
        Self(self.0.map(|v| v * rhs))
    }
}
impl Mul for Clifford {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        let mut out = Self::default();
        for (a, &x) in self.0.iter().enumerate() {
            if x == 0.0 {
                continue;
            }
            for (b, &y) in rhs.0.iter().enumerate() {
                if y == 0.0 {
                    continue;
                }
                // Count permutations to restore increasing generator order
                // and add a minus sign for each generator squared.
                let swaps = (0..4)
                    .filter(|&j| a & (1 << j) != 0)
                    .map(|j| (b & ((1_usize << j) - 1)).count_ones())
                    .sum::<u32>();
                let parity = (swaps + (a & b).count_ones()) % 2;
                out.0[a ^ b] += if parity == 0 { x * y } else { -x * y };
            }
        }
        out
    }
}

const M: f64 = 0.5;
type Jet = [Clifford; 3];

fn combine(p: Momentum, q: Momentum, c: f64) -> Momentum {
    std::array::from_fn(|j| p[j] + c * q[j])
}
fn line(p: Momentum) -> Clifford {
    let d = p.iter().map(|x| x * x).sum::<f64>() + M * M;
    (Clifford::basis(0, M) - Clifford::vector(p)) * (1.0 / d)
}
fn jet(p: Momentum, q: Momentum) -> Jet {
    let s = line(p);
    let d = -s * Clifford::vector(q) * s;
    [s, d, -d * Clifford::vector(q) * s]
}
fn product(a: Jet, b: Jet) -> Jet {
    std::array::from_fn(|j| {
        (0..=j)
            .map(|i| a[i] * b[j - i])
            .fold(Clifford::default(), Add::add)
    })
}
fn current_pair(p: Momentum, q: Momentum, vertex: Clifford, reverse: bool) -> Jet {
    let q = q.map(|x| x * if reverse { -0.5 } else { 0.5 });
    product(jet(p, q).map(|v| v * vertex), jet(p, q.map(|v| -v)))
}
fn project(k: Momentum, b: Clifford) -> Clifford {
    let slash = Clifford::vector(k);
    let k2 = k.iter().map(|x| x * x).sum::<f64>();
    let mut out = Clifford::default();
    for j in 0..4 {
        let g = Clifford::basis(1 << j, 1.0);
        out = out + g * b * g;
    }
    out - slash * b * slash * (1.0 / k2)
}

// Evaluate the vertex graph after Taylor subtraction in the external
// transfer. Both overlapping proper vertex subgraphs can be removed
// singly. They cannot occur jointly in the same forest.
fn vertex_remainder(l: Momentum, k: Momentum, q: Momentum, both: bool) -> f64 {
    let p = combine(l, k, 1.0);
    let v = Clifford::basis(1, 1.0);
    let u0 = line(k) * v * line(k);
    let w0 = line(k.map(|x| -x)) * v * line(k.map(|x| -x));
    let taylor = || {
        let w = current_pair(l, q, v, false);
        let u = current_pair(p, q, v, true);
        let mut res = product(w.map(|x| project(k, x)), u);
        let sub1 = project(k, w0);
        for j in 0..3 {
            res[j] = res[j] - sub1 * u[j];
            if both {
                res[j] = res[j] - project(k, w[j]) * u0;
            }
        }
        res
    };
    let w = line(combine(l, q, 0.5)) * v * line(combine(l, q, -0.5));
    let u = line(combine(p, q, -0.5)) * v * line(combine(p, q, 0.5));
    let raw = project(k, w - w0) * u;
    let actual = if both { raw - project(k, w) * u0 } else { raw };
    actual.trace() - taylor().iter().map(|a| a.trace()).sum::<f64>()
}

fn main() {
    let l = [0.3, -0.2, 0.1, 0.15];
    let q = [0.8, 0.4, 0.1, -0.3];
    let kh = [0.5, -0.2, 0.4, 0.3];
    // Pointwise current contraction of the dressed vertex numerator
    // agrees with the difference of the two self-energy numerators.
    let a = line(combine(l, q, 0.5));
    let b = line(combine(l, q, -0.5));
    let delta = project(kh, a * Clifford::vector(q) * b) - project(kh, b - a);
    let defect = delta.0.iter().map(|x| x.abs()).fold(0.0, f64::max);
    assert!(defect < 1e-13);
    println!("ward_clifford_residual={defect:.3e}");
    // Verify the combined line and vertex contraction at one loop
    // momentum before the outer momentum subtraction.
    let z = line(kh.map(|x| -x));
    let p = combine(l, kh, 1.0);
    let pp = combine(p, q, 0.5);
    let pm = combine(p, q, -0.5);
    let sp = line(pp);
    let sm = line(pm);
    let self_energy = |j| {
        -project(
            kh,
            line(combine(j, kh, -1.0)) - z + z * Clifford::vector(j) * z,
        )
    };
    let up = -sp * self_energy(pp) * sp;
    let um = -sm * self_energy(pm) * sm;
    let probe = Clifford::vector(q);
    let vertex = project(kh, a * probe * b - z * probe * z);
    let contracted = up * probe * sm + sp * probe * um + sp * vertex * sm;
    let sum_error = (contracted - um + up)
        .0
        .into_iter()
        .map(f64::abs)
        .fold(0.0, f64::max);
    assert!(sum_error < 1e-13);
    println!("prepared_ward_residual={sum_error:.3e}");

    // State the actual limiting coefficient in the hard exchange
    // sector of the once-subtracted graph. The gauge scalar is omitted.
    let v = Clifford::basis(1, 1.0);
    let f = -Clifford::vector(kh) * (1.0 / kh.iter().map(|x| x * x).sum::<f64>());
    let mut rem = a * v * b;
    for term in current_pair(l, q, v, false) {
        rem = rem - term;
    }
    let coefficient = (project(kh, rem) * f * v * f).trace();
    println!("one_subtraction_limit={coefficient:.12}");
    println!("r,one_subtraction,two_subtractions");
    for r in [4.0_f64, 8.0, 16.0, 32.0, 64.0, 128.0, 256.0, 512.0] {
        let k = kh.map(|x| r * x);
        println!(
            "{r:.0},{:.12},{:.12}",
            r * r * vertex_remainder(l, k, q, false),
            r * r * vertex_remainder(l, k, q, true)
        );
    }
}
