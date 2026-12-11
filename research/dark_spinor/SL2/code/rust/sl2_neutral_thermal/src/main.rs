// DS-B82. Thermal saddle and interband response of the finite-cutoff vacuum.
use std::f64::consts::PI;

const MASS: f64 = 1.0;
const CUTOFF: f64 = 4.0;
const COLORS: f64 = 3.0;

// Composite midpoint quadrature includes the radial three-dimensional phase-
// space measure p^2 dp/(2 pi^2) and the sharp upper momentum cutoff.
fn integral(f: impl Fn(f64) -> f64) -> f64 {
    let n = 16_384;
    let step = CUTOFF / n as f64;
    (0..n)
        .map(|i| {
            let momentum = (i as f64 + 0.5) * step;
            momentum * momentum * f(momentum)
        })
        .sum::<f64>()
        * step
        / (2.0 * PI * PI)
}

// Bisect a sign-changing bracket. The same scalar solver finds the critical
// temperature at zero gap and the nonzero gap below that temperature.
fn solve(f: impl Fn(f64) -> f64, mut lo: f64, mut hi: f64) -> f64 {
    assert!(f(lo) < 0.0 && f(hi) > 0.0);
    for _ in 0..48 {
        let mid = (lo + hi) / 2.0;
        if f(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) / 2.0
}

// The difference of negative- and positive-energy Fermi occupations is
// tanh(E/(2T)); its zero-temperature limit is one for E > 0.
fn occupation_factor(energy: f64, temperature: f64) -> f64 {
    if temperature == 0.0 {
        1.0
    } else {
        (energy / (2.0 * temperature)).tanh()
    }
}

// Evaluate the zero-spatial-momentum inverse pseudoscalar response below the
// two-particle threshold. The interband matrix element supplies the factor
// E^2 minus the squared gap.
fn response_inverse(omega: f64, gap: f64, temperature: f64, inverse_coupling: f64) -> f64 {
    let omega_sq = omega * omega;
    let mass = MASS.hypot(gap);
    inverse_coupling
        - 2.0
            * COLORS
            * integral(|p| {
                let energy = p.hypot(mass);
                occupation_factor(energy, temperature) / energy
                    * 4.0
                    * (energy * energy - gap * gap)
                    / (4.0 * energy * energy - omega_sq)
            })
}

fn main() {
    let inv_critical = 2.0 * COLORS * integral(|p| 1.0 / p.hypot(MASS));
    let inverse_coupling = inv_critical / 1.2;
    let equation = |gap: f64, temperature: f64| {
        let mass = MASS.hypot(gap);
        inverse_coupling
            - 2.0
                * COLORS
                * integral(|p| {
                    let energy = p.hypot(mass);
                    occupation_factor(energy, temperature) / energy
                })
    };
    // First find where the zero-gap equation holds. At each fraction of that
    // temperature compare the real-frequency pole with the minimum two-
    // particle energy.
    let critical = solve(|t| equation(0.0, t), 0.0, 4.0);
    println!("DS-B82 critical_temperature={critical:.12}");
    for fraction in [0.0, 0.5, 0.8, 0.95, 0.99, 0.999] {
        let temperature = fraction * critical;
        let gap = solve(|p| equation(p, temperature), 0.0, 10.0);
        let threshold = 2.0 * MASS.hypot(gap);
        let expected = 2.0 * gap;
        let pole = solve(
            |w| -response_inverse(w, gap, temperature, inverse_coupling),
            0.0,
            (expected + threshold) / 2.0,
        );
        assert!((pole - expected).abs() < 1e-9);
        println!(
            "DS-B82 T_over_Tc={fraction:.3} amplitude={gap:.12} pole={pole:.12} threshold={threshold:.12}"
        );
    }
    // For the prescribed radiation background T times a is constant.
    // Integrate a dot = 0.01/a from a=1 to the equilibrium crossing scale.
    let a_cross = 2.0 / critical;
    let time_cross = (a_cross * a_cross - 1.0) / (2.0 * 0.01);
    assert!(a_cross > 1.0);
    println!("DS-B82 radiation_crossing_scale={a_cross:.12} elapsed_time={time_cross:.12}");
}
