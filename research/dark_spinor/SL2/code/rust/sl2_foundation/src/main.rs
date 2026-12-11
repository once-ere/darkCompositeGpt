// DS-G97b, DS-G97c, DS-G97d. From-scratch SL2 representation and Haar tests.
#[derive(Clone, Copy)]
struct Complex {
    real: f64,
    imag: f64,
}

impl Complex {
    fn new(real: f64, imag: f64) -> Self {
        Self { real, imag }
    }

    fn conjugate(self) -> Self {
        Self::new(self.real, -self.imag)
    }

    fn add(self, rhs: Self) -> Self {
        Self::new(self.real + rhs.real, self.imag + rhs.imag)
    }

    fn multiply(self, rhs: Self) -> Self {
        Self::new(
            self.real * rhs.real - self.imag * rhs.imag,
            self.real * rhs.imag + self.imag * rhs.real,
        )
    }
}

type Matrix = [[Complex; 2]; 2];

fn multiply(a: Matrix, b: Matrix) -> Matrix {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| a[i][0].multiply(b[0][j]).add(a[i][1].multiply(b[1][j])))
    })
}

fn dagger(a: Matrix) -> Matrix {
    std::array::from_fn(|i| std::array::from_fn(|j| a[j][i].conjugate()))
}

// Represent the real four-vector x by x^0 I plus the spatial coefficients
// times the Pauli matrices. The determinant is the Lorentz norm in signature
// (+---).
fn hermitian(x: [f64; 4]) -> Matrix {
    [
        [Complex::new(x[0] + x[3], 0.0), Complex::new(x[1], -x[2])],
        [Complex::new(x[1], x[2]), Complex::new(x[0] - x[3], 0.0)],
    ]
}

// Invert the Pauli-basis expansion. The real and imaginary parts of the off-
// diagonal entry encode the first and second spatial components.
fn lorentz_vector(v: Matrix) -> [f64; 4] {
    [
        (v[0][0].real + v[1][1].real) / 2.0,
        v[0][1].real,
        -v[0][1].imag,
        (v[0][0].real - v[1][1].real) / 2.0,
    ]
}

fn minkowski(x: [f64; 4], y: [f64; 4]) -> f64 {
    x[0] * y[0] - x[1] * y[1] - x[2] * y[2] - x[3] * y[3]
}

// Compose a determinant-one boost and spatial rotation. Applying the
// resulting Hermitian congruence to each basis vector gives the columns of
// the vector representation.
fn check_spin_lift() {
    let cosh = Complex::new(5.0 / 4.0, 0.0);
    let sinh = Complex::new(3.0 / 4.0, 0.0);
    let boost = [[cosh, sinh], [sinh, cosh]];
    let phase = Complex::new(3.0 / 5.0, 4.0 / 5.0);
    let zero = Complex::new(0.0, 0.0);
    let rotation = [[phase, zero], [zero, phase.conjugate()]];
    let lift = multiply(boost, rotation);
    let basis: [[f64; 4]; 4] = std::array::from_fn(|i| {
        let mut vector = [0.0; 4];
        vector[i] = 1.0;
        vector
    });
    let transformed =
        basis.map(|x| lorentz_vector(multiply(multiply(lift, hermitian(x)), dagger(lift))));
    let mut max_residual: f64 = 0.0;
    for i in 0..4 {
        for j in 0..4 {
            max_residual = max_residual.max(
                (minkowski(transformed[i], transformed[j]) - minkowski(basis[i], basis[j])).abs(),
            );
        }
    }
    assert!(max_residual < 1e-12);
    assert!(transformed[0][0] > 0.0);
    println!(
        "DS-G97b Lorentz_residual={max_residual:.3e} time={:.8}",
        transformed[0][0]
    );
}

