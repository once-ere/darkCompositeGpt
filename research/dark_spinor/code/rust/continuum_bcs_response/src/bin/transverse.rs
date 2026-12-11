use continuum_bcs_response::{radial_midpoints, solve_gap, CHARGE_SQUARED, MU};
use std::f64::consts::PI;

const PROPAGATION_SPEED: f64 = 4.0;
const AUXILIARY_COMPLIANCE: f64 = 6.0;

fn density(gap: f64, panels: usize, cutoff: Option<f64>) -> f64 {
    radial_midpoints(panels, cutoff)
        .map(|(k, dk)| {
            let xi = k * k / 2.0 - MU;
            let energy = xi.hypot(gap);
            // Rationalization preserves the ultraviolet number tail.
            let filling = if xi > 0.0 {
                gap * gap / (energy * (energy + xi))
            } else {
                1.0 - xi / energy
            };
            dk * k * k * filling
        })
        .sum::<f64>()
        / (2.0 * PI * PI)
}

fn paramagnetic(
    gap: f64,
    momentum: f64,
    omega: f64,
    panels: usize,
    angles: usize,
    cutoff: Option<f64>,
) -> f64 {
    let mut sum = 0.0;
    for (k, dk) in radial_midpoints(panels, cutoff) {
        let xi_center = k * k / 2.0 + momentum * momentum / 8.0 - MU;
        let weight = dk * k.powi(4) / (4.0 * PI * PI * angles as f64);
        for i in 1..angles {
            // Composite Simpson with vanishing endpoint weights from j_x^2.
            let u = -1.0 + 2.0 * i as f64 / angles as f64;
            let angular_weight = if i % 2 == 0 { 2.0 / 3.0 } else { 4.0 / 3.0 };
            let (xi_m, xi_p) = (
                xi_center - k * momentum * u / 2.0,
                xi_center + k * momentum * u / 2.0,
            );
            let (em, ep) = (xi_m.hypot(gap), xi_p.hypot(gap));
            let total = em + ep;
            // The current vertex is the Nambu identity. Its interband
            // overlap equals half the squared difference of unit BdG vectors.
            let coherence = 0.5 * ((gap / em - gap / ep).powi(2) + (xi_m / em - xi_p / ep).powi(2));
            sum += weight * angular_weight * (1.0 - u * u) * coherence * total
                / (total * total + omega * omega);
        }
    }
    sum
}

fn main() {
    println!("cutoff,radial,angular,q,omega,gap,n,paramagnetic,K_T,propagator,aux_vertex,aux_screened,external_vertex");
    let points = [
        (0.0, 0.0),
        (0.0, 0.6),
        (0.2, 0.0),
        (0.4, 0.0),
        (0.8, 0.0),
        (1.2, 0.0),
        (1.6, 0.0),
        (2.0, 0.0),
        (0.8, 0.6),
        (0.8, 1.2),
    ];
    for (cutoff, panels, angles) in [
        (Some(16.0), 1024, 96),
        (Some(64.0), 1024, 96),
        (Some(256.0), 1024, 96),
        (None, 1024, 96),
        (None, 2048, 192),
    ] {
        let gap = solve_gap(panels, cutoff);
        let n = density(gap, panels, cutoff);
        for (q, omega) in points {
            let chi = paramagnetic(gap, q, omega, panels, angles, cutoff);
            let kernel = n - chi;
            let maxwell =
                (q.powi(2) + (omega / PROPAGATION_SPEED).powi(2)) / (4.0 * PI * CHARGE_SQUARED);
            let propagator = 1.0 / (maxwell + kernel);
            // An optional transverse Gaussian mode couples through A+b.
            // Solve its stationary equation before integrating the Maxwell field.
            let auxiliary_vertex = 1.0 / (1.0 + AUXILIARY_COMPLIANCE * kernel);
            let auxiliary_screened = 1.0 / (maxwell + kernel * auxiliary_vertex);
            let external_vertex = maxwell * auxiliary_screened * auxiliary_vertex;
            assert!(kernel.is_sign_positive() && propagator.is_finite());
            assert!(
                (kernel * auxiliary_vertex + (auxiliary_vertex - 1.0) / AUXILIARY_COMPLIANCE).abs()
                    < 1e-15
            );
            if q == 0.0 {
                assert_eq!(chi, 0.0);
            }
            let c = cutoff.map_or_else(|| "infinite".to_owned(), |c| c.to_string());
            println!("{c},{panels},{angles},{q},{omega},{gap:.12},{n:.12},{chi:.12},{kernel:.12},{propagator:.12},{auxiliary_vertex:.12},{auxiliary_screened:.12},{external_vertex:.12}");
        }
    }
}
