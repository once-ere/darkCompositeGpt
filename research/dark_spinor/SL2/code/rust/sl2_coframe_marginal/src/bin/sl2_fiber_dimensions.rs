//! DS-G98k. Coordinate representatives and tangent consistency on
//! S² and S³ for the tutorial's worked examples.

fn dot<const N: usize>(a: [f64; N], b: [f64; N]) -> f64 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}

fn main() {
    // The tangent planes at the north pole and right-hand point
    // of S² are kernels of their respective radial linear forms.
    let p = [0., 0., 1.];
    let q = [1., 0., 0.];
    let v = [2., -1., 0.];
    let w = [0., 2., -1.];
    let projected = std::array::from_fn(|j| v[j] - dot(q, v) * q[j]);
    assert_eq!([dot(p, v), dot(q, w), dot(q, v)], [0., 0., 2.]);
    assert_eq!(projected, [0., -1., 0.]);
    println!("S2: bases yield {v:?} and {w:?}; ambient projection gives {projected:?}");

    // At the chart overlap on S³, differentiating the defining
    // equation determines the fourth ambient component uniquely.
    let a = 2.0_f64.sqrt().recip();
    let point = [a, 0., 0., a];
    let first = [2., -1., 3.];
    let fourth = -dot([point[0], point[1], point[2]], first) / point[3];
    let ambient = [first[0], first[1], first[2], fourth];
    let last = [ambient[1], ambient[2], ambient[3]];
    assert_eq!(dot(point, ambient), 0.);
    assert_eq!(last, [-1., 3., -2.]);
    // Reconstruct from the second chart as well.
    let recovered_first = -dot([point[1], point[2], point[3]], last) / point[0];
    assert_eq!([recovered_first, last[0], last[1], last[2]], ambient);
    println!("S3: first chart {first:?}, second chart {last:?}, common ambient vector {ambient:?}");
}