fn compact_and_pairing() {
    let coupling = 0.4_f64;
    let vev = 2.0_f64;
    let vacuum = [0.0, 0.0, vev];
    let basis = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    // The Hessian in gauge amplitudes is the Gram matrix of e_a × vacuum.
    let cross = |a: [f64; 3]| -> [f64; 3] {
        std::array::from_fn(|i| {
            a[(i + 1) % 3] * vacuum[(i + 2) % 3] - a[(i + 2) % 3] * vacuum[(i + 1) % 3]
        })
    };
    let shifts = basis.map(cross);
    let mass: [[f64; 3]; 3] = std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            coupling.powi(2) * (0..3).map(|a| shifts[i][a] * shifts[j][a]).sum::<f64>()
        })
    });
    assert!((mass[0][0] - 0.64).abs() < 1e-12 && mass[0][0] == mass[1][1] && mass[2][2] == 0.0);
    // For J=0, the Clebsch-Gordan triangle forces orbital L=spin S.
    // In particular S=0 gives L=0 and parity equal to the intrinsic product.
    // For each allowed orbital and spin assignment, retain the parity sign
    // from the orbital wave and the intrinsic species parities.
    let states: Vec<_> = (0..=1)
        .flat_map(|s| (0..=2).map(move |l| (l, s)))
        .filter(|&(l, s)| l == s)
        .map(|(l, s)| (l, s, if l % 2 == 0 { 1 } else { -1 }))
        .collect();
    assert_eq!(states, vec![(0, 0, 1), (1, 1, -1)]);
    assert_eq!(-states[0].2, -1);
    println!(
        "DS-G97c compact_mass2={:.8},{:.8},{:.8} J0_L_S_parity={states:?}",
        mass[0][0], mass[1][1], mass[2][2]
    );
}

// Integrate sinh(r)^2 exp[-epsilon cosh(r)] dr for boost rapidity r >= 0
// with the compact angular factors normalized to one.
fn haar_heat(epsilon: f64) -> f64 {
    // y = epsilon cosh(r), then y=epsilon+t^2 at the square-root endpoint.
    haar_scaled_through(epsilon, 8.0)
}

// The integration endpoint is in t=sqrt(epsilon*(cosh(r)-1)).
fn haar_scaled_through(epsilon: f64, endpoint: f64) -> f64 {
    let step = endpoint / 32_768.0;
    (0..32_768)
        .map(|i| {
            let t = (i as f64 + 0.5) * step;
            2.0 * t * t * (2.0 * epsilon + t * t).sqrt() * (-(epsilon + t * t)).exp()
        })
        .sum::<f64>()
        * step
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--subdivision") {
        subdivision();
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--variation") {
        measure_variation();
        return;
    }
    check_spin_lift();
    compact_and_pairing();
    // Rescale by epsilon^2 to test the leading removal of positive damping.
    // The undamped total Haar volume is infinite.
    for epsilon in [0.1, 0.03, 0.01, 0.003, 0.001] {
        let scaled = haar_heat(epsilon);
        assert!(scaled < 1.0 && scaled > 1.0 - 3.0 * epsilon);
        println!("DS-G97d epsilon={epsilon:.3} scaled_Haar_heat={scaled:.12}");
    }
}

