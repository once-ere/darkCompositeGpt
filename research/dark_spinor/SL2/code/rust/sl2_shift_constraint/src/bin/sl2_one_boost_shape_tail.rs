//! DS-G98m. A one-boost tail after integrating the site's three
//! coframe shift coordinates and its spatial shape.

use std::f64::consts::PI;

/// Radial integration at n=e1, R^T n=e2, with the two bounded
/// rotation rows equal to e1 and e2. Work in rapidity rather than
/// its cosine so the asymptotically constant interval is resolved.
fn radial(epsilon: f64) -> f64 {
    let end = (50.0 / epsilon).asinh();
    let n = 32_768;
    let delta = end / f64::from(n);
    let mut sum = 0.0;
    for i in 0..n {
        let r = (f64::from(i) + 0.5) * delta;
        let c = r.cosh();
        sum += delta * (-epsilon * c).exp() * r.sinh().powi(2) / ((c + 1.0).powi(2) + 1.0);
    }
    sum * PI.powi(3) / (2.0 * 2.0_f64.sqrt())
}

fn main() {
    // With the listed coframe columns, the shift constraints force
    // the third components of columns two and three to scale as 1/c.
    for c in [1.0_f64, 2.0, 10.0, 1000.0] {
        let b2 = [1.0, 0.2, 0.3 / (c + 1.0)];
        let b3 = [0.2, 1.0, -0.4 / (c + 1.0)];
        assert!(((c + 1.0) * b2[2] - 0.3).abs() < 1e-15);
        assert!(((c + 1.0) * b3[2] + 0.4).abs() < 1e-15);
        assert_eq!(b2[1], b3[0]);
        let cross_sum = b2[1] * b3[2] - b2[2] * b3[1] + b2[2] * b3[0] - b2[0] * b3[2];
        let amplitude = (c * c - 1.0).sqrt() * cross_sum;
        assert!((amplitude - 0.08 * ((c - 1.0) / (c + 1.0)).sqrt()).abs() < 1e-13);
    }
    let limit = PI.powi(3) / (2.0 * 2.0_f64.sqrt());
    println!("Logarithmic coefficient: {limit:.12}");
    println!("minus_log_damping,scaled_pairing,limit");
    for j in 2..=31 {
        let l = f64::from(j);
        println!("{l:.0},{:.12},{limit:.12}", radial((-l).exp()) / l);
    }
}
