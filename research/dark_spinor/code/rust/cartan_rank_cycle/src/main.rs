use std::f64::consts::PI;

fn coefficients(x: f64, y: f64, z: f64) -> [f64; 3] {
    [1.0 + y * z, 1.0 + x * z, 1.0 + x * y]
}
fn constraints(x: f64, y: f64, z: f64) -> (f64, f64) {
    (
        x + y + z + x * y * z,
        coefficients(x, y, z).into_iter().product(),
    )
}

fn main() {
    // Normalization A=6 and B=diag(1,y,-1). Then (g, det C)
    // are simultaneous smooth coordinates transverse to the singular set.
    let y = 1.2;
    let (g, det) = constraints(1.0, y, -1.0);
    let c = coefficients(1.0, y, -1.0);
    assert!(g.abs() < 1e-15 && det == 0.0 && c[1] == 0.0);
    assert!(c[0].abs() > 0.1 && c[2].abs() > 0.1);
    let grad_g = [1.0 - y, 1.0 + y];
    let grad_det = [-(1.0 - y * y), 1.0 - y * y];
    let jac = grad_g[0] * grad_det[1] - grad_g[1] * grad_det[0];
    assert!((jac - 2.0 * (1.0 - y * y)).abs() < 5e-16 && jac.abs() > 0.1);
    println!("DS-G99v rank_two_witness={c:?} chart_jacobian={jac:.12}");
    for (x, y) in [(0.9_f64, 1.2_f64), (1.02, 1.05), (1.1, 1.2), (1.0, 1.2)] {
        let z = -(x + y) / (1.0 + x * y);
        let (g, det) = constraints(x, y, z);
        let product = (1.0 - x * x) * (1.0 - y * y) / (1.0 + x * y);
        assert!(g.abs() < 5e-16 && (det - product).abs() < 5e-16);
    }

    // Universal positive amplitude from the smallest singular direction
    // on a normalized chart. Other amplitudes are smooth and bounded.
    let alpha: f64 = 0.7;
    let s1: f64 = 0.1;
    println!("epsilon,soft_integral,scaled_log,finite_d_complement_bound");
    for epsilon in [1e-2_f64, 1e-4, 1e-6, 1e-8, 1e-10, 1e-12] {
        let integral = 2.0 / alpha * (alpha * s1 / (2.0 * epsilon)).asinh();
        let scaled = integral / epsilon.recip().ln();
        // erfc(X) <= exp(-X^2)/(sqrt(pi)*X). X=alpha*d0/(2 sqrt(eps)).
        let x = alpha * 0.2 / (2.0 * epsilon.sqrt());
        let complement = (-x * x).exp() / (PI.sqrt() * x);
        if epsilon <= 1e-10 {
            assert!((scaled - 2.0 / alpha).abs() < 0.4);
        }
        println!("{epsilon:.4e},{integral:.12},{scaled:.12},{complement:.4e}");
    }
}
