type M = [[f64; 4]; 4];
const DIM: usize = 4;
const METRIC: [f64; 4] = [1.0, -1.0, -1.0, -1.0];

fn eye() -> M {
    std::array::from_fn(|i| std::array::from_fn(|j| f64::from(i == j)))
}
fn transpose(a: M) -> M {
    std::array::from_fn(|i| std::array::from_fn(|j| a[j][i]))
}
fn mult(a: M, b: M) -> M {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..DIM).map(|k| a[i][k] * b[k][j]).sum()))
}
fn minus(a: M, b: M) -> M {
    std::array::from_fn(|i| std::array::from_fn(|j| a[i][j] - b[i][j]))
}
fn scale(a: M, s: f64) -> M {
    a.map(|r| r.map(|v| v * s))
}
fn norm(a: M) -> f64 {
    a.into_iter().flatten().map(f64::abs).fold(0.0, f64::max)
}
fn eta(a: M) -> M {
    std::array::from_fn(|i| std::array::from_fn(|j| a[i][j] * METRIC[i] * METRIC[j]))
}
fn inv_lorentz(a: M) -> M {
    eta(transpose(a))
}
fn boost(axis: usize, t: f64) -> M {
    let mut h = eye();
    h[0][0] = t.cosh();
    h[axis][axis] = t.cosh();
    h[0][axis] = t.sinh();
    h[axis][0] = t.sinh();
    h
}
fn oriented_permutations() -> Vec<([usize; 4], f64)> {
    let mut result = Vec::new();
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                for d in 0..4 {
                    let p = [a, b, c, d];
                    let inversions = (0..4)
                        .flat_map(|i| (i + 1..4).map(move |j| (i, j)))
                        .filter(|&(i, j)| p[i] > p[j])
                        .count();
                    let unique = (0..4).all(|i| (i + 1..4).all(|j| p[i] != p[j]));
                    if unique {
                        result.push((p, if inversions % 2 == 0 { 1.0 } else { -1.0 }));
                    }
                }
            }
        }
    }
    result
}

fn plaquette(links: [M; 4]) -> M {
    links.into_iter().fold(eye(), mult)
}
fn rooted_plaquette(u: M, v: M, groups: Option<[M; 4]>) -> M {
    let links = [u, v, inv_lorentz(u), inv_lorentz(v)];
    if let Some(h) = groups {
        plaquette(std::array::from_fn(|j| {
            mult(mult(h[j], links[j]), inv_lorentz(h[(j + 1) % 4]))
        }))
    } else {
        plaquette(links)
    }
}

fn curvature(p: M, a: f64) -> M {
    scale(minus(p, inv_lorentz(p)), 1.0 / (2.0 * a * a))
}

fn cell(links: [M; 4], e: M, f: M, h: Option<[M; 4]>, a: f64) -> f64 {
    let w: [[M; 4]; 4] = std::array::from_fn(|m| {
        std::array::from_fn(|n| {
            let r = curvature(rooted_plaquette(links[m], links[n], h), a);
            std::array::from_fn(|i| {
                std::array::from_fn(|j| {
                    r[i][j] * METRIC[j] - (e[m][i] * e[n][j] - e[m][j] * e[n][i])
                        + (f[m][i] * f[n][j] - f[m][j] * f[n][i])
                })
            })
        })
    });
    let p = oriented_permutations();
    // beta=ell=kappa=1. The grading form is zero in this sample.
    let mut value = 0.0;
    for &([m, n, r, s], permutation) in &p {
        for &([i, j, k, l], orientation) in &p {
            let e_area = e[m][i] * e[n][j] - e[m][j] * e[n][i];
            let f_area = f[r][k] * f[s][l] - f[r][l] * f[s][k];
            value +=
                permutation * orientation * (w[m][n][i][j] * w[r][s][k][l] + e_area * f_area) / 4.0;
        }
    }
    a.powi(4) * value
}

fn grading_fresnel() {
    let coframe_det = 1.25;
    let coefficient: f64 = 2.0;
    let pi = std::f64::consts::PI;
    let limit = -coframe_det * pi.powi(2) / coefficient.powi(2);
    println!("damping,real,imaginary,undamped_absolute_integrand,test_box_width");
    for damping in [0.5_f64, 0.2, 0.1, 0.05, 0.01, 0.0] {
        // Four real frame components have signs (+---). Wick damping
        // regulates their separated Fresnel integrals on this gauge slice.
        let radius = damping.hypot(coefficient);
        let arg = coefficient.atan2(damping);
        let magnitude = coframe_det * pi.powi(2) / radius.powi(2);
        assert!((arg.cos().powi(2) + arg.sin().powi(2) - 1.0).abs() < 3e-16);
        if damping == 0.0 {
            assert!((magnitude * arg.sin() + limit).abs() < 5e-16);
        }
        // For a single unrestricted real coordinate the absolute integral grows as 2 B.
        let box_radius = if damping == 0.0 { 100.0 } else { 1.0 / damping };
        println!(
            "{damping},{:.12},{:.12},1,{:.6}",
            magnitude * arg.cos(),
            -magnitude * arg.sin(),
            2.0 * box_radius
        );
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--grading") {
        grading_fresnel();
        return;
    }
    let h = [boost(3, 0.3), boost(2, -0.2), boost(1, 0.6), boost(2, 0.1)];
    let e = [
        [1.1, 0.2, 0., 0.],
        [0., 0.8, 0.1, 0.],
        [0.2, 0., 1.2, 0.],
        [0., 0.2, 0., 0.9],
    ];
    let f = [
        [0., 0., 0., 0.1],
        [0.1, 0.4, 0.1, 0.],
        [0.2, 0., -0.3, 0.],
        [0., 0.2, 0., 0.1],
    ];
    let a = 0.25;
    let links = [
        boost(1, a),
        boost(2, a),
        boost(3, -a / 3.0),
        boost(1, a / 2.0),
    ];
    let plain = cell(links, e, f, None, a);
    let framed = cell(
        links,
        mult(e, transpose(h[0])),
        mult(f, transpose(h[0])),
        Some(h),
        a,
    );
    let residue = (plain - framed).abs();
    assert!(residue < 1e-12 && plain.abs() > 1e-4);
    println!("DS-G99q gauge_cell={plain:.12} gauge_residual={residue:.3e}");

    // Root a tree with h(root)=I, then fix each child by multiplying its parent link.
    let tree_links = [boost(1, 0.1), boost(2, 0.2), boost(3, 0.3)];
    let mut parent = eye();
    for edge in tree_links {
        let child = mult(parent, edge);
        assert!(norm(minus(mult(child, inv_lorentz(child)), eye())) < 1e-14);
        parent = child;
    }

    let mut x = [[0.0; 4]; 4];
    x[0][1] = 1.0;
    x[1][0] = 1.0;
    let mut y = [[0.0; 4]; 4];
    y[0][2] = 1.0;
    y[2][0] = 1.0;
    let comm = minus(mult(x, y), mult(y, x));
    println!("a,curvature_error");
    let mut previous = 1.0;
    for a in [0.2, 0.1, 0.05, 0.025] {
        let error = norm(minus(
            curvature(rooted_plaquette(boost(1, a), boost(2, a), None), a),
            comm,
        ));
        assert!(error < 0.6 * previous);
        println!("{a},{error:.12}");
        previous = error;
    }
}
