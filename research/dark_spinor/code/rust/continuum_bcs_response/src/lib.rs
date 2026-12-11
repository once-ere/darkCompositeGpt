use std::f64::consts::PI;

pub const MU: f64 = 0.5;
pub const CHARGE_SQUARED: f64 = 0.15;

// The map p=u/(1-u) puts infinite radial momentum at u=1. Return physical
// midpoints and the corresponding dp quadrature weight.
pub fn radial_midpoints(panels: usize, cutoff: Option<f64>) -> impl Iterator<Item = (f64, f64)> {
    let width = cutoff.map_or(1.0, |k| k / (1.0 + k)) / panels as f64;
    (0..panels).map(move |i| {
        let x = (i as f64 + 0.5) * width;
        (x / (1.0 - x), width / (1.0 - x).powi(2))
    })
}

// Use the scattering-length-subtracted zero-range gap equation; include the
// radial measure in the subtraction and integrate the resulting convergent
// tail.
pub fn gap_equation(delta: f64, panels: usize, cutoff: Option<f64>) -> f64 {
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

// The tested coupling has its gap between the bracket endpoints. Evaluate
// the same subtracted equation at each bisection step.
pub fn solve_gap(panels: usize, cutoff: Option<f64>) -> f64 {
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
