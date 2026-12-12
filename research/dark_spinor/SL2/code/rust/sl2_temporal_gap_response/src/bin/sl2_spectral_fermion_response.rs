// DS-B99s. First exchange with the prescribed transverse spectral
// covariance, subtracted at zero external momentum.
use sl2_temporal_gap_response::quadrature::gauss;
use std::f64::consts::PI;

const M2: f64 = 0.25;
const C: f64 = 0.01;

// The spectral logarithm and its jump are the closed timelike vector
// loop of DS-B99q. Compactify log mass with ell=(u/(1-u))^2.
fn spectrum(order: usize) -> Vec<(f64, f64)> {
    gauss(order, 0.0, 1.0)
        .into_iter()
        .map(|(u, w)| {
            let ell = (u / (1.0 - u)).powi(2);
            let beta = (-(-ell).exp_m1()).sqrt();
            let k = beta - beta.powi(3) / 3.0;
            let d = (-16.0 / 9.0 + 2.0 * beta * beta / 3.0 + k * (ell + 2.0 * beta.ln_1p()))
                / (8.0 * PI * PI);
            let vi = k / (8.0 * PI);
            let v = w * 2.0 * u / (1.0 - u).powi(3) * vi / (PI * ((C - d).powi(2) + vi * vi));
            (4.0 * M2 * ell.exp(), v)
        })
        .collect()
}

// The first two terms of the vector numerator use a massive photon.
// The longitudinal subtraction also uses 1/[k^2(k^2+nu)]. Its mass
// parameter averages from zero to nu. Integrate that average exactly.
fn kernels(s: f64, nu: f64, x: f64) -> (f64, f64) {
    let z = 1.0 - x;
    let d = z * M2;
    let q = x * z * s;
    let f = x * nu;
    let l = (q / (d + f)).ln_1p();
    let (average_log, average_ratio) = if f == 0.0 {
        (l, q / (d + q))
    } else {
        (
            l + ((d + q) * (f / (d + q)).ln_1p() - d * (f / d).ln_1p()) / f,
            q / f * (f / (d + q)).ln_1p(),
        )
    };
    (
        (2.0 - 3.0 * x) * l - x * average_log + 2.0 * z * average_ratio,
        -3.0 * l,
    )
}

// Return N(A-1) and N(B/m-1). The integration over the massless atom
// is retained as a separate check on the Landau projector algebra.
fn response(s: f64, masses: &[(f64, f64)], parameters: &[(f64, f64)]) -> [f64; 2] {
    let mut result = [0.0; 2];
    for (nu, rho) in std::iter::once((0.0, 1.0 / C)).chain(masses.iter().copied()) {
        if !nu.is_finite() {
            continue;
        }
        for &(x, w) in parameters {
            let (a, b) = kernels(s, nu, x);
            result[0] += rho * w * a;
            result[1] += rho * w * b;
        }
    }
    result.map(|item| item / (16.0 * PI * PI))
}

fn main() {
    let masses = spectrum(192);
    let masses_check = spectrum(96);
    let x = gauss(160, 0.0, 1.0);
    let x_check = gauss(80, 0.0, 1.0);
    for s in [0.0, 1.0, 4.0, 16.0] {
        let value = response(s, &masses, &x);
        let check = response(s, &masses_check, &x_check);
        assert!(value.iter().zip(check).all(|(a, b)| (a - b).abs() < 2e-7));
        let atom = response(s, &[], &x);
        assert!(atom[0].abs() < 2e-13);
        println!("s={s} normalized_vector={:.12} normalized_mass={:.12} massless_vector={:.3e} massless_mass={:.12}",
            value[0], value[1], atom[0], atom[1]);
    }
    // Contract the Ward construction at two noncollinear external
    // momenta. Values here use N=10 only for this algebraic check.
    let p: [f64; 4] = [0.4, -0.6, 0.2, 0.5];
    let pp: [f64; 4] = [-0.9, 0.3, 0.7, 0.1];
    let norm2 = |v: [f64; 4]| v.iter().map(|q| q * q).sum::<f64>();
    let (s, sp) = (norm2(p), norm2(pp));
    let (r, rp) = (response(s, &masses, &x), response(sp, &masses, &x));
    let (a, ap) = (1.0 + r[0] / 10.0, 1.0 + rp[0] / 10.0);
    let (b, bp) = (
        M2.sqrt() * (1.0 + r[1] / 10.0),
        M2.sqrt() * (1.0 + rp[1] / 10.0),
    );
    let q_dot_sum: f64 = p.into_iter().zip(pp).map(|(r, l)| (l - r) * (l + r)).sum();
    let mut error = (q_dot_sum * (bp - b) / (sp - s) - (bp - b)).abs();
    for (r, l) in p.into_iter().zip(pp) {
        let contraction =
            0.5 * (ap + a) * (l - r) + 0.5 * q_dot_sum * (ap - a) / (sp - s) * (l + r);
        error = error.max((contraction - (ap * l - a * r)).abs());
    }
    assert!(error < 1e-13);
    println!("ward_contraction_error={error:.3e}");
    println!("s,normalized_vector,normalized_mass");
    for j in 0..=64 {
        let s = 0.01 * 1e4_f64.powf(f64::from(j) / 64.0);
        let [a, b] = response(s, &masses, &x);
        println!("{s:.9},{a:.12},{b:.12}");
    }
}
