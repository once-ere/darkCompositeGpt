//! DS-G98j. Bounded lapse tests whose pairings with the radial
//! cutoff limit grow without bound. Gaussian tests give closed values.

/// Divide the curvature test by the common positive Gaussian constant
/// (2 pi)^(3/2). Scaling the test in the lapse curvature by n multiplies
/// the measure by n^3 and the cosmological parameter by n.
fn gaussian_pairing(n: f64, c: f64) -> [f64; 2] {
    let theta = c * n;
    let denom = (1.0 + theta * theta).powi(2);
    [
        n.powi(3) / denom,
        -n.powi(3) * (3.0 * theta + theta.powi(3)) / (2.0 * denom),
    ]
}

/// Check the imaginary coefficient with the real integral obtained
/// from the imaginary error function representation. The mesh resolves
/// the endpoint layer of the test at the tabulated finite theta values.
fn sine_integral(theta: f64) -> f64 {
    let n = 65_536;
    let step = 1.0 / f64::from(n);
    let sum = (0..n)
        .map(|j| {
            let t = (f64::from(j) + 0.5) * step;
            (1.0 + theta * theta * (1.0 - t * t)).powf(-2.5)
        })
        .sum::<f64>();
    -1.5 * theta * step * sum
}

fn main() {
    for c in [0.0_f64, 0.25, 1.0, -1.0] {
        for n in [1.0_f64, 2.0, 4.0, 8.0] {
            let p = gaussian_pairing(n, c);
            assert!((p[1] / n.powi(3) - sine_integral(c * n)).abs() < 1e-6);
            println!("scale {n:2}, cosmological coefficient {c:5}: {p:.12?}");
        }
    }
    println!("test_scale,zero_cosmological_scaled,coupled_imaginary_scaled,limit");
    for i in 0..=8 {
        let n = 2.0_f64.powi(i);
        let uncoupled = gaussian_pairing(n, 0.0);
        let coupled = gaussian_pairing(n, 1.0);
        println!(
            "{n:.0},{:.12},{:.12},0.5",
            uncoupled[0] / n.powi(3),
            -coupled[1] / n.powi(2)
        );
    }
}
