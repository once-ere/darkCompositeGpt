// DS-G98r. Compute the Gaussian shift/shape normalization through
// four-dimensional refinement for constant noncommuting rotations.
type Mat = [[f64; 3]; 3];

fn transpose(a: Mat) -> Mat {
    std::array::from_fn(|i| std::array::from_fn(|j| a[j][i]))
}

fn multiply(a: Mat, b: Mat) -> Mat {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
}

// Use rotations about Cartesian axes with right-hand orientation.
fn rotation(axis: usize, angle: f64) -> Mat {
    let (s, c) = angle.sin_cos();
    let mut r = [[0.0; 3]; 3];
    r[axis][axis] = 1.0;
    let j = (axis + 1) % 3;
    let k = (axis + 2) % 3;
    r[j][j] = c;
    r[k][k] = c;
    r[j][k] = -s;
    r[k][j] = s;
    r
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}

// Implement the exact plaquette product. Divide its antisymmetric
// spatial block by h^2 to measure the curvature in fixed units.
fn curvature_row(h: f64, direction: usize) -> [f64; 3] {
    let time = rotation(2, h);
    let space = rotation(direction, h);
    let p = multiply(
        multiply(multiply(time, space), transpose(time)),
        transpose(space),
    );
    let h2 = h * h;
    [
        (p[1][2] - p[2][1]) / h2,
        (p[2][0] - p[0][2]) / h2,
        (p[0][1] - p[1][0]) / h2,
    ]
}

fn inverse_gram(h: f64) -> [f64; 3] {
    let a = curvature_row(h, 0);
    let b = curvature_row(h, 1);
    let aa = dot(a, a);
    let bb = dot(b, b);
    let ab = dot(a, b);
    let spread = ((aa - bb).powi(2) + 4.0 * ab * ab).sqrt();
    let plus = (aa + bb + spread) / 2.0;
    let minus = (aa + bb - spread) / 2.0;
    [1.0 / plus, 1.0 / minus, 1.0 / (aa + bb)]
}

fn main() {
    println!("n,h,trace,lambda_quarter,lambda_one,limit_quarter,limit_one");
    for n in [4, 8, 16, 32, 64, 128, 256] {
        let h = 1.0 / f64::from(n);
        let inverse = inverse_gram(h);
        let tr = inverse.iter().sum::<f64>();
        // For a standard three-dimensional normal Z, the exponential
        // moment E[|Z|^4 exp(|Z|^2/4)] equals 15*2^(7/2).
        // This bounds the error from omitting the positive-part tail.
        let eta_max = 4.0 * h.powi(4);
        let m = inverse.into_iter().fold(0.0, f64::max);
        let a = eta_max * m;
        let tail = 15.0 * 2.0_f64.powf(3.5) * a * a * (-1.0 / (4.0 * a)).exp();
        assert!(2.0 * tail / h.powi(4) < 1e-20);
        let fourth = tr * tr + 2.0 * inverse.iter().map(|v| v * v).sum::<f64>();
        // Use the Gaussian polynomial moment. The analytical
        // Gaussian tail estimate bounds the positive-part error.
        // log1p avoids subtracting numbers that nearly equal one.
        let rate = |lambda: f64| {
            let eta = 4.0 * h.powi(4) * lambda;
            (-2.0 * eta * tr + eta * eta * fourth).ln_1p() / h.powi(4)
        };
        println!(
            "{n},{h:.12},{tr:.12},{:.12},{:.12},-1.25,-5",
            rate(0.25),
            rate(1.0)
        );
    }
}