// DS-G97m. After local time gauge, the modulus of the oscillatory
// density factorizes over all undirected links. The coframe factor
// cancels in the probability ratios. No phase-weighted expectation
// is computed in this function.
fn measure_variation() {
    let rapidity_cap = 2.0_f64;
    let links = 7; // The two-face graph has seven fluctuating links.
    println!(
        "DS-G97m epsilon,scaled_one_link_variation,scaled_seven_link_variation,compact_fraction"
    );
    for epsilon in [1e-1_f64, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6] {
        let scaled_total = haar_heat(epsilon);
        let endpoint = (epsilon * (rapidity_cap.cosh() - 1.0)).sqrt();
        let compact = haar_scaled_through(epsilon, endpoint);
        let fraction = (compact / scaled_total).powi(links);
        assert!(scaled_total < 1.0 && fraction > 0.0 && fraction < 1.0);
        println!(
            "{epsilon:.0e},{scaled_total:.12},{:.12},{fraction:.12e}",
            scaled_total.powi(links)
        );
    }
    println!("DS-G97m scaled_radial_cutoff,epsilon,max_cdf,max_cdf_limit");
    for y in [0.5_f64, 1.0, 2.0, 4.0, 8.0] {
        let limit = (1.0 - (1.0 + y) * (-y).exp()).powi(links);
        for epsilon in [1e-1_f64, 1e-3, 1e-5] {
            // The event is epsilon*cosh(r) <= y on every link.
            let endpoint = (y - epsilon).sqrt();
            let cdf = (haar_scaled_through(epsilon, endpoint) / haar_heat(epsilon)).powi(links);
            assert!((cdf - limit).abs() < epsilon + 1.0e-8);
            println!("{y:.1},{epsilon:.0e},{cdf:.12},{limit:.12}");
        }
    }
}

// DS-G97n. Directly integrate the damping for a subdivided edge. By
// rotational invariance take the coarse boost along the third direction
// and average over the polar cosine of the intermediate link's boost.
fn subdivision_direct(first: f64, second: f64, r: f64) -> f64 {
    let plus_time = first + second * r.cosh();
    let spatial = second * r.sinh();
    let low_exponent = first + second * (-r).exp();
    let step = (80.0 / low_exponent).ln() / 32_768.0;
    (0..32_768)
        .map(|i| {
            let t = (f64::from(i) + 0.5) * step;
            let z = spatial * t.sinh();
            // Integrate exp(z*x) dx/2. Write the product with the
            // other exponential together to avoid sinh(z) overflow.
            let offset = (low_exponent * t.exp() + (plus_time + spatial) * (-t).exp()) / 2.0;
            let angular = if z == 0.0 {
                1.0
            } else {
                -(-2.0 * z).exp_m1() / (2.0 * z)
            };
            t.sinh().powi(2) * (-offset).exp() * angular
        })
        .sum::<f64>()
        * step
}

// The induced density relative to coarse Haar measure is J(s), where
// s is the Minkowski length of the weighted sum of the endpoint normals.
fn subdivision_scaled(first: f64, second: f64, r: f64) -> (f64, f64) {
    let total = first + second;
    let ratio = first / total;
    let norm_squared = 1.0 + 2.0 * ratio * (1.0 - ratio) * (r.cosh() - 1.0);
    let scale = total * norm_squared.sqrt();
    (haar_heat(scale) / norm_squared, norm_squared.recip())
}

fn subdivision() {
    println!("DS-G97n direct_angular_quadrature");
    for (first, second, r) in [
        (0.1_f64, 0.1_f64, 0.0_f64),
        (0.1, 0.1, 2.0),
        (0.03, 0.01, 3.0),
    ] {
        let formula = subdivision_scaled(first, second, r).0;
        let direct = (first + second).powi(2) * subdivision_direct(first, second, r);
        assert!((direct - formula).abs() < 2.0e-11);
        println!("{first:.2},{second:.2},{r:.0},{direct:.12},{formula:.12}");
    }
    println!(
        "DS-G97n total_damping,rapidity,symmetric,asymmetric,symmetric_limit,asymmetric_limit"
    );
    for total in [0.1_f64, 0.01, 0.001, 0.0001] {
        for r in [0.0, 1.0, 2.0, 3.0, 4.0] {
            let symmetric = subdivision_scaled(total / 2.0, total / 2.0, r);
            // The damping fraction on the first fine edge tends to zero.
            let asymmetric = subdivision_scaled(total * total, total * (1.0 - total), r);
            println!(
                "{total:.4},{r:.0},{:.12},{:.12},{:.12},1",
                symmetric.0, asymmetric.0, symmetric.1
            );
        }
    }
}
