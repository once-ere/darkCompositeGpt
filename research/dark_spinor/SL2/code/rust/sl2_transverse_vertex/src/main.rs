// DS-B86. Euclidean Dirac matrices give a transverse Pauli vertex which
// keeps the Ward contraction fixed and changes the transverse loop kernel.
use std::f64::consts::PI;
use std::ops::{Add, Mul};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Complex(f64, f64);

impl Add for Complex {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl Mul for Complex {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self(
            self.0 * rhs.0 - self.1 * rhs.1,
            self.0 * rhs.1 + self.1 * rhs.0,
        )
    }
}

type Matrix = [[Complex; 4]; 4];
const ZERO: Complex = Complex(0.0, 0.0);
const ONE: Complex = Complex(1.0, 0.0);
const I: Complex = Complex(0.0, 1.0);

fn scale(a: Matrix, c: Complex) -> Matrix {
    a.map(|row| row.map(|entry| c * entry))
}

fn add(a: Matrix, b: Matrix) -> Matrix {
    std::array::from_fn(|row| std::array::from_fn(|col| a[row][col] + b[row][col]))
}

fn product(a: Matrix, b: Matrix) -> Matrix {
    std::array::from_fn(|row| {
        std::array::from_fn(|col| (0..4).fold(ZERO, |s, k| s + a[row][k] * b[k][col]))
    })
}

fn identity() -> Matrix {
    std::array::from_fn(|row| std::array::from_fn(|col| if row == col { ONE } else { ZERO }))
}

// The Euclidean matrices are Hermitian. The time matrix has identity
// off-diagonal blocks and spatial matrices have blocks i*sigma and -i*sigma.
fn gamma() -> [Matrix; 4] {
    let minus_i = Complex(0.0, -1.0);
    let minus_one = Complex(-1.0, 0.0);
    let pauli = [
        [[ZERO, ONE], [ONE, ZERO]],
        [[ZERO, minus_i], [I, ZERO]],
        [[ONE, ZERO], [ZERO, minus_one]],
    ];
    std::array::from_fn(|mu| {
        std::array::from_fn(|row| {
            std::array::from_fn(|col| {
                if (row < 2) == (col < 2) {
                    ZERO
                } else if mu == 0 {
                    if row % 2 == col % 2 {
                        ONE
                    } else {
                        ZERO
                    }
                } else {
                    let sign = if row < 2 { I } else { minus_i };
                    sign * pauli[mu - 1][row % 2][col % 2]
                }
            })
        })
    })
}

fn slash(gamma: &[Matrix; 4], p: [f64; 4]) -> Matrix {
    gamma.iter().zip(p).fold([[ZERO; 4]; 4], |sum, (&g, p_mu)| {
        add(sum, scale(g, Complex(p_mu, 0.0)))
    })
}

fn vertex(gamma: &[Matrix; 4], mu: usize, q: [f64; 4], c: f64) -> Matrix {
    let x = slash(gamma, q);
    let g = gamma[mu];
    add(
        scale(g, I),
        scale(
            add(product(g, x), scale(product(x, g), Complex(-1.0, 0.0))),
            Complex(c / 2.0, 0.0),
        ),
    )
}

fn propagator(gamma: &[Matrix; 4], p: [f64; 4], mass: f64) -> Matrix {
    let denominator = mass * mass + p.iter().map(|x| x * x).sum::<f64>();
    scale(
        add(
            scale(identity(), Complex(mass, 0.0)),
            scale(slash(gamma, p), Complex(0.0, -1.0)),
        ),
        Complex(denominator.recip(), 0.0),
    )
}

fn kernel(gamma: &[Matrix; 4], energy: f64, q: [f64; 4], mass: f64, c: f64) -> f64 {
    // Fix the spatial loop momentum to zero. The two probe vertices carry
    // opposite momentum, so the Pauli term has opposite signs at them.
    let plus = propagator(gamma, [energy + q[0], 0.0, 0.0, q[3]], mass);
    let minus = propagator(gamma, [energy, 0.0, 0.0, 0.0], mass);
    let v_plus = vertex(gamma, 1, q, c);
    let v_minus = vertex(gamma, 1, q.map(|x| -x), c);
    let loop_matrix = product(product(plus, v_plus), product(minus, v_minus));
    let trace = (0..4).fold(ZERO, |sum, k| sum + loop_matrix[k][k]);
    assert!(trace.1.abs() < 1e-13);
    trace.0
}

fn frequency_integral(gamma: &[Matrix; 4], q: [f64; 4], mass: f64, c: f64) -> f64 {
    // Map the entire real Euclidean frequency line to -pi/2 < t < pi/2.
    // The factor sec(t)^2 accounts for ds/dt and the loop convention is ds/(2*pi).
    let panels = 4096;
    let step = PI / f64::from(panels);
    (0..panels)
        .map(|i| {
            let t = (f64::from(i) + 0.5) * step - PI / 2.0;
            (kernel(gamma, t.tan(), q, mass, c) - kernel(gamma, t.tan(), q, mass, 0.0))
                / t.cos().powi(2)
        })
        .sum::<f64>()
        * step
        / (2.0 * PI)
}

fn main() {
    let gamma = gamma();
    for i in 0..4 {
        for j in 0..4 {
            let expected = if i == j {
                scale(identity(), Complex(2.0, 0.0))
            } else {
                [[ZERO; 4]; 4]
            };
            assert_eq!(
                add(product(gamma[i], gamma[j]), product(gamma[j], gamma[i])),
                expected
            );
        }
    }
    // Contraction of the Pauli part is the commutator of Q-slash with itself.
    // Verify it at general four-momentum as well as the loop kinematics.
    let q = [0.5, 0.25, -0.75, 1.5];
    let c = 0.25;
    let contracted = (0..4).fold([[ZERO; 4]; 4], |sum, mu| {
        add(sum, scale(vertex(&gamma, mu, q, c), Complex(q[mu], 0.0)))
    });
    assert_eq!(contracted, scale(slash(&gamma, q), I));
    // Parity reverses spatial momentum and spatial vector components.
    // Check the two signs together by conjugating with the time matrix.
    let sign = [1.0, -1.0, -1.0, -1.0];
    let reflected = std::array::from_fn(|i| sign[i] * q[i]);
    for (mu, &sigma) in sign.iter().enumerate() {
        assert_eq!(
            product(product(gamma[0], vertex(&gamma, mu, q, c)), gamma[0]),
            scale(vertex(&gamma, mu, reflected, c), Complex(sigma, 0.0))
        );
    }
    println!("DS-B86 Clifford, Ward, and parity checks exact");
    println!("nu,c,pointwise_difference,frequency_integrated_difference");
    let mass = 3.0;
    for nu in [0.0, 0.25, 0.5, 1.0, 2.0] {
        let q = [nu, 0.0, 0.0, 0.8];
        let s = nu * nu + q[3] * q[3];
        for c in [0.125, 0.25] {
            let difference = kernel(&gamma, 0.0, q, mass, c) - kernel(&gamma, 0.0, q, mass, 0.0);
            let expected = 4.0 * (mass * c * c - 2.0 * c) * s / (mass * (mass * mass + s));
            assert!((difference - expected).abs() < 1e-13);
            let integral = frequency_integral(&gamma, q, mass, c);
            println!("{nu:.2},{c:.3},{difference:.12},{integral:.12}");
        }
    }
}
