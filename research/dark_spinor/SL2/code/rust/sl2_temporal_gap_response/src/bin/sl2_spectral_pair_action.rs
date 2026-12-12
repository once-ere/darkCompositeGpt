// DS-B98d. Verify the O(2)-invariant Hessian matching by a
// three-site polynomial action and continuum spectral target values.
use sl2_temporal_gap_response::quadrature::gauss;
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;
use std::f64::consts::PI;
type Weights = (f64, [f64; 3]);

fn inverses(s: f64, masses: &[Weights], x: &[(f64, f64)]) -> ([f64; 2], [f64; 2]) {
    let m2 = REFERENCE.mass_squared;
    let l2 = 32.0_f64.powi(2);
    let j = x
        .iter()
        .map(|&(x, w)| {
            let d = m2 + x * (1.0 - x) * s;
            w * (l2 * l2 / (d * (d + 2.0 * l2))).ln_1p()
        })
        .sum::<f64>()
        / (16.0 * PI * PI);
    let target = std::array::from_fn(|i| {
        if i == 1 && s == 0.0 {
            return 0.0;
        }
        1.0 / masses
            .iter()
            .filter(|(_, m)| m[i] != 0.0)
            .map(|(nu, m)| m[i] / (nu + s))
            .sum::<f64>()
    });
    ([2.0 * (s + 4.0 * m2) * j, 2.0 * s * j], target)
}

// A circulant three-site kernel with eigenvalues k0 on constants
// and k1 on the two-dimensional mean-zero subspace.
fn quadratic(x: [f64; 3], k: [f64; 2]) -> f64 {
    let mean = x.iter().sum::<f64>() / 3.0;
    3.0 * k[0] * mean.powi(2) + k[1] * x.iter().map(|v| (v - mean).powi(2)).sum::<f64>()
}

fn correction(sigma: [f64; 3], pi: [f64; 3], z: [f64; 2], r: [f64; 2]) -> f64 {
    let chi = std::array::from_fn(|j| sigma[j] * sigma[j] + pi[j] * pi[j] - REFERENCE.mass_squared);
    (quadratic(sigma, z) + quadratic(pi, z)) / 2.0
        + quadratic(chi, r) / (8.0 * REFERENCE.mass_squared)
}

fn main() {
    let mass = REFERENCE.quadrature(192);
    let x = gauss(128, 0.0, 1.0);
    let (b0, t0) = inverses(0.0, &mass, &x);
    let (b1, t1) = inverses(3.0, &mass, &x);
    let z = [0.0, t1[1] - b1[1]];
    let r = [t0[0] - b0[0], t1[0] - b1[0] - z[1]];

    // The directional correction is quartic in the amplitude t.
    // Evaluations at ±1 and ±2 isolate its second derivative exactly
    // in arithmetic before rounding.
    let u = [0.7, -0.1, 0.2];
    let v = [-0.3, 0.4, -0.2];
    let energy = |t: f64| {
        correction(
            u.map(|x| REFERENCE.mass_squared.sqrt() + t * x),
            v.map(|y| t * y),
            z,
            r,
        )
    };
    let e0 = energy(0.0);
    let d2 = (16.0 * (energy(1.0) + energy(-1.0) - 2.0 * e0)
        - (energy(2.0) + energy(-2.0) - 2.0 * e0))
        / 12.0;
    let actual = d2 + quadratic(u, [b0[0], b1[0]]) + quadratic(v, [b0[1], b1[1]]);
    let expected = quadratic(u, [t0[0], t1[0]]) + quadratic(v, [t0[1], t1[1]]);
    assert!((actual - expected).abs() < 1e-12);
    let spin = correction(
        std::array::from_fn(|i| 0.6 * u[i] - 0.8 * v[i]),
        std::array::from_fn(|i| 0.8 * u[i] + 0.6 * v[i]),
        z,
        r,
    );
    assert!((spin - correction(u, v, z, r)).abs() < 1e-13);
    println!("target_inverses_at_0={t0:.12?} at_3={t1:.12?}");
    println!("quadratic_corrections_Z_and_R={z:.12?} {r:.12?} directional_hessian={actual:.12}");
    println!("s,amplitude_target,phase_target,kinetic_correction,radial_correction");
    for j in 0..=60 {
        let s = f64::from(j) / 4.0;
        let (b, t) = inverses(s, &mass, &x);
        let z = t[1] - b[1];
        println!(
            "{s:.6},{:.12},{:.12},{z:.12},{:.12}",
            t[0],
            t[1],
            t[0] - b[0] - z
        );
    }
}
