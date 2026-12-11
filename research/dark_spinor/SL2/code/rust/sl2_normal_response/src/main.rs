// DS-B83 and DS-B84. Tree-level pair interaction and normal-state response.
use std::f64::consts::PI;

// Use a balanced zero-temperature nonrelativistic gas in fixed flat
// spacetime. The Fermi momentum is KF, and the spin multiplicity is already
// included in the angular prefactor.
const MASS: f64 = 3.0;
const KF: f64 = 2.0;
const GAUGE_COUPLING: f64 = 0.4;
const CHARGED_STATES: f64 = 4.0; // Two weights for each of the two Dirac species.

fn midpoint(f: impl Fn(f64) -> f64, lower: f64, upper: f64, panels: usize) -> f64 {
    let step = (upper - lower) / panels as f64;
    (0..panels)
        .map(|i| f(lower + (i as f64 + 0.5) * step))
        .sum::<f64>()
        * step
}

fn density_prefactor() -> f64 {
    GAUGE_COUPLING.powi(2) * CHARGED_STATES / PI.powi(2)
}

// The quadratic interaction with the vector potential contributes g_d^2 n/m
// to the spatial current response; n counts all occupied charged states
// including spin.
fn diamagnetic() -> f64 {
    density_prefactor() * KF.powi(3) / (3.0 * MASS)
}

// At positive Euclidean frequency nu, integrate the difference of the two
// Fermi spheres after shifting one sphere. The energy transfer is q^2/(2m) +
// p q x/m, where x is the polar cosine relative to q.
fn dynamic_response(q: f64, nu: f64) -> (f64, f64, f64) {
    let recoil = q * q / (2.0 * MASS);
    let integrate = |mode: usize| {
        density_prefactor()
            * midpoint(
                |p| {
                    p * p
                        * midpoint(
                            |x| {
                                let delta = recoil + p * q * x / MASS;
                                // The three weights are for density, one
                                // transverse current after azimuthal
                                // averaging, and the longitudinal current.
                                // The latter two subtract the paramagnetic
                                // integral from the diamagnetic term.
                                let factor = match mode {
                                    0 => 1.0,
                                    1 => p * p * (1.0 - x * x) / (2.0 * MASS * MASS),
                                    _ => delta * delta / (q * q),
                                };
                                factor * delta / (delta * delta + nu * nu)
                            },
                            -1.0,
                            1.0,
                            512,
                        )
                },
                0.0,
                KF,
                768,
            )
    };
    (
        integrate(0),
        diamagnetic() - integrate(1),
        diamagnetic() - integrate(2),
    )
}

fn static_response(q: f64) -> (f64, f64) {
    let split = q / 2.0;
    assert!(split < KF);
    // The Cauchy principal value in the angular integral is already
    // evaluated in closed form. Quadratic maps on both radial intervals
    // multiply the logarithm at p=q/2 by a Jacobian that vanishes there.
    let integrate = |transverse: bool| {
        let f = |p: f64| {
            let logarithm = ((p + split) / (p - split).abs()).ln();
            let j0 = MASS * logarithm / (q * p);
            if transverse {
                let ratio = split / p;
                let j2 = (1.0 - ratio * ratio) * j0 + MASS / (p * p);
                p.powi(4) * j2 / (2.0 * MASS * MASS)
            } else {
                p * p * j0
            }
        };
        density_prefactor()
            * midpoint(
                |t| {
                    let u = t * t;
                    2.0 * t
                        * (split * f(split * (1.0 - u))
                            + (KF - split) * f(split + (KF - split) * u))
                },
                0.0,
                1.0,
                65_536,
            )
    };
    (integrate(false), diamagnetic() - integrate(true))
}

// Evaluate the symmetric block with entries -b, sqrt(2) a, and 0 in the
// sector of zero total charge. Here a is massive-vector exchange and b is
// massless-vector exchange. The antisymmetric state has eigenvalue -b.
fn pair_matrix(q: f64) {
    let mass_z: f64 = 0.8;
    let massive = GAUGE_COUPLING.powi(2) / (q * q + mass_z.powi(2));
    let massless = GAUGE_COUPLING.powi(2) / (q * q);
    let discriminant = (massless * massless + 8.0 * massive * massive).sqrt();
    let lower = (-massless - discriminant) / 2.0;
    let upper = (-massless + discriminant) / 2.0;
    assert!(lower < -massless && upper > 0.0);
    assert!((lower * upper + 2.0 * massive * massive).abs() < 1e-12);
    println!(
        "DS-B83 q={q:.2} symmetric_eigenvalues={lower:.12},{upper:.12} antisymmetric={:.12}",
        -massless
    );
}

fn main() {
    pair_matrix(0.8);
    for q in [0.8, 0.4, 0.2, 0.1, 0.05] {
        let (chi, kt) = static_response(q);
        let x = q / (2.0 * KF);
        // Check the static density integral against the closed three-
        // dimensional Lindhard expression at x=q/(2 k_F).
        let exact = density_prefactor()
            * MASS
            * KF
            * (0.5 + (1.0 - x * x) * ((1.0 + x) / (1.0 - x)).ln() / (4.0 * x));
        assert!((chi - exact).abs() < 2e-8);
        assert!(kt > 0.0 && kt / (q * q) < 0.01);
        println!("DS-B84 q={q:.2} nu=0 density_polarization={chi:.12} transverse={kt:.12}");
    }
    for nu in [0.1_f64, 0.3, 0.6] {
        let q = 0.8;
        let (chi, kt, kl) = dynamic_response(q, nu);
        // Test the longitudinal current Ward identity independently of the
        // transverse calculation, then invert the two Euclidean Coulomb-
        // gauge kernels.
        let residual = kl - nu.powi(2) * chi / q.powi(2);
        assert!(residual.abs() < 5e-8);
        let dl = 1.0 / (q * q + chi);
        let dt = 1.0 / (nu * nu + q * q + kt);
        println!("DS-B84 q={q:.2} nu={nu:.1} density={chi:.12} transverse={kt:.12} D00={dl:.12} DT={dt:.12} ward_residual={residual:.3e}");
    }
}
