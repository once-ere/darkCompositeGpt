// DS-G97f. Real SL(2,R) matrices give a noncommuting subgroup of SL(2,C).
type Spin = [[f64; 2]; 2];
type Vector = [f64; 3]; // The invariant (time, x, z) subspace.
const METRIC: Vector = [1.0, -1.0, -1.0];

fn multiply(a: Spin, b: Spin) -> Spin {
    std::array::from_fn(|i| std::array::from_fn(|j| a[i][0] * b[0][j] + a[i][1] * b[1][j]))
}

fn inverse(a: Spin) -> Spin {
    [[a[1][1], -a[0][1]], [-a[1][0], a[0][0]]]
}

// On the real subgroup, Hermitian conjugation is transpose. Decode A X A^T
// on the invariant (time, x, z) components.
fn transform(a: Spin, [t, x, z]: Vector) -> Vector {
    let b = [[t + z, x], [x, t - z]];
    let c = multiply(multiply(a, b), [[a[0][0], a[1][0]], [a[0][1], a[1][1]]]);
    [
        (c[0][0] + c[1][1]) / 2.0,
        c[0][1],
        (c[0][0] - c[1][1]) / 2.0,
    ]
}

fn inner(a: Vector, b: Vector) -> f64 {
    (0..3).map(|i| METRIC[i] * a[i] * b[i]).sum()
}

// The spin matrix uses half the vector rapidity r. Its congruence action
// gives a vector boost of rapidity r along x.
fn x_boost(r: f64) -> Spin {
    let (ch, sh) = ((r / 2.0).cosh(), (r / 2.0).sinh());
    [[ch, sh], [sh, ch]]
}

fn z_boost(r: f64) -> Spin {
    [[(r / 2.0).exp(), 0.0], [0.0, (-r / 2.0).exp()]]
}

fn main() {
    // A link changes by independent Lorentz frames at its two ends.
    let link = x_boost(0.31);
    let gx = z_boost(0.18);
    let gy = x_boost(-0.54);
    let nx = transform(x_boost(0.4), [1.0, 0.0, 0.0]);
    let ny = transform(z_boost(-0.26), [1.0, 0.0, 0.0]);
    // The unit timelike normals at the two endpoints transform with the
    // endpoint frames. Their contraction across the transported link tests
    // the scalar entering the damping.
    let original = inner(nx, transform(link, ny));
    let rotated = inner(
        transform(gx, nx),
        transform(multiply(multiply(gx, link), inverse(gy)), transform(gy, ny)),
    );
    assert!((original - rotated).abs() < 1e-12 && original >= 1.0);
    println!(
        "DS-G97f invariant_cosh={original:.12} gauge_residual={:.3e}",
        (original - rotated).abs()
    );

    let basis = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    // [boost_x, boost_z] acts as a spatial rotation, sending x to -z and z to x.
    let target = [[0.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]];
    let mut previous = f64::INFINITY;
    // With fixed Lie-algebra generators, the four edge matrices give a group
    // commutator. The orientation-antisymmetric part divided by a^2
    // approaches the commutator of the vector generators.
    for a in [0.2_f64, 0.1, 0.05, 0.025, 0.0125] {
        let x = x_boost(a);
        let z = z_boost(a);
        let plaquette = multiply(multiply(multiply(x, z), inverse(x)), inverse(z));
        let mut error: f64 = 0.0;
        for (i, &v) in basis.iter().enumerate() {
            let forward = transform(plaquette, v);
            let backward = transform(inverse(plaquette), v);
            for j in 0..3 {
                let predicted = (forward[j] - backward[j]) / (2.0 * a.powi(2));
                error = error.max((predicted - target[i][j]).abs());
            }
        }
        assert!(error < previous && error / a < 0.6);
        println!("DS-G97f spacing={a:.4} commutator_error={error:.10}");
        previous = error;
    }
}
