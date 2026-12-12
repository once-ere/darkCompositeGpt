// DS-B98a. Three first exchanges with the same mass and spectra
// as the subtracted fermion inverse.
use sl2_temporal_gap_response::quadrature::gauss;
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;
use std::f64::consts::PI;

fn radial(order: usize, spectrum: &[(f64, [f64; 3])]) -> Vec<(f64, [f64; 3])> {
    gauss(order, 0.0, 1.0)
        .into_iter()
        .map(|(u, w)| {
            let k = u / (1.0 - u);
            let k2 = k * k;
            let jac = w * k.powi(3) / ((1.0 - u).powi(2) * 2.0 * PI.powi(3));
            (
                k,
                std::array::from_fn(|i| {
                    jac * spectrum
                        .iter()
                        .map(|(nu, ms)| ms[i] / (k2 + nu))
                        .sum::<f64>()
                }),
            )
        })
        .collect()
}

// Rows correspond to amplitude, phase and vector exchange. Columns
// are the spatial Dirac trace, the Ward trace along Q, and the
// spatial bivector coefficient along gamma_4 gamma_1.
fn projections(s: f64, radial: &[(f64, [f64; 3])], angles: &[(f64, f64)]) -> [[f64; 3]; 3] {
    let p = s.sqrt();
    let m = REFERENCE.mass_squared.sqrt();
    let mut out = [[0.0; 3]; 3];
    for &(k, mass) in radial {
        let k2 = k * k;
        let d0 = k2 + REFERENCE.mass_squared;
        for &(angle, w) in angles {
            let (sn, cs) = angle.sin_cos();
            let t = cs * cs;
            let ap = sn * sn / 3.0;
            let d = (REFERENCE.mass_squared + (k * cs - p).powi(2) + k2 * sn * sn)
                * (REFERENCE.mass_squared + (k * cs + p).powi(2) + k2 * sn * sn);
            let dd = s * (2.0 * d0 + s - 4.0 * k2 * t);

            // The Pauli trace is absent at zero transfer; for the
            // odd traces subtract at the integrand level.
            for (mu, (a, sign)) in [(ap, -1.0), (t, 1.0)].into_iter().enumerate() {
                let factor = w * sn * sn;
                let y0 = d0 - 2.0 * k2 * a;
                let pair = (sign * s - y0 * dd / d0.powi(2)) / d;
                let h = 1.0 + 2.0 * a;
                let v0 = d0 * h - 6.0 * k2 * a;
                let gauge = (sign * s * h - v0 * dd / d0.powi(2)) / d;
                out[0][mu] += factor * mass[0] * pair;
                out[1][mu] += factor * mass[1] * pair;
                out[2][mu] += factor * mass[2] * gauge;
            }
            let e = 2.0 * m * p * w * sn * sn / d;
            out[0][2] += e * mass[0];
            out[1][2] -= e * mass[1];
            out[2][2] += e * mass[2] * (1.0 - 4.0 * t) / 3.0;
        }
    }
    out
}
fn main() {
    let n = radial(160, &REFERENCE.quadrature(192));
    let a = gauss(110, 0.0, PI / 2.0);
    let nc = radial(92, &REFERENCE.quadrature(96));
    let ac = gauss(72, 0.0, PI / 2.0);
    for (s, ward) in [
        (1.0, -0.177873351666),
        (4.0, -0.335271709780),
        (16.0, -0.544189005989),
    ] {
        let v = projections(s, &n, &a);
        let c = projections(s, &nc, &ac);
        assert!(v
            .iter()
            .flatten()
            .zip(c.iter().flatten())
            .all(|(x, y)| (x - y).abs() < 2e-7));
        let total: [f64; 3] = std::array::from_fn(|i| v.iter().map(|row| row[i]).sum());
        assert!((total[1] - ward).abs() < 1e-7);
        println!(
            "p_squared={s} channel_projections={v:.12?} total={total:.12?} dirac_transverse={:.12}",
            total[0] - total[1]
        );
    }
    println!("p_squared,dirac_transverse,bivector_transverse,ward_trace");
    for j in 0..=60 {
        let s = 0.01 * 1600.0_f64.powf(f64::from(j) / 60.0);
        let v = projections(s, &n, &a);
        let t: [f64; 3] = std::array::from_fn(|i| v.iter().map(|r| r[i]).sum());
        println!("{s:.10},{:.12},{:.12},{:.12}", t[0] - t[1], t[2], t[1]);
    }
}
