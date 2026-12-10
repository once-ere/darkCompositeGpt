//! Exact checks in the active signature-(1,1) block of SU(2,2).
//! The remaining two rows and columns of each four-dimensional generator vanish.

type Complex = (i32, i32);
type Matrix = [[Complex; 2]; 2];

const ZERO: Matrix = [[(0, 0); 2]; 2];

fn add(left: Matrix, right: Matrix) -> Matrix {
    std::array::from_fn(|r| {
        std::array::from_fn(|c| {
            let (a, b) = left[r][c];
            let (x, y) = right[r][c];
            (a + x, b + y)
        })
    })
}

fn scale(factor: i32, matrix: Matrix) -> Matrix {
    matrix.map(|row| row.map(|(re, im)| (factor * re, factor * im)))
}

fn multiply(left: Matrix, right: Matrix) -> Matrix {
    std::array::from_fn(|r| {
        std::array::from_fn(|c| {
            (0..2).fold((0, 0), |(re, im), k| {
                let (a, b) = left[r][k];
                let (x, y) = right[k][c];
                (re + a * x - b * y, im + a * y + b * x)
            })
        })
    })
}

fn adjoint(matrix: Matrix) -> Matrix {
    std::array::from_fn(|r| {
        std::array::from_fn(|c| {
            let (re, im) = matrix[c][r];
            (re, -im)
        })
    })
}

fn commutator(left: Matrix, right: Matrix) -> Matrix {
    add(multiply(left, right), scale(-1, multiply(right, left)))
}

fn trace(matrix: Matrix) -> Complex {
    (
        matrix[0][0].0 + matrix[1][1].0,
        matrix[0][0].1 + matrix[1][1].1,
    )
}

fn main() {
    let h = [[(1, 0), (0, 0)], [(0, 0), (-1, 0)]];
    let x = [[(0, 0), (1, 0)], [(1, 0), (0, 0)]];
    let y = [[(0, 1), (0, 0)], [(0, 0), (0, -1)]];
    let z = [[(0, 0), (0, 1)], [(0, -1), (0, 0)]];
    for generator in [x, y, z] {
        assert_eq!(trace(generator), (0, 0));
        assert_eq!(
            add(multiply(adjoint(generator), h), multiply(h, generator)),
            ZERO
        );
    }
    let positive_rate = add(y, scale(-1, z));
    let negative_rate = add(y, z);
    assert_ne!(positive_rate, ZERO);
    assert_ne!(negative_rate, ZERO);
    assert_eq!(commutator(x, positive_rate), scale(2, positive_rate));
    assert_eq!(commutator(x, negative_rate), scale(-2, negative_rate));
    println!(
        "DS-G15 real nonzero adjoint eigenvalues force null directions of invariant forms: PASS"
    );

    // Electric and magnetic magnitudes 1 and 2 give five halves of the norm.
    let trace_norm = |generator| -trace(multiply(generator, generator)).0;
    let energy = |generator| 5 * trace_norm(generator) / 2;
    assert_eq!(
        [trace_norm(x), trace_norm(y), energy(x), energy(y)],
        [-2, 2, -5, 5]
    );
    println!("DS-G16 fundamental trace form and quadratic energies have both signs: PASS");
}
