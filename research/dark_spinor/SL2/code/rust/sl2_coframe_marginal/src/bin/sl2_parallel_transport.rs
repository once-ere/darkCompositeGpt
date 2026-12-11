//! DS-G97y. Compare plane-vector components, the spin rotation, and
//! an exactly calculable group-valued lattice holonomy.

type Matrix = [[i64; 2]; 2];

const IDENTITY: Matrix = [[1, 0], [0, 1]];

fn product(a: Matrix, b: Matrix) -> Matrix {
    std::array::from_fn(|i| std::array::from_fn(|j| a[i][0] * b[0][j] + a[i][1] * b[1][j]))
}

fn determinant(a: Matrix) -> i64 {
    a[0][0] * a[1][1] - a[0][1] * a[1][0]
}

/// The adjugate equals the inverse for the determinant-one matrices
/// used in the example.
fn inverse(a: Matrix) -> Matrix {
    assert_eq!(determinant(a), 1);
    [[a[1][1], -a[0][1]], [-a[1][0], a[0][0]]]
}

fn transpose(a: Matrix) -> Matrix {
    [[a[0][0], a[1][0]], [a[0][1], a[1][1]]]
}

fn main() {
    let pi = std::f64::consts::PI;
    // A fixed vector (1,0) has components B^T (1,0) in the moving
    // orthonormal coordinate frame with columns of B rotated by theta.
    let theta = pi / 2.0;
    let moving_components = [theta.cos(), -theta.sin()];
    assert!(moving_components[0].abs() < 1e-14);
    assert!((moving_components[1] + 1.0).abs() < 1e-14);
    for (angle, expected_spin, expected_vector) in [(2.0 * pi, -1.0, 1.0), (4.0 * pi, 1.0, 1.0)] {
        // A Weyl spinor (1,0) gains exp(-i angle/2). Its Hermitian
        // congruence rotates the spatial 1 direction by the full angle.
        let spin_re = (angle / 2.0).cos();
        let spin_im = -(angle / 2.0).sin();
        let x = spin_re * spin_re - spin_im * spin_im;
        let y = -2.0 * spin_re * spin_im;
        assert!((spin_re - expected_spin).abs() < 1e-14 && spin_im.abs() < 1e-14);
        assert!((x - expected_vector).abs() < 1e-14 && y.abs() < 1e-14);
    }
    println!("Moving-frame vector components at a quarter-turn: (0,-1)");
    println!("Spin signs at full angles 2 pi and 4 pi: -1, +1");
    // The oriented square has backward-link matrices A,B,A,B.
    let a = [[1, 1], [0, 1]];
    let b = [[1, 0], [1, 1]];
    let square = product(product(product(a, b), inverse(a)), inverse(b));
    assert_eq!(square, [[3, -1], [1, 0]]);
    let time_image = product(square, transpose(square));
    assert_eq!(time_image, [[10, 3], [3, 1]]);
    assert_eq!(determinant(time_image), 1);
    // Use distinct frame changes at the four corners. All intermediate
    // changes cancel, leaving conjugation at the initial/final vertex.
    let gauges = [a, b, product(a, b), IDENTITY];
    let edges = [a, b, inverse(a), inverse(b)];
    let mut transformed = IDENTITY;
    for i in 0..4 {
        let edge = product(product(gauges[i], edges[i]), inverse(gauges[(i + 1) % 4]));
        transformed = product(transformed, edge);
    }
    assert_eq!(transformed, product(product(a, square), inverse(a)));
    println!(
        "Plaquette holonomy: {square:?}, trace: {}",
        square[0][0] + square[1][1]
    );
    println!("Image of the unit future vector as a Hermitian matrix: {time_image:?}");
}
