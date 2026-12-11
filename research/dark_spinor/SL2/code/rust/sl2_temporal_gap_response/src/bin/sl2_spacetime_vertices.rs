//! DS-B99c. Check the straight Wilson segment vertices for a smooth gap
//! depending on Euclidean frequency and spatial momentum.

type Momentum = [f64; 4];
const AMP: f64 = 0.04;

fn shifted(p: Momentum, q: Momentum, t: f64) -> Momentum {
    std::array::from_fn(|j| p[j] + t * q[j])
}

fn gap_part(p: Momentum) -> f64 {
    AMP * (-p.iter().map(|x| x * x).sum::<f64>()).exp()
}

/// Coefficients of the Pauli matrix tau_1 in derivatives of -Delta.
fn gradient(p: Momentum, j: usize) -> f64 {
    2.0 * p[j] * gap_part(p)
}

fn hessian(p: Momentum, i: usize, j: usize) -> f64 {
    (2.0 * f64::from(i == j) - 4.0 * p[i] * p[j]) * gap_part(p)
}

/// Average the derivative over the segment joining incoming and
/// outgoing momenta, centered at p. This yields the one-probe vertex.
fn one(p: Momentum, q: Momentum, j: usize, n: u32) -> f64 {
    let step = 1.0 / f64::from(n);
    (0..n)
        .map(|i| gradient(shifted(p, q, (f64::from(i) + 0.5) * step - 0.5), j))
        .sum::<f64>()
        * step
}

/// Two independently located insertions on the same straight Wilson
/// segment give the second derivative averaged on a square.
fn two(p: Momentum, q: Momentum, r: Momentum, i: usize, j: usize, n: u32) -> f64 {
    let step = 1.0 / f64::from(n);
    let mut sum = 0.0;
    for k in 0..n {
        let a = shifted(p, q, (f64::from(k) + 0.5) * step - 0.5);
        for l in 0..n {
            sum += hessian(shifted(a, r, (f64::from(l) + 0.5) * step - 0.5), i, j);
        }
    }
    step * step * sum
}

fn main() {
    // A general routing tests both derivative contractions, with
    // unrelated frequencies in the two photon momenta.
    let p = [0.21, 0.13, 0.25, -0.08];
    let q = [0.5, 1.0, 0.0, 0.0];
    let r = [-0.3, 0.15, 0.34, 0.04];
    let lhs: f64 = (0..4).map(|i| q[i] * one(p, q, i, 2048)).sum();
    let rhs = gap_part(shifted(p, q, -0.5)) - gap_part(shifted(p, q, 0.5));
    assert!((lhs - rhs).abs() < 5e-9);
    println!("single-probe contraction error: {:.12e}", (lhs - rhs).abs());
    let j = 2;
    let lhs2: f64 = (0..4).map(|i| q[i] * two(p, q, r, i, j, 800)).sum();
    let rhs2 = one(shifted(p, q, 0.5), r, j, 2048) - one(shifted(p, q, -0.5), r, j, 2048);
    assert!((lhs2 - rhs2).abs() < 5e-8);
    println!("two-probe contraction error: {:.12e}", (lhs2 - rhs2).abs());
    println!("q1,transverse_vertex,transverse_contact");
    let center = [0.0, 0.0, 0.25, 0.0];
    for j in 0..=30 {
        let q = [0.5, f64::from(j) * 0.1, 0.0, 0.0];
        let r = q.map(|x| -x);
        let vertex = one(center, q, 2, 1024);
        let contact = two(center, q, r, 2, 2, 256);
        assert!(vertex > 0.0 && contact > 0.0);
        println!("{:.7},{vertex:.12},{contact:.12}", q[1]);
    }
}
