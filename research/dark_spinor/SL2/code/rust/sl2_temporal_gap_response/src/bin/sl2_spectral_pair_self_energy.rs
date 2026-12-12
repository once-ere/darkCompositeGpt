// DS-B99z. Scalar and phase exchanges from one matched positive
// spectrum, with the transverse exchange included in the same inverse.
use sl2_temporal_gap_response::quadrature::gauss;
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;
use std::f64::consts::PI;

fn exchanges(s: f64, nodes: &[(f64, [f64; 3])], xnodes: &[(f64, f64)]) -> [[f64; 2]; 3] {
    let mut out = [[0.0; 2]; 3];
    for &(nu, weights) in nodes {
        // The Taylor-subtracted response kernel vanishes at infinite
        // mass. Nodes above floating-point range only enter total mass.
        if !nu.is_finite() {
            continue;
        }
        for &(x, w) in xnodes {
            let z = 1.0 - x;
            let d = z * REFERENCE.mass_squared;
            let q = x * z * s;
            let f = x * nu;
            let l = (q / (d + f)).ln_1p();
            // Scalar and pseudoscalar have the same vector contribution
            // and opposite mass contributions in the Euclidean inverse.
            out[0][0] -= w * weights[0] * x * l;
            out[0][1] += w * weights[0] * l;
            out[1][0] -= w * weights[1] * x * l;
            out[1][1] -= w * weights[1] * l;
            // Use the analytic Feynman-parameter average of the
            // longitudinal term of the internal transverse projector.
            let (la, ra) = if f == 0.0 {
                (l, q / (d + q))
            } else {
                (
                    l + ((d + q) * (f / (d + q)).ln_1p() - d * (f / d).ln_1p()) / f,
                    q / f * (f / (d + q)).ln_1p(),
                )
            };
            out[2][0] += w * weights[2] * ((2.0 - 3.0 * x) * l - x * la + 2.0 * z * ra);
            out[2][1] -= 3.0 * w * weights[2] * l;
        }
    }
    out.map(|r| r.map(|v| v / (16.0 * PI * PI)))
}

fn main() {
    let mass = REFERENCE.quadrature(192);
    let check = REFERENCE.quadrature(96);
    let x = gauss(160, 0.0, 1.0);
    let xc = gauss(80, 0.0, 1.0);
    let sums: [f64; 3] = std::array::from_fn(|i| mass.iter().map(|(_, w)| w[i]).sum());
    println!("spectral_masses={sums:.12?}");
    println!(
        "log_slopes_ab={:.12?}",
        [
            -(sums[0] + sums[1]) / (32.0 * PI * PI),
            (sums[0] - sums[1] - 3.0 * sums[2]) / (16.0 * PI * PI)
        ]
    );
    for s in [1.0, 4.0, 16.0] {
        let v = exchanges(s, &mass, &x);
        let coarse = exchanges(s, &check, &xc);
        assert!(v
            .iter()
            .flatten()
            .zip(coarse.iter().flatten())
            .all(|(a, b)| (a - b).abs() < 2e-7));
        let total: [f64; 2] = std::array::from_fn(|i| v.iter().map(|row| row[i]).sum());
        println!("s={s} amplitude_phase_vector={v:.12?} total={total:.12?}");
    }
    println!("s,amplitude_mass,phase_mass,vector_mass,total_mass");
    for j in 0..=60 {
        let s = 0.01 * 1e4_f64.powf(f64::from(j) / 60.0);
        let v = exchanges(s, &mass, &x);
        println!(
            "{s:.10},{:.12},{:.12},{:.12},{:.12}",
            v[0][1],
            v[1][1],
            v[2][1],
            v.iter().map(|r| r[1]).sum::<f64>()
        );
    }
}
