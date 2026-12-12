// DS-G98o. Replay the periodic temporal-plaquette coordinate change
// by recovering spatial links from one starting link and T-1 faces.
type Matrix = [[f64; 2]; 2];

fn multiply(a: Matrix, b: Matrix) -> Matrix {
    [
        [
            a[0][0] * b[0][0] + a[0][1] * b[1][0],
            a[0][0] * b[0][1] + a[0][1] * b[1][1],
        ],
        [
            a[1][0] * b[0][0] + a[1][1] * b[1][0],
            a[1][0] * b[0][1] + a[1][1] * b[1][1],
        ],
    ]
}

// For determinant one the inverse equals the adjugate.
fn inverse(a: Matrix) -> Matrix {
    [[a[1][1], -a[0][1]], [-a[1][0], a[0][0]]]
}

// An upper shear times a lower shear, both of determinant one.
// The factors need not preserve the Euclidean norm.
fn link(a: f64, b: f64) -> Matrix {
    [[1.0 + a * b, a], [b, 1.0]]
}

fn distance(a: Matrix, b: Matrix) -> f64 {
    a.iter()
        .flatten()
        .zip(b.iter().flatten())
        .map(|(x, y)| (x - y).abs())
        .fold(0.0, f64::max)
}

fn plaquette(left: Matrix, next: Matrix, right: Matrix, current: Matrix) -> Matrix {
    multiply(
        multiply(multiply(left, next), inverse(right)),
        inverse(current),
    )
}

fn next_link(left: Matrix, face: Matrix, current: Matrix, right: Matrix) -> Matrix {
    multiply(multiply(multiply(inverse(left), face), current), right)
}

fn main() {
    let layers = 4;
    let mut left = Vec::new();
    let mut right = Vec::new();
    let mut spatial = Vec::new();
    // Choose different temporal links at the two endpoints of a
    // spatial edge. Using the same matrices hides multiplication errors.
    for j in 0..layers {
        let n = f64::from(j as u32 + 1);
        left.push(link(n / 11.0, -n / 17.0));
        right.push(link(-n / 13.0, (n + 1.0) / 19.0));
        spatial.push(link((n + 1.0) / 23.0, n / 29.0));
    }
    let faces: Vec<_> = (0..layers)
        .map(|t| plaquette(left[t], spatial[(t + 1) % layers], right[t], spatial[t]))
        .collect();

    // Delete each possible face in turn and start just after it.
    for omitted in 0..layers {
        let start = (omitted + 1) % layers;
        let mut recovered = spatial[start];
        let mut error: f64 = 0.0;
        for step in 0..layers - 1 {
            let t = (start + step) % layers;
            recovered = next_link(left[t], faces[t], recovered, right[t]);
            error = error.max(distance(recovered, spatial[(t + 1) % layers]));
        }
        let missing = plaquette(left[omitted], spatial[start], right[omitted], recovered);
        let face_error = distance(missing, faces[omitted]);
        assert!(error < 1e-13 && face_error < 1e-13);
        println!(
            "omitted_layer={omitted} max_link_error={error:.3e} closure_error={face_error:.3e}"
        );
    }
    // Largest L^p exponent allowed by the omitted-layer bound.
    for t in 2..=5 {
        println!(
            "T={t} Holder_exponent={:.9} p_upper={:.9}",
            f64::from(t) / f64::from(t - 1),
            3.0 * f64::from(t - 1) / f64::from(t)
        );
    }
}
