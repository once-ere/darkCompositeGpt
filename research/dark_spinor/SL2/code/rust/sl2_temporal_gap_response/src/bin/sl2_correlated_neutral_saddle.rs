//! Determinant-coupled homogeneous neutral saddle in a two-lapse benchmark.

use std::f64::consts::TAU;

/// Group the three spatial momentum indices by squared integer radius
/// and precompute the free squared Dirac spectrum at the given lapse.
fn eigenvalues(cut: i32, lapse: f64) -> Vec<(f64, f64)> {
    let mut multiplicity = vec![0_u32; (3 * cut * cut + 1) as usize];
    for i in -cut..=cut {
        for j in -cut..=cut {
            for k in -cut..=cut {
                multiplicity[(i * i + j * j + k * k) as usize] += 1;
            }
        }
    }
    let mut terms = Vec::new();
    for n in -cut..=cut {
        for (r, &counts) in multiplicity.iter().enumerate() {
            if counts > 0 {
                let eigenvalue = TAU.powi(2) * ((f64::from(n) / lapse).powi(2) + r as f64);
                terms.push((eigenvalue, f64::from(counts)));
            }
        }
    }
    terms
}

/// Combined log determinant and its mass-square derivative. The
/// factor two is four Dirac components times one half.
fn determinant(x: f64, spectrum: &[(f64, f64)]) -> [f64; 2] {
    let a: f64 = 6.25;
    let mut out = [0.0; 2];
    for &(eigenvalue, count) in spectrum {
        let t = 0.49 + x + eigenvalue;
        let d = [t, t + a, t + 2.0 * a, t + 3.0 * a];
        let deficit = a.powi(3) * (2.0 * t + 3.0 * a) / (d[1].powi(3) * d[3]);
        out[0] += 2.0 * count * (-deficit).ln_1p();
        out[1] += 12.0 * count * a.powi(3) / d.into_iter().product::<f64>();
    }
    out
}

/// Combine determinant and geometric volume weights before computing
/// the effective potential and its derivative in x = Delta^2.
fn potential(x: f64, g: f64, one: &[(f64, f64)], two: &[(f64, f64)]) -> [f64; 2] {
    let a = determinant(x, one);
    let b = determinant(x, two);
    let rate = (4.0 * g).recip();
    let q = a[0] - rate * x;
    let r = b[0] - 2.0 * rate * x;
    let p = 1.0 / (1.0 + (r - q).exp());
    let max = q.max(r);
    [
        -(max + ((q - max).exp() + (r - max).exp()).ln() - 2.0_f64.ln()),
        p * (rate - a[1]) + (1.0 - p) * (2.0 * rate - b[1]),
    ]
}

fn main() {
    for cut in [6, 10, 16] {
        let one = eigenvalues(cut, 1.0);
        let two = eigenvalues(cut, 2.0);
        let a = determinant(0.0, &one);
        let b = determinant(0.0, &two);
        let p = 1.0 / (1.0 + (b[0] - a[0]).exp());
        let threshold = (2.0 - p) / (4.0 * (p * a[1] + (1.0 - p) * b[1]));
        let g = 0.3;
        let mut left = 0.0;
        let mut right = 8.0;
        assert!(potential(left, g, &one, &two)[1] < 0.0);
        assert!(potential(right, g, &one, &two)[1] > 0.0);
        // Bisect a sign change of the derivative in the positive branch.
        for _ in 0..48 {
            let mid = (left + right) / 2.0;
            if potential(mid, g, &one, &two)[1] < 0.0 {
                left = mid;
            } else {
                right = mid;
            }
        }
        let x = (left + right) / 2.0;
        let change = potential(x, g, &one, &two)[0] - potential(0.0, g, &one, &two)[0];
        assert!(change < 0.0);
        println!("cut={cut}: onset bound Gc={threshold:.12}, Delta={:.12}, potential change={change:.12}", x.sqrt());
    }
}
