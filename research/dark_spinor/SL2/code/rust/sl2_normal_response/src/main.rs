// DS-B83 and DS-B84. Tree-level pair interaction and normal-state response.
use sl2_normal_response::{lindhard_factor, paired_patch_factor};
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
    if std::env::args().nth(1).as_deref() == Some("--paired-form") {
        paired_form();
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--paired-current") {
        paired_current();
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--paired-neutral") {
        paired_neutral();
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--forward") {
        forward_scattering();
        return;
    }
    pair_matrix(0.8);
    for q in [0.8, 0.4, 0.2, 0.1, 0.05] {
        let (chi, kt) = static_response(q);
        let x = q / (2.0 * KF);
        // Check the static density integral against the closed three-
        // dimensional Lindhard expression at x=q/(2 k_F).
        let exact = density_prefactor() * MASS * KF * lindhard_factor(x);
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

// DS-B88. At nonzero Euclidean frequency the angle-integrated Lindhard
// response is O(q^2). Return its q^2 coefficient minus the exact forward
// coefficient, evaluating the difference under the radial integral.
fn density_ratio_correction(q: f64, nu: f64) -> f64 {
    let recoil = q * q / (2.0 * MASS);
    let nu2 = nu * nu;
    density_prefactor() / MASS
        * midpoint(
            |p| {
                let transfer = p * q / MASS;
                let shifted2 = (recoil - transfer).powi(2);
                let denominator = nu2 + shifted2;
                let w = 4.0 * recoil * transfer / denominator;
                // Expand log(1+w)/w - 1 when direct subtraction
                // would lose its leading small-w term.
                let log_shift = if w < 1e-4 {
                    w * (-0.5 + w * (1.0 / 3.0 + w * (-0.25 + w / 5.0)))
                } else {
                    w.ln_1p() / w - 1.0
                };
                p * p * (log_shift - shifted2 / nu2) / denominator
            },
            0.0,
            KF,
            1024,
        )
}

// Integrate the angular kernel after subtracting its explicit forward
// pole in s=q^2. The difference is bounded at s=0. A square-root
// coordinate is convenient where the response varies on a small q scale.
fn angular_remainder(k: f64, p: f64, nu: f64) -> f64 {
    let plasma_ratio = diamagnetic() / (nu * nu);
    let remainder = midpoint(
        |q| {
            let correction = density_ratio_correction(q, nu);
            -2.0 * correction / (q * (1.0 + plasma_ratio) * (1.0 + plasma_ratio + correction))
        },
        (k - p).abs(),
        k + p,
        1024,
    );
    GAUGE_COUPLING.powi(2) * remainder / (4.0 * k * p)
}

fn forward_scattering() {
    let static_polarization = density_prefactor() * MASS * KF;
    println!("DS-B88 q,nu,chi,scaled_propagator,scaled_forward_limit");
    for q in [0.001_f64, 0.003, 0.01, 0.03, 0.1, 0.3, 0.8] {
        for nu in [0.0_f64, 0.2, 0.6] {
            let (chi, scaled, limit) = if nu == 0.0 {
                let chi = static_polarization * lindhard_factor(q / (2.0 * KF));
                (chi, q * q / (q * q + chi), 0.0)
            } else {
                let plasma_ratio = diamagnetic() / (nu * nu);
                let ratio = plasma_ratio + density_ratio_correction(q, nu);
                (
                    q * q * ratio,
                    1.0 / (1.0 + ratio),
                    1.0 / (1.0 + plasma_ratio),
                )
            };
            println!("{q:.3},{nu:.1},{chi:.12},{scaled:.12},{limit:.12}");
        }
    }

    println!("DS-B88 p_minus_k,nu,angular_kernel,logarithm,remainder");
    for offset in [0.1_f64, 0.01, 0.001, 0.0001, 0.0] {
        let p = KF + offset;
        let nu = 0.2;
        let remainder = angular_remainder(KF, p, nu);
        if offset > 0.0 {
            let coefficient =
                GAUGE_COUPLING.powi(2) / (4.0 * KF * p * (1.0 + diamagnetic() / (nu * nu)));
            let singular = coefficient * 2.0 * ((KF + p) / offset).ln();
            println!(
                "{offset:.4},{nu:.1},{:.12},{singular:.12},{remainder:.12}",
                remainder + singular
            );
        } else {
            // The full kernel and its logarithmic part are undefined at
            // equal momenta. Only the subtracted kernel is evaluated there.
            println!("{offset:.4},{nu:.1},,,{remainder:.12}");
        }
    }
}

// DS-B91. The Nambu charge is the identity because a hole of charge -1
// has charge +1. The bare charge vertex therefore connects projectors
// at opposite Bogoliubov energies with a difference of their directions.
fn paired_density_scaled(w: f64, alpha: f64) -> f64 {
    // Dimensionless momentum w=v_F*q/(2*Delta). Integrate t=xi/Delta
    // over all real values via its even half and a tangent map.
    midpoint(
        |s| {
            let theta = PI * s / 2.0;
            let t = theta.tan();
            let angular = midpoint(
                |x| {
                    let shift = w * x;
                    let (overlap, _, sum) = paired_overlaps(t, shift);
                    overlap * sum / (4.0 * alpha * alpha + sum * sum)
                },
                0.0,
                1.0,
                256,
            );
            angular * (PI / 2.0) / theta.cos().powi(2)
        },
        0.0,
        1.0,
        4096,
    )
}

// For the uniform transverse response, the current carries tau_3,
// whose projector overlap opens an interband channel. The diamagnetic
// term is separated before the cancellation at zero frequency.
fn transverse_fraction(alpha: f64) -> f64 {
    midpoint(
        |u| {
            let term = alpha * alpha * (1.0 - u * u);
            term / (1.0 + term)
        },
        0.0,
        1.0,
        65_536,
    )
}

fn paired_neutral() {
    // Compare the two real-energy parts of the inverse propagator; the
    // imaginary time part contributes the same i*nu times the identity
    // on both sides of the Ward identity.
    let xi = 0.375_f64;
    let delta = 0.125_f64;
    let gap = 0.25_f64;
    let inverse_real = |x: f64| [[-x, -gap], [-gap, x]];
    let plus = inverse_real(xi + delta);
    let minus = inverse_real(xi - delta);
    assert_eq!(
        [
            [plus[0][0] - minus[0][0], plus[0][1] - minus[0][1]],
            [plus[1][0] - minus[1][0], plus[1][1] - minus[1][1]]
        ],
        [[-2.0 * delta, 0.0], [0.0, 2.0 * delta]]
    );
    println!("DS-B91 alpha,w,density_divided_by_w_squared,small_w_limit,transverse_fraction");
    for alpha in [0.0_f64, 0.5, 1.0, 2.0, 4.0] {
        let coefficient = midpoint(
            |u| {
                let shape = 1.0 - u * u;
                shape / (1.0 + alpha * alpha * shape)
            },
            0.0,
            1.0,
            65_536,
        ) / 3.0;
        assert_eq!(paired_density_scaled(0.0, alpha), 0.0);
        let transverse = transverse_fraction(alpha);
        assert!((transverse - 3.0 * alpha * alpha * coefficient).abs() < 1.0e-12);
        if alpha == 0.0 {
            assert_eq!(transverse, 0.0);
            assert!((coefficient - 2.0 / 9.0).abs() < 1.0e-10);
        }
        for w in [0.2_f64, 0.05, 0.01] {
            let density = paired_density_scaled(w, alpha) / (w * w);
            if w == 0.01 {
                assert!((density - coefficient).abs() < 3.0e-5);
            }
            println!("{alpha:.1},{w:.2},{density:.12},{coefficient:.12},{transverse:.12}");
        }
    }
}

// Density and current have distinct interband projector overlaps.
// Rationalized numerators avoid subtracting nearly parallel projectors
// at large energy. The current conjugates the lower projector by tau_3.
fn paired_overlaps(t: f64, shift: f64) -> (f64, f64, f64) {
    let plus = t + shift;
    let minus = t - shift;
    let e_plus = plus.hypot(1.0);
    let e_minus = minus.hypot(1.0);
    let product = e_plus * e_minus;
    let sum = e_plus + e_minus;
    let density = 4.0 * shift * shift / (product * (product + 1.0 + plus * minus));
    // The current form 1-dot is well-conditioned near its maximum
    // at low t, including t=0 where its rationalized form is 0/0.
    let current = if plus * minus > 1.0 {
        4.0 * t * t / (product * (product - 1.0 + plus * minus))
    } else {
        1.0 - (plus * minus - 1.0) / product
    };
    (density, current, sum)
}

fn current_fraction(w: f64, alpha: f64, longitudinal: bool) -> f64 {
    midpoint(
        |s| {
            let theta = PI * s / 2.0;
            let t = theta.tan();
            let angular = midpoint(
                |x| {
                    let (_, overlap, e_sum) = paired_overlaps(t, w * x);
                    let weight = if longitudinal {
                        x * x
                    } else {
                        (1.0 - x * x) / 2.0
                    };
                    // The static loop integrates to the matched diamagnetic
                    // term at every angle. Subtract it at the integrand level.
                    let frequency_squared = 4.0 * alpha * alpha;
                    3.0 * weight * overlap / e_sum * frequency_squared
                        / (frequency_squared + e_sum * e_sum)
                },
                0.0,
                1.0,
                512,
            );
            angular * (PI / 2.0) / theta.cos().powi(2)
        },
        0.0,
        1.0,
        4096,
    )
}

fn paired_current() {
    // Verify the independent integrated static current before using its
    // cancellation. Check also the interband matrix-element Ward relation.
    for shift in [0.0_f64, 0.25, 1.0, 4.0] {
        let integral = midpoint(
            |s| {
                let theta = PI * s / 2.0;
                let (_, current, sum) = paired_overlaps(theta.tan(), shift);
                current / sum * (PI / 2.0) / theta.cos().powi(2)
            },
            0.0,
            1.0,
            16_384,
        );
        assert!((integral - 1.0).abs() < 1.0e-8);
        for t in [0.0, 0.125, 1.0, 3.0, 12.0] {
            let (d, j, sum) = paired_overlaps(t, shift);
            assert!((d * sum * sum - 4.0 * shift * shift * j).abs() < 1.0e-10);
        }
    }
    println!("DS-B92 w,alpha,K_T_over_K_dia,K_L_over_K_dia,K_L_from_density");
    for w in [0.2_f64, 1.0, 2.0, 4.0] {
        for alpha in [0.0_f64, 0.5, 1.0, 2.0] {
            let transverse = current_fraction(w, alpha, false);
            let longitudinal = current_fraction(w, alpha, true);
            let from_density = 3.0 * alpha * alpha / (w * w) * paired_density_scaled(w, alpha);
            assert!((longitudinal - from_density).abs() < 1.0e-5);
            println!("{w:.1},{alpha:.1},{transverse:.12},{longitudinal:.12},{from_density:.12}");
        }
    }
    assert!((current_fraction(0.0, 1.0, false) - transverse_fraction(1.0)).abs() < 1.0e-6);
}

// DS-B93. The patch formula analytically integrates both loop variables.
// Average only over the remaining Fermi-surface directions.
fn paired_form_euclidean(w: f64, alpha: f64) -> (f64, f64) {
    let density = midpoint(
        |x| {
            let d = w * x;
            d * d * paired_patch_factor(alpha * alpha + d * d)
        },
        0.0,
        1.0,
        4096,
    );
    let transverse = midpoint(
        |x| {
            let d = w * x;
            1.5 * alpha * alpha * (1.0 - x * x) * paired_patch_factor(alpha * alpha + d * d)
        },
        0.0,
        1.0,
        4096,
    );
    (density, transverse)
}

// Positive-frequency absorptive part of the analytically continued
// density convention. x=sqrt(z^2-1)*sin(theta)/w removes the
// square-root endpoint where a pair of quasiparticles first fits.
fn paired_density_spectrum(w: f64, z: f64) -> f64 {
    let excess = z * z - 1.0;
    if excess <= 0.0 {
        return 0.0;
    }
    let endpoint = (w / excess.sqrt()).min(1.0).asin();
    PI * excess / (2.0 * w)
        * midpoint(
            |theta| theta.sin().powi(2) / (1.0 + excess * theta.cos().powi(2)).powf(1.5),
            0.0,
            endpoint,
            8192,
        )
}

fn paired_form() {
    println!("DS-B93 w,alpha,closed_density,direct_density,closed_transverse,direct_transverse");
    for w in [0.2_f64, 1.0, 2.0, 4.0] {
        for alpha in [0.0_f64, 0.5, 1.0, 2.0] {
            let (density, transverse) = paired_form_euclidean(w, alpha);
            let direct = paired_density_scaled(w, alpha);
            let direct_transverse = current_fraction(w, alpha, false);
            assert!((density - direct).abs() < 3.0e-6);
            assert!((transverse - direct_transverse).abs() < 3.0e-6);
            println!("{w:.1},{alpha:.1},{density:.12},{direct:.12},{transverse:.12},{direct_transverse:.12}");
        }
    }
    println!("DS-B93 z,spectrum_w_0_5,spectrum_w_1,spectrum_w_2");
    for z in [
        0.95_f64, 1.0, 1.001, 1.01, 1.03, 1.05, 1.1, 1.2, 1.4, 1.7, 2.0, 2.5, 3.0,
    ] {
        println!(
            "{z:.3},{:.12},{:.12},{:.12}",
            paired_density_spectrum(0.5, z),
            paired_density_spectrum(1.0, z),
            paired_density_spectrum(2.0, z)
        );
    }
    let z = 1.000_001_f64;
    let slope = paired_density_spectrum(1.0, z) / (z * z - 1.0);
    assert!((slope - PI * PI / 8.0).abs() < 2.0e-6);
}
