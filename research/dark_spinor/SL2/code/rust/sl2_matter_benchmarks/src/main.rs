// DS-B78 and DS-B79 for the SL2 low-energy flat-background projections.
use std::f64::consts::PI;

fn midpoint<F: Fn(f64) -> f64>(f: F, lo: f64, hi: f64, n: usize) -> f64 {
    let step = (hi - lo) / n as f64;
    (0..n).map(|i| f(lo + (i as f64 + 0.5) * step)).sum::<f64>() * step
}

// Bisection requires opposite signs at the endpoints. Comparing each
// midpoint with the lower endpoint keeps a bracket around the root.
fn root<F: Fn(f64) -> f64>(f: F, mut lo: f64, mut hi: f64) -> f64 {
    assert!(f(lo) < 0.0 && f(hi) > 0.0);
    for _ in 0..55 {
        let mid = (lo + hi) / 2.0;
        if f(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) / 2.0
}

fn contact_gap(stiffness: f64, panels: usize) -> f64 {
    // x is k/k_mu, with k_mu = sqrt(2 m mu). Rationalizing the subtraction
    // resolves the convergent 1/x^2 tail without subtracting two near-ones.
    let integrand = |x: f64, delta: f64| {
        let x_sq = x * x;
        let energy = (x_sq - 1.0).hypot(delta);
        (1.0 + delta * delta - 2.0 * x_sq) / (energy * (energy + x_sq))
    };
    root(
        |d| {
            midpoint(|x| integrand(x, d), 0.0, 1.0, panels)
                + midpoint(
                    |t| integrand(1.0 + t / (1.0 - t), d) / (1.0 - t).powi(2),
                    0.0,
                    1.0,
                    panels,
                )
                - PI * stiffness / 2.0
        },
        0.01,
        3.0,
    )
}

// Evaluate the closed radial integral of p^2/(2 pi^2 sqrt(p^2 + mass^2))
// from zero to the momentum cutoff.
fn susceptibility(mass: f64, cutoff: f64) -> f64 {
    (cutoff * cutoff.hypot(mass) - mass.powi(2) * (cutoff / mass).asinh()) / (4.0 * PI * PI)
}

fn potential(gap: f64, mass: f64, cutoff: f64, coupling: f64, copies: f64) -> f64 {
    // Evaluate the difference before quadrature to avoid canceling two
    // cutoff-to-the-fourth terms. The normal state fixes the additive zero.
    let dressed_mass = mass.hypot(gap);
    let loop_difference = midpoint(
        |p| p * p * gap.powi(2) / (p.hypot(dressed_mass) + p.hypot(mass)),
        0.0,
        cutoff,
        65_536,
    ) / (2.0 * PI * PI);
    gap.powi(2) / (2.0 * coupling) - 2.0 * copies * loop_difference
}

fn main() {
    // Vary the dimensionless inverse scattering parameter. Increasing the
    // quadrature resolution checks the contact-gap result on the same
    // renormalized equation.
    for inverse_scattering in [-0.5, 0.0] {
        let gap = contact_gap(inverse_scattering, 8_192);
        let control = contact_gap(inverse_scattering, 4_096);
        assert!((gap - control).abs() < 2e-8);
        println!("DS-B78 inverse_kmu_as={inverse_scattering:.1} gap_over_mu={gap:.12}");
    }

    let mass = 1.0_f64;
    let cutoff = 4.0;
    let copies = 3.0;
    // The neutral saddle develops when the zero-gap susceptibility equals
    // the inverse coupling, with two spin states per internal copy.
    let critical = 1.0 / (2.0 * copies * susceptibility(mass, cutoff));
    let coupling = 1.2 * critical;
    let gap = root(
        |d| 1.0 / coupling - 2.0 * copies * susceptibility(mass.hypot(d), cutoff),
        0.0,
        10.0,
    );
    let dressed = mass.hypot(gap);
    let energy = potential(gap, mass, cutoff, coupling, copies);
    assert!(energy < 0.0);
    println!(
        "DS-B79 Gc={critical:.12} gap={gap:.12} threshold={:.12} delta_potential={energy:.12}",
        2.0 * dressed
    );

    let mut prior: Option<f64> = None;
    // At each cutoff retune the quadratic coupling to hold the gap fixed.
    // The divided energy difference between adjacent cutoff doublings
    // estimates its logarithmic slope.
    let exact_slope = -copies * gap.powi(4) / (8.0 * PI * PI);
    for radius in [16.0_f64, 32.0, 64.0, 128.0] {
        let running = 1.0 / (2.0 * copies * susceptibility(dressed, radius));
        let value = potential(gap, mass, radius, running, copies);
        if let Some(old) = prior {
            let slope = (value - old) / 2.0_f64.ln();
            if radius == 128.0 {
                assert!((slope - exact_slope).abs() < 0.003);
            }
            println!("DS-B79 cutoff={radius:.0} delta_potential={value:.12} log_slope={slope:.12}");
        }
        prior = Some(value);
    }
    println!("DS-B79 predicted_log_slope={exact_slope:.12}");
}
