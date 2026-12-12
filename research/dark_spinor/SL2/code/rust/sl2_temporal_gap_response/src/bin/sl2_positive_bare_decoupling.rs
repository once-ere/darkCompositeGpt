// DS-B99y. Projected saddle with independent axial matching and fixed
// positive scalar and vector kinetic coefficients before subtraction.
use sl2_temporal_gap_response::quadrature::gauss;
use std::f64::consts::PI;
const M2: f64 = 0.25;

fn radial_logs(s: f64, lambda: f64, nodes: &[(f64, f64)]) -> (f64, f64) {
    let (mut j, mut jt) = (0.0, 0.0);
    let l2 = lambda * lambda;
    for &(x, w) in nodes {
        let t = x * (1.0 - x);
        let d = M2 + t * s;
        // This form avoids cancellation at large momentum.
        let i2 = (l2 * l2 / (d * (d + 2.0 * l2))).ln_1p() / (16.0 * PI * PI);
        j += w * i2;
        jt += w * t * i2;
    }
    (j, jt)
}

// First off-shell gauge exchange at P'=p e4 and P=-p e4. The trace
// difference isolates the transverse part beyond its Ward contraction.
fn transverse(p2: f64, lambda: Option<f64>, order: usize) -> f64 {
    let theta = gauss(order, 0.0, PI / 2.0);
    let xnodes = gauss(order, 0.0, 1.0);
    let mut sum = 0.0;
    for (u, w) in gauss(order, 0.0, 1.0) {
        let k = u / (1.0 - u);
        let k2 = k * k;
        let cov = lambda.map_or(1.0 / k2, |l| {
            let (_, jt) = radial_logs(k2, l, &xnodes);
            1.0 / (k2 * (1.0 + 8.0 * jt))
        });
        let d0 = k2 + M2;
        for &(a, v) in &theta {
            let (sin, cos) = a.sin_cos();
            let cs = cos * cos;
            let dd = p2 * (2.0 * d0 + p2 - 4.0 * k2 * cs);
            let den = (d0 + p2).powi(2) - 4.0 * k2 * p2 * cs;
            let perp = sin * sin / 3.0;
            let parallel = cs;
            let n0diff = (2.0 * d0 - 6.0 * k2) * (perp - parallel);
            let ddiff = -p2 * (2.0 + 2.0 * (perp + parallel));
            let ff = (ddiff - n0diff * dd / d0.powi(2)) / den;
            sum +=
                w * v * k.powi(3) * cov * sin * sin * ff / ((1.0 - u).powi(2) * 2.0 * PI.powi(3));
        }
    }
    sum
}

fn main() {
    let nodes = gauss(160, 0.0, 1.0);
    let limit = transverse(1.0, None, 128);
    assert!((limit - transverse(1.0, None, 80)).abs() < 1e-11);
    println!("kinematic benchmark for unit massless exchange={limit:.12}");
    println!("log10_Lambda,sigma_canonical_inverse,phase_canonical_inverse,vector_canonical_inverse,off_shell_trace,scaled_off_shell_trace");
    for n in [1, 2, 3, 4, 6, 8, 10, 12, 16, 20, 32] {
        let lambda = 10.0_f64.powi(n);
        let ell = (lambda * lambda / M2).ln() / (16.0 * PI * PI);
        let (j, jt) = radial_logs(1.0, lambda, &nodes);
        // Bare pair kinetic coefficient and bare Maxwell inverse
        // coefficient are each one in this numerical example.
        let sigma = (1.0 + 2.0 * (1.0 + 4.0 * M2) * j) / (2.0 * ell);
        let phase = (1.0 + 2.0 * j) / (2.0 * ell);
        let vector = (1.0 + 8.0 * jt) / (4.0 * ell / 3.0);
        let trace = transverse(1.0, Some(lambda), 128);
        assert!((trace - transverse(1.0, Some(lambda), 80)).abs() < 2e-8);
        println!(
            "{n},{sigma:.12},{phase:.12},{vector:.12},{trace:.12},{:.12}",
            trace * 4.0 * ell / 3.0
        );
    }
}
