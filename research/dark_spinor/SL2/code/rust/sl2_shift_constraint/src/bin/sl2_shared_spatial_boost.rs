// DS-G98p. Two independent coframe shape integrals suppress the
// Haar tail of a shared spatial link. Replay the frozen-angle example.
use std::f64::consts::PI;

// At the angular example, the rotation rows of the two incident faces
// are (+/-(C+1)e_3,e_1,e_2). The three Gram eigenvalues are
// 2, (C+1)^2+1, (C+1)^2+1, independently of the sign.
fn normal_jacobian(c: f64) -> f64 {
    2.0_f64.sqrt() * ((c + 1.0).powi(2) + 1.0)
}

// C0^2 times the tail over C >= C0. Substitute u=C0/C so the
// integrand has no growing integration range as C0 increases.
fn scaled_tail(c0: f64, n: u32) -> f64 {
    let step = 1.0 / f64::from(n);
    let leading = PI.powi(6) / 8.0;
    let mut integral = 0.0;
    for j in 0..n {
        let u = (f64::from(j) + 0.5) * step;
        let t = u / c0;
        let density = ((1.0 - t) * (1.0 + t)).sqrt();
        integral += u * density / (1.0 + 2.0 * t + 2.0 * t * t).powi(2);
    }
    leading * step * integral
}

fn main() {
    let asymptote = PI.powi(6) / 16.0;
    println!("J_at_C_2={:.12}", normal_jacobian(2.0));
    println!("scaled_tail_limit={asymptote:.12}");
    println!("C0,scaled_tail,limit");
    for j in 1..=20 {
        let c0 = 2.0_f64.powi(j);
        let fine = scaled_tail(c0, 262_144);
        let coarse = scaled_tail(c0, 65_536);
        assert!((fine - coarse).abs() < 1e-7);
        println!("{c0:.0},{fine:.12},{asymptote:.12}");
    }
}
