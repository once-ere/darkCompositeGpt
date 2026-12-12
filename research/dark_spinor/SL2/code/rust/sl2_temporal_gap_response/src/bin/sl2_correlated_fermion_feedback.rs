//! Determinant feedback in a two-lapse mixture at fixed Pauli–Villars scale.

use std::f64::consts::TAU;

/// Evaluate the log weight and both derivatives with respect to a
/// constant temporal source. Factoring the mass differences avoids
/// subtracting four nearly equal logarithms at high loop momentum.
fn derivatives(cut: i32, lapse: f64, current: f64) -> [f64; 3] {
    let a: f64 = 6.25;
    let mut sum = [0.0; 3];
    for n0 in -cut..=cut {
        let p = TAU * f64::from(n0) + current;
        let u1 = 2.0 * p / lapse.powi(2);
        let u2 = 2.0 / lapse.powi(2);
        for n1 in -cut..=cut {
            for n2 in -cut..=cut {
                for n3 in -cut..=cut {
                    let r2 = TAU.powi(2) * f64::from(n1 * n1 + n2 * n2 + n3 * n3);
                    let x = 0.49 + (p / lapse).powi(2) + r2;
                    let d = [x, x + a, x + 2.0 * a, x + 3.0 * a];
                    let deficit = a.powi(3) * (2.0 * x + 3.0 * a) / (d[1].powi(3) * d[3]);
                    let diff1 = 6.0 * a.powi(3) / d.into_iter().product::<f64>();
                    let diff2 = diff1 * d.into_iter().map(f64::recip).sum::<f64>();
                    sum[0] += 2.0 * (-deficit).ln_1p();
                    sum[1] += 2.0 * u1 * diff1;
                    sum[2] += 2.0 * (u2 * diff1 - u1 * u1 * diff2);
                }
            }
        }
    }
    sum
}

/// Scalar spinor propagator and derivative at external momentum
/// (0.6,0.2,-0.3,0.4). The same current shifts the initial time momentum.
fn scalar(lapse: f64, current: f64) -> (f64, f64) {
    let momentum = (0.6 + current) / lapse;
    let denom = 0.49 + momentum.powi(2) + 0.29;
    (0.7 / denom, -1.4 * momentum / (lapse * denom * denom))
}

fn main() {
    for cut in [6, 10, 14] {
        let j = 0.8;
        let a = derivatives(cut, 1.0, j);
        let b = derivatives(cut, 2.0, j);
        // One determinant flavor and an equal prior probability.
        let w = 1.0 / (1.0 + (b[0] - a[0]).exp());
        let variance = w * (1.0 - w) * (a[1] - b[1]).powi(2);
        let full_screen = -(w * a[2] + (1.0 - w) * b[2] + variance);
        let s = scalar(1.0, j);
        let t = scalar(2.0, j);
        let connected = w * (1.0 - w) * (s.0 - t.0) * (a[1] - b[1]);
        let derivative = w * s.1 + (1.0 - w) * t.1 + connected;
        println!("cut={cut}: P(lapse=1)={w:.12}, screening={full_screen:.12}, score variance={variance:.12}");
        println!("  scalar derivative={derivative:.12}, score term={connected:.12}");
        // Central difference of the normalized expectation checks the
        // covariance term independently from its algebraic expression.
        let observable = |current| {
            let x = derivatives(cut, 1.0, current)[0];
            let y = derivatives(cut, 2.0, current)[0];
            let prob = 1.0 / (1.0 + (y - x).exp());
            prob * scalar(1.0, current).0 + (1.0 - prob) * scalar(2.0, current).0
        };
        let step = 1e-4;
        let finite = (observable(j + step) - observable(j - step)) / (2.0 * step);
        assert!((derivative - finite).abs() < 1e-7);
    }
}
