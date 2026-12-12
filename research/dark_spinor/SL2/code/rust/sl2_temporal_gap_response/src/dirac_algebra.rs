//! Real Clifford representation of i times the Euclidean Dirac generators.

use std::ops::{Add, Mul, Neg, Sub};

pub type Momentum = [f64; 4];

#[derive(Clone, Copy, Default)]
pub struct Clifford([f64; 16]);

impl Clifford {
    pub fn basis(mask: usize, value: f64) -> Self {
        let mut c = Self::default();
        c.0[mask] = value;
        c
    }
    pub fn vector(v: Momentum) -> Self {
        std::array::from_fn::<_, 4, _>(|j| Self::basis(1 << j, v[j]))
            .into_iter()
            .fold(Self::default(), Add::add)
    }
    pub fn max_norm(self) -> f64 {
        self.0.into_iter().map(f64::abs).fold(0.0, f64::max)
    }

    /// The map (i gamma_5) X (i gamma_5) is minus on even grades
    /// and plus on odd grades in the basis g_mu=i gamma_mu.
    pub fn pseudoscalar_pair(self) -> Self {
        Self(std::array::from_fn(|mask| {
            if mask.count_ones() % 2 == 0 {
                -self.0[mask]
            } else {
                self.0[mask]
            }
        }))
    }

    pub fn trace(self) -> f64 {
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
