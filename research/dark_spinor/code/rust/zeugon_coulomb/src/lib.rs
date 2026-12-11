use std::f64::consts::PI;

fn simpson(f: impl Fn(f64) -> f64, upper: f64, panels: u32) -> f64 {
    let step = upper / f64::from(panels);
    let mut sum = f(0.0) + f(upper);
    for index in 1..panels {
        let weight = if index % 2 == 0 { 2.0 } else { 4.0 };
        sum += weight * f(step * f64::from(index));
    }
    sum * step / 3.0
}

// Integrates q times the enhancement at x = x_f/q².
fn weighted_average(a: f64, q: f64, panels: u32) -> f64 {
    if a == 0.0 {
        return q;
    }
    let large_coupling_limit = 2.0 * a / PI.sqrt();
    if q == 0.0 {
        return large_coupling_limit;
    }
    let correction = simpson(
        |w| {
            if w == 0.0 {
                return 0.0;
            }
            let z = a / w;
            let difference = z / (z / q).exp_m1();
            4.0 / PI.sqrt() * w.powi(2) * (-w * w).exp() * difference
        },
        10.0,
        panels,
    );
    large_coupling_limit + correction
}

/// Attractive Coulomb factor averaged over a Maxwell gas with x = M/T.
pub fn thermal_enhancement(alpha_d: f64, x: f64, panels: u32) -> f64 {
    weighted_average(PI * alpha_d * x.sqrt(), 1.0, panels)
}

/// Ratio of the enhanced post-matching integral to the unenhanced 1/x tail.
pub fn tail_multiplier(alpha_d: f64, x: f64, panels: u32) -> f64 {
    let a = PI * alpha_d * x.sqrt();
    2.0 * simpson(|q| weighted_average(a, q, panels), 1.0, panels)
}
