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
    if std::env::args().nth(1).as_deref() == Some("--tree") {
        check_tree();
        return;
    }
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

// DS-G97k. Use the bottom row and three vertical links as a spanning
// tree of two adjacent squares. The two top edges complete the cycles.
const EDGES: [(usize, usize); 7] = [(0, 1), (1, 2), (0, 3), (1, 4), (2, 5), (3, 4), (4, 5)];
const IDENTITY: Spin = [[1.0, 0.0], [0.0, 1.0]];

fn rooted_links(links: [Spin; 7]) -> ([Spin; 6], [Spin; 7]) {
    let mut frames = [IDENTITY; 6];
    // This example orders the tree links from parent to child.
    for (i, &(x, y)) in EDGES[..5].iter().enumerate() {
        frames[y] = multiply(frames[x], links[i]);
    }
    let transported = std::array::from_fn(|i| {
        let (x, y) = EDGES[i];
        multiply(multiply(frames[x], links[i]), inverse(frames[y]))
    });
    (frames, transported)
}

fn residual(a: Spin, b: Spin) -> f64 {
    (0..2)
        .flat_map(|i| (0..2).map(move |j| (a[i][j] - b[i][j]).abs()))
        .fold(0.0, f64::max)
}

fn check_tree() {
    let links = [
        x_boost(0.4),
        z_boost(0.2),
        z_boost(0.3),
        x_boost(-0.6),
        z_boost(-0.4),
        x_boost(0.7),
        z_boost(0.5),
    ];
    let normals: [Vector; 6] =
        std::array::from_fn(|i| transform(x_boost(f64::from(i as u32) / 6.0), [1.0, 0.0, 0.0]));
    let (frames, reduced) = rooted_links(links);
    let mut tree_error: f64 = 0.0;
    let mut damping_error: f64 = 0.0;
    for (i, &(x, y)) in EDGES.iter().enumerate() {
        if i < 5 {
            tree_error = tree_error.max(residual(reduced[i], IDENTITY));
        }
        let before = inner(normals[x], transform(links[i], normals[y]));
        let after = inner(
            transform(frames[x], normals[x]),
            transform(reduced[i], transform(frames[y], normals[y])),
        );
        damping_error = damping_error.max((before - after).abs());
    }
    // The orientation runs across the bottom, up the right side, and
    // then right to left along the two top edges. Keep the product order.
    let mut boundary = IDENTITY;
    for i in [0, 1, 4] {
        boundary = multiply(boundary, links[i]);
    }
    for i in [6, 5, 2] {
        boundary = multiply(boundary, inverse(links[i]));
    }
    let outer_expected = multiply(inverse(reduced[6]), inverse(reduced[5]));
    let outer_error = residual(boundary, outer_expected);
    let order_error = residual(
        outer_expected,
        multiply(inverse(reduced[5]), inverse(reduced[6])),
    );

    // Independent frame changes at the vertices leave the rooted chord
    // pair conjugated only by the transformation at the root.
    let local: [Spin; 6] = std::array::from_fn(|i| z_boost(0.75 - f64::from(i as u32) / 4.0));
    let gauged = std::array::from_fn(|i| {
        let (x, y) = EDGES[i];
        multiply(multiply(local[x], links[i]), inverse(local[y]))
    });
    let (_, new_reduced) = rooted_links(gauged);
    let chord_error = (5..7)
        .map(|i| {
            residual(
                new_reduced[i],
                multiply(multiply(local[0], reduced[i]), inverse(local[0])),
            )
        })
        .fold(0.0, f64::max);
    assert!(tree_error < 1e-12 && damping_error < 1e-12 && chord_error < 1e-12);
    assert!(outer_error < 1e-12 && order_error > 1e-2);
    println!("DS-G97k tree={tree_error:.3e} damping={damping_error:.3e} chord={chord_error:.3e} outer_boundary={outer_error:.3e} reversed_order={order_error:.9}");
}
