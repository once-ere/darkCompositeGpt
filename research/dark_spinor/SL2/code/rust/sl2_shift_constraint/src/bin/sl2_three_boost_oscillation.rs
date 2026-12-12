// DS-G98q. Replay the symmetric coframe witness and the large-rapidity
// density for three axis-cycled boost-rotation plaquettes.
use std::f64::consts::PI;

type Vector = [f64; 3];
type Matrix = [Vector; 3];

fn cross(a: Vector, b: Vector) -> Vector {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: Vector, b: Vector) -> f64 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}

// The frame coordinate columns are symmetric in this benchmark.
// Normalize by the Frobenius norm, as in the shape integral.
fn witness(d: f64) -> Matrix {
    let norm = (3.0 + 2.0 * d * d).sqrt();
    [[1.0, d, 0.0], [d, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|c| c.map(|x| x / norm))
}

fn boost_phase(shape_columns: Matrix) -> f64 {
    let directions = [[0.0, 1.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 0.0]];
    // Each cofactor column is the cyclic cross product of the
    // other two shape columns. Contract with the normalized boost.
    (0..3)
        .map(|i| {
            dot(
                cross(shape_columns[(i + 1) % 3], shape_columns[(i + 2) % 3]),
                directions[i],
            )
        })
        .sum()
}

// At C_i=R, multiply the radial density in (R,C_2/R,C_3/R) by R.
// Evaluate after scaling by R to preserve precision at large R.
fn log_shell_coefficient(r: f64) -> f64 {
    let inverse = 1.0 / r;
    (PI.powi(6) / 32.0) * (1.0 - inverse * inverse).powf(1.5) / (1.0 + inverse).powi(6)
}

fn main() {
    for d in [-0.5, 0.0, 0.5] {
        let columns = witness(d);
        let q = boost_phase(columns);
        let det = dot(columns[0], cross(columns[1], columns[2]));
        assert!((q + 2.0 * d / (3.0 + 2.0 * d * d)).abs() < 1e-14 && det > 0.0);
        println!("witness_d={d} phase={q:.12} determinant={det:.12}");
    }
    println!("equal_ratio_log_density_limit={:.12}", PI.powi(6) / 32.0);
    println!("rapidity_cosine,scaled_absolute_density,limit");
    for n in 1..=16 {
        let r = 2.0_f64.powi(n);
        println!(
            "{r:.0},{:.12},{:.12}",
            log_shell_coefficient(r),
            PI.powi(6) / 32.0
        );
    }
}
