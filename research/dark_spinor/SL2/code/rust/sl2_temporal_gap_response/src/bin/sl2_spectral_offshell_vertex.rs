// DS-B99t. First off-shell current vertex with the prescribed positive
// transverse covariance. Compare its two Dirac traces in symmetric kinematics.
use sl2_temporal_gap_response::quadrature::gauss;
use std::f64::consts::PI;

const M2: f64 = 0.25;
const SLOPE: f64 = 0.01;

// The positive spectral atom is included separately in the covariance.
// Use the logarithmic continuum density of DS-B99q.
fn cut(n: usize) -> Vec<(f64, f64)> {
    gauss(n, 0.0, 1.0)
        .into_iter()
        .map(|(v, w)| {
            let l = (v / (1.0 - v)).powi(2);
            let beta = (-(-l).exp_m1()).sqrt();
            let j = beta - beta.powi(3) / 3.0;
            let re = (-16.0 / 9.0 + 2.0 * beta * beta / 3.0 + j * (l + 2.0 * beta.ln_1p()))
                / (8.0 * PI * PI);
            let im = j / (8.0 * PI);
            let jac = 2.0 * v / (1.0 - v).powi(3);
            let density = im / (PI * ((SLOPE - re).powi(2) + im * im));
            (4.0 * M2 * l.exp(), w * jac * density)
        })
        .collect()
}

// Precompute the spectral transform and radial integration weights.
// The map k=u/(1-u) covers the whole Euclidean frequency and momenta
// radially, with the angular quadrature supplied separately.
fn radial(n: usize, cut: &[(f64, f64)]) -> Vec<(f64, f64)> {
    gauss(n, 0.0, 1.0)
        .into_iter()
        .map(|(u, w)| {
            let k = u / (1.0 - u);
            let k2 = k * k;
            let cov =
                1.0 / (SLOPE * k2) + cut.iter().map(|&(nu, mass)| mass / (k2 + nu)).sum::<f64>();
            (
                k,
                w * k.powi(3) * cov / ((1.0 - u).powi(2) * 2.0 * PI.powi(3)),
            )
        })
        .collect()
}

fn traces(s: f64, radial: &[(f64, f64)], angular: &[(f64, f64)]) -> [f64; 2] {
    let p = s.sqrt();
    let mut out = [0.0; 2];
    for &(k, rw) in radial {
        let k2 = k * k;
        let d0 = k2 + M2;
        for &(theta, aw) in angular {
            let (si, t) = theta.sin_cos();
            let t2 = t * t;
            let d = (M2 + (k * t - p).powi(2) + k2 * si * si)
                * (M2 + (k * t + p).powi(2) + k2 * si * si);
            let delta_d = s * (2.0 * d0 + s - 4.0 * k2 * t2);
            for (mu, (cos2, sign)) in [(si * si / 3.0, -1.0), (t2, 1.0)].into_iter().enumerate() {
                let angle = 1.0 + 2.0 * cos2;
                let n0 = d0 * angle - 6.0 * k2 * cos2;
                // Subtract at the integrand level. This rearrangement
                // preserves the small difference when k is very large.
                let numerator = sign * s * angle - n0 * delta_d / d0.powi(2);
                out[mu] += rw * aw * si * si * numerator / d;
            }
        }
    }
    out
}

fn main() {
    let fine = radial(144, &cut(192));
    let coarse = radial(96, &cut(96));
    let angles = gauss(96, 0.0, PI / 2.0);
    let angles_check = gauss(64, 0.0, PI / 2.0);
    for s in [0.0, 1.0, 4.0, 16.0] {
        let [one, four] = traces(s, &fine, &angles);
        let [c1, c4] = traces(s, &coarse, &angles_check);
        assert!((one - c1).abs().max((four - c4).abs()) < 2e-7);
        println!(
            "p_squared={s} dirac1={one:.12} dirac4={four:.12} extra_transverse={:.12}",
            one - four
        );
    }
    println!("p_squared,perpendicular_trace,ward_trace,transverse_remainder");
    for i in 0..=64 {
        let s = 0.01 * 1600.0_f64.powf(f64::from(i) / 64.0);
        let [one, four] = traces(s, &fine, &angles);
        println!("{s:.10},{one:.12},{four:.12},{:.12}", one - four);
    }
}
