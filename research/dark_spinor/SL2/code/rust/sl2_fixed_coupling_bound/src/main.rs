//! DS-G97u. Verify the disjoint-link geometry and the phase slope used
//! in bounding the normalized all-link integral at fixed bare coupling.

use std::collections::BTreeSet;

type Site = [usize; 4];
type Link = (Site, usize);

fn shifted(mut x: Site, dir: usize, step: usize, n: usize) -> Site {
    x[dir] = (x[dir] + step) % n;
    x
}

/// Every plaquette containing a selected time link contributes three
/// other links. The other-link sets and the root coframes of different
/// selected stars must be disjoint for the product bound.
fn checked_stars(n: usize) -> usize {
    let anchors: Vec<_> = (1..n - 1).step_by(4).collect();
    let mut used_links = BTreeSet::<Link>::new();
    let mut used_roots = BTreeSet::new();
    let mut count = 0;
    for &a in &anchors {
        for &b in &anchors {
            for &c in &anchors {
                for &d in &anchors {
                    let x = [a, b, c, d];
                    let mut roots = BTreeSet::new();
                    let mut links = BTreeSet::new();
                    for j in 1..4 {
                        for root in [x, shifted(x, j, n - 1, n)] {
                            roots.insert(root);
                            let face = [
                                (root, 0),
                                (shifted(root, 0, 1, n), j),
                                (shifted(root, j, 1, n), 0),
                                (root, j),
                            ];
                            for link in face {
                                if link != (x, 0) {
                                    assert!(links.insert(link));
                                }
                            }
                        }
                    }
                    assert_eq!(links.len(), 18);
                    assert_eq!(roots.len(), 4);
                    assert!(used_links.insert((x, 0)));
                    for link in links {
                        assert!(used_links.insert(link));
                    }
                    for root in roots {
                        assert!(used_roots.insert(root));
                    }
                    count += 1;
                }
            }
        }
    }
    count
}

fn multiply(a: [[i32; 2]; 2], b: [[i32; 2]; 2]) -> [[i32; 2]; 2] {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..2).map(|k| a[i][k] * b[k][j]).sum()))
}

/// Opposite null boost matrices have zero product. Four aligned ones
/// give the boost contraction 16 for an identity coframe.
fn check_slope() {
    let plus = [[1, 1], [1, 1]];
    let minus = [[1, -1], [-1, 1]];
    assert_eq!(multiply(plus, minus), [[0; 2]; 2]);
    let pair = multiply(plus, plus);
    let target = multiply(pair, pair);
    assert_eq!(target[0][1] + target[1][0], 16);
}

/// Characteristic function on the aligned target face with the three
/// environmental radial variables fixed at one. This exemplifies the
/// radial oscillation and is not the all-link partition function.
fn aligned_modulus(eps: f64, t: f64) -> f64 {
    let n = 65_536;
    let step = 8.0 / n as f64;
    let env_plus = (1.0 + (1.0 - eps * eps).sqrt()).powi(3);
    let env_minus = (1.0 - (1.0 - eps * eps).sqrt()).powi(3);
    let (mut mass, mut re, mut im) = (0.0, 0.0, 0.0);
    for i in 0..n {
        // y=eps+u^2 removes the square-root endpoint from the density.
        let u = (i as f64 + 0.5) * step;
        let y = eps + u * u;
        let radial = u * (2.0 * eps + u * u).sqrt();
        let weight = 2.0 * u * radial * (-y).exp();
        let phase = (y + radial) * env_plus - (y - radial) * env_minus;
        let (s, c) = (t * phase).sin_cos();
        mass += weight;
        re += weight * c;
        im += weight * s;
    }
    re.hypot(im) / mass
}

fn main() {
    check_slope();
    for n in [8, 9, 11, 12, 16, 24] {
        println!("N={n}, disjoint stars={}", checked_stars(n));
    }
    println!("phase_scale,epsilon_0p3,epsilon_0p1,epsilon_0p03,epsilon_0");
    for i in 0..=40 {
        let t = 0.025 * f64::from(i);
        let zero = aligned_modulus(0.0, t);
        assert!((zero - 1.0 / (1.0 + (16.0 * t).powi(2))).abs() < 1e-9);
        println!(
            "{t:.6},{:.12},{:.12},{:.12},{zero:.12}",
            aligned_modulus(0.3, t),
            aligned_modulus(0.1, t),
            aligned_modulus(0.03, t)
        );
    }
}
