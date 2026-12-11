use std::f64::consts::PI;

const MU: f64 = 0.5;
const CHARGE_SQUARED: f64 = 0.15;

fn radial_midpoints(panels: usize, cutoff: Option<f64>) -> impl Iterator<Item = (f64, f64)> {
    let width = cutoff.map_or(1.0, |k| k / (1.0 + k)) / panels as f64;
    (0..panels).map(move |i| {
        let x = (i as f64 + 0.5) * width;
        (x / (1.0 - x), width / (1.0 - x).powi(2))
    })
}

fn gap_equation(delta: f64, panels: usize, cutoff: Option<f64>) -> f64 {
    radial_midpoints(panels, cutoff)
        .map(|(k, weight)| {
            let eps = k * k / 2.0;
            let e = (eps - MU).hypot(delta);
            // k^2(1/E - 1/epsilon) written without cancellation at infinity.
            weight * (2.0 * eps * MU - MU * MU - delta * delta) / (e * (eps + e))
        })
        .sum::<f64>()
        / (2.0 * PI * PI)
}

fn solve_gap(panels: usize, cutoff: Option<f64>) -> f64 {
    let (mut lower, mut upper) = (0.25, 0.75);
    assert!(gap_equation(lower, panels, cutoff) > 0.0);
    assert!(gap_equation(upper, panels, cutoff) < 0.0);
    for _ in 0..48 {
        let trial = (lower + upper) / 2.0;
        if gap_equation(trial, panels, cutoff) > 0.0 {
            lower = trial;
        } else {
            upper = trial;
        }
    }
    (lower + upper) / 2.0
}

// Curl signs for Pauli indices 1 (amplitude), 2 (phase), 3 (density).
const EPSILON: [[[f64; 3]; 3]; 3] = [
    [[0., 0., 0.], [0., 0., 1.], [0., -1., 0.]],
    [[0., 0., -1.], [0., 0., 0.], [1., 0., 0.]],
    [[0., 1., 0.], [-1., 0., 0.], [0., 0., 0.]],
];

struct Response {
    pair: [[f64; 2]; 2],
    induced: [f64; 2],
    ring: f64,
    conserving: f64,
    screened: f64,
}

fn response(
    delta: f64,
    q: f64,
    freq: f64,
    panels: usize,
    angles: usize,
    cutoff: Option<f64>,
) -> Response {
    let mut block = [[0.0; 3]; 3];
    for (k, dk) in radial_midpoints(panels, cutoff) {
        let xi = k * k / 2.0 - MU;
        let e = xi.hypot(delta);
        for angle in 0..angles {
            let u = -1.0 + (2 * angle + 1) as f64 / angles as f64;
            let average = xi + q * q / 8.0;
            let spread = k * q * u / 2.0;
            let (xm, xp) = (average - spread, average + spread);
            let em = xm.hypot(delta);
            let ep = xp.hypot(delta);
            let total = em + ep;
            let den = total * total + freq * freq;
            let a = [delta / em, 0., xm / em];
            let b = [delta / ep, 0., xp / ep];
            let d = a[0] * b[0] + a[2] * b[2];
            let norm_delta = (a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2);
            let pair_shift = if xm.min(xp).min(xi) > 0.0 {
                q * q / 4.0 + delta * delta * (1.0 / (em + xm) + 1.0 / (ep + xp) - 2.0 / (e + xi))
            } else {
                total - 2.0 * e
            };
            let weight = k * k * dk / (2.0 * PI * PI * angles as f64);
            for i in 0..3 {
                for j in 0..3 {
                    let antisym =
                        EPSILON[i][j][0] * (a[0] + b[0]) + EPSILON[i][j][2] * (a[2] + b[2]);
                    let value = if i == j && i < 2 {
                        // 1/E-R_ii, with the 1/k^2 tail subtracted pointwise.
                        let missing = norm_delta / 4.0 + a[i] * b[i];
                        (freq * freq + total * pair_shift + 2.0 * missing * total * e) / (e * den)
                    } else if i == 2 && j == 2 {
                        // Stable form of the density coherence factor.
                        (norm_delta / 2.0 + 2.0 * a[0] * b[0]) * total / den
                    } else {
                        let symmetric =
                            if i == j { 1.0 + d } else { 0.0 } - b[i] * a[j] - a[i] * b[j];
                        let ring = (symmetric * total + antisym * freq) / den;
                        if i < 2 && j < 2 {
                            -ring
                        } else {
                            ring
                        }
                    };
                    block[i][j] += weight * value;
                }
            }
        }
    }
    let [[a, b, r1], [c, d, r2], [l1, l2, ring]] = block;
    let determinant = a * d - b * c;
    assert!(determinant > 0.0);
    let induced = [
        (d * r1 - b * r2) / determinant,
        (a * r2 - c * r1) / determinant,
    ];
    let conserving = ring + l1 * induced[0] + l2 * induced[1];
    let screened = if q > 0.0 {
        1.0 / (q * q / (4.0 * PI * CHARGE_SQUARED) + conserving)
    } else {
        f64::NAN // The neutralizing background excludes the uniform Coulomb mode.
    };
    Response {
        pair: [[a, b], [c, d]],
        induced,
        ring,
        conserving,
        screened,
    }
}

fn main() {
    println!("cutoff,radial_panels,angle_panels,gap,gap_residual,q,omega,pair_amplitude_kernel,pair_phase_kernel,vertex_amplitude,vertex_phase,ring,conserving_pi,screened");
    for cutoff in [Some(8.0), Some(32.0), Some(128.0), None] {
        let resolutions: &[(usize, usize)] = if cutoff.is_none() {
            &[(512, 48), (1024, 96), (2048, 192)]
        } else {
            &[(1024, 96)]
        };
        for &(panels, angles) in resolutions {
            let delta = solve_gap(panels, cutoff);
            let residual = gap_equation(delta, panels, cutoff).abs();
            assert!(residual < 1e-13);
            for (q, freq) in [
                (0.0, 0.6),
                (0.4, 0.6),
                (0.8, 0.6),
                (1.2, 0.6),
                (0.8, 0.0),
                (0.8, 1.2),
            ] {
                let r = response(delta, q, freq, panels, angles, cutoff);
                if q == 0.0 {
                    assert!(r.conserving.abs() < 2e-11 && r.induced[0].abs() < 2e-11);
                    assert!((r.induced[1] - 2.0 * delta / freq).abs() < 2e-10);
                } else {
                    assert!(r.conserving > 0.0 && r.screened.is_finite() && r.screened > 0.0);
                }
                let cutoff_label = cutoff.map_or_else(|| "infinite".to_string(), |x| x.to_string());
                println!("{cutoff_label},{panels},{angles},{delta:.12},{residual:.4e},{q},{freq},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12}",
                    r.pair[0][0],r.pair[1][1],r.induced[0],r.induced[1],r.ring,r.conserving,r.screened);
            }
        }
    }
}
