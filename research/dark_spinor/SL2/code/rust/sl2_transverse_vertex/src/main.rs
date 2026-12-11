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

fn trace_kernel(gamma: &[Matrix; 4], p: [f64; 4], q: [f64; 4], mass: f64, c: f64) -> f64 {
    // The two probe vertices carry opposite momentum, so the Pauli term
    // has opposite signs at them. The component probed is the first spatial direction.
    let plus = propagator(gamma, std::array::from_fn(|i| p[i] + q[i]), mass);
    let minus = propagator(gamma, p, mass);
    let v_plus = vertex(gamma, 1, q, c);
    let v_minus = vertex(gamma, 1, q.map(|x| -x), c);
    let loop_matrix = product(product(plus, v_plus), product(minus, v_minus));
    let trace = (0..4).fold(ZERO, |sum, k| sum + loop_matrix[k][k]);
    assert!(trace.1.abs() < 1e-13);
    trace.0
}

fn kernel(gamma: &[Matrix; 4], energy: f64, q: [f64; 4], mass: f64, c: f64) -> f64 {
    trace_kernel(gamma, [energy, 0.0, 0.0, 0.0], q, mass, c)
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
    if std::env::args().nth(1).as_deref() == Some("--polarization") {
        polarization(&gamma);
        return;
    }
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

// Four-dimensional radial kernels after Feynman parameterization.
// The first result is the integral without the factor 1/(16*pi^2); the
// second is its derivative with respect to the squared shifted mass.
#[derive(Clone, Copy)]
enum Regulator {
    Sharp,
    Smooth,
}

impl Regulator {
    fn weight(self, cutoff: f64, d: f64) -> (f64, f64) {
        let cutoff_squared = cutoff * cutoff;
        let ratio = cutoff_squared / (cutoff_squared + d);
        let log = (cutoff_squared / d).ln_1p();
        match self {
            Self::Sharp => (log - ratio, -ratio * ratio / d),
            Self::Smooth => (log, -ratio / d),
        }
    }
}

fn midpoint01(f: impl Fn(f64) -> f64) -> f64 {
    let n = 4096;
    let h = 1.0 / f64::from(n);
    (0..n).map(|i| f((f64::from(i) + 0.5) * h)).sum::<f64>() * h
}

fn raw_form_factor(m: f64, c: f64, u: f64, cutoff: f64, profile: Regulator) -> f64 {
    let a = m * m * c * c - 2.0 * m * c;
    midpoint01(|x| {
        let b = x * (1.0 - x);
        (a - c * c * b * u) * profile.weight(cutoff, m * m + b * u).0
    }) / (4.0 * PI * PI)
}

fn subtracted_form_factor(m: f64, c: f64, u: f64, cutoff: f64, profile: Regulator) -> f64 {
    let a = m * m * c * c - 2.0 * m * c;
    let (f0, derivative0) = profile.weight(cutoff, m * m);
    // Subtract the value and first derivative in U=Q^2 at zero transfer.
    // Group terms before integration to avoid subtracting whole large integrals.
    midpoint01(|x| {
        let bu = x * (1.0 - x) * u;
        let difference = profile.weight(cutoff, m * m + bu).0 - f0;
        (a - c * c * bu) * difference - a * bu * derivative0
    }) / (4.0 * PI * PI)
}

fn continuum_form_factor(m: f64, c: f64, u: f64) -> f64 {
    let a = m * m * c * c - 2.0 * m * c;
    midpoint01(|x| {
        let bu = x * (1.0 - x) * u;
        let y = bu / (m * m);
        -(a - c * c * bu) * y.ln_1p() + a * y
    }) / (4.0 * PI * PI)
}

fn polarization(gamma: &[Matrix; 4]) {
    let m = 3.0;
    let c = 0.25;
    // Check the general-momentum scalar numerator against independent
    // matrix multiplication. The probe direction is orthogonal to Q.
    let q: [f64; 4] = [0.5, 0.0, -0.75, 0.8];
    let p: [f64; 4] = [0.12, -0.9, 0.8, -0.35];
    let dot = |a: [f64; 4], b: [f64; 4]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
    let shifted = std::array::from_fn(|i| p[i] + q[i]);
    let u = dot(q, q);
    let numerator = 4.0
        * u
        * (-2.0 * m * c
            + c * c
                * (m * m + 2.0 * p[1] * p[1] + 2.0 * dot(p, q) * dot(shifted, q) / u
                    - dot(p, shifted)));
    let expected = numerator / ((m * m + dot(p, p)) * (m * m + dot(shifted, shifted)));
    assert!(
        (trace_kernel(gamma, p, q, m, c) - trace_kernel(gamma, p, q, m, 0.0) - expected).abs()
            < 1e-13
    );

    println!(
        "DS-B87 cutoff,raw_sharp_at_4,subtracted_sharp_at_4,subtracted_smooth_at_4,continuum_at_4"
    );
    for cutoff in [4.0, 8.0, 16.0, 32.0, 64.0, 128.0] {
        let raw = raw_form_factor(m, c, 4.0, cutoff, Regulator::Sharp);
        let sharp = subtracted_form_factor(m, c, 4.0, cutoff, Regulator::Sharp);
        let smooth = subtracted_form_factor(m, c, 4.0, cutoff, Regulator::Smooth);
        let limit = continuum_form_factor(m, c, 4.0);
        let predicted_slope = (m * m * c * c - 2.0 * m * c - c * c * 4.0 / 6.0) / (4.0 * PI * PI);
        if cutoff == 128.0 {
            let previous = raw_form_factor(m, c, 4.0, cutoff / 2.0, Regulator::Sharp);
            let slope = (raw - previous) / (4.0_f64.ln());
            assert!((slope - predicted_slope).abs() < 1.0e-4);
            assert!((sharp - limit).abs() < 3.0e-6 && (smooth - limit).abs() < 3.0e-6);
        }
        println!("{cutoff:.0},{raw:.12},{sharp:.12},{smooth:.12},{limit:.12}");
    }
    println!("DS-B87 u,form_factor_c_1_8,form_factor_c_1_4");
    for u in [0.0, 0.25, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0] {
        println!(
            "{u:.2},{:.12},{:.12}",
            continuum_form_factor(m, 0.125, u),
            continuum_form_factor(m, c, u)
        );
    }
}
