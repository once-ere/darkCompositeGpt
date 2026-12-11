use std::f64::consts::PI;

const EULER_GAMMA: f64 = 0.5772156649015329;
type C = [f64; 2];

fn add(a: C, b: C) -> C {
    [a[0] + b[0], a[1] + b[1]]
}
fn scale(a: C, factor: f64) -> C {
    [factor * a[0], factor * a[1]]
}
fn mul(a: C, b: C) -> C {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}
fn circle(x: f64) -> C {
    [x.cos(), x.sin()]
}
fn abs(a: C) -> f64 {
    a[0].hypot(a[1])
}

fn bessel_on_lower_ray(z: f64) -> C {
    // K0(-i z/2), with the logarithm continued from Re(argument)>0.
    let x = -(z / 4.0).powi(2);
    let (mut term, mut i0, mut harmonic, mut correction) = (1.0, 1.0, 0.0, 0.0);
    for n in 1..=35 {
        let n = n as f64;
        harmonic += 1.0 / n;
        term *= x / (n * n);
        i0 += term;
        correction += harmonic * term;
    }
    [
        -((z / 4.0).ln() + EULER_GAMMA) * i0 + correction,
        PI * i0 / 2.0,
    ]
}

fn integrand(z: f64, t: f64) -> C {
    let sech_sq = 1.0 / t.cosh().powi(2);
    let half = 2.0 * z * sech_sq;
    // Stable exp(i*4z sech^2(t)) - 1 without subtracting cosines.
    mul(
        circle(z * t.sinh().powi(2) - 4.0 * z + half),
        [0.0, 4.0 * half.sin()],
    )
}

fn remainder(z: f64, limit: f64, panels: usize) -> C {
    let step = limit / panels as f64;
    let mut integral = add(integrand(z, 0.0), integrand(z, limit));
    for i in 1..panels {
        let weight = if i % 2 == 0 { 2.0 } else { 4.0 };
        integral = add(integral, scale(integrand(z, step * i as f64), weight));
    }
    scale(integral, step / 3.0)
}

fn reduced(alpha: f64, coefficient: f64) -> (C, f64, f64) {
    let z = 2.0 * alpha * coefficient.powi(2) / 3.0;
    let limit: f64 = 6.0;
    let fine = remainder(z, limit, 131072);
    let coarse = remainder(z, limit, 65536);
    let j = add(mul(circle(-4.5 * z), bessel_on_lower_ray(z)), fine);
    let tail = 8.0 * z * (1.0 - limit.tanh());
    let diff = abs(add(fine, scale(coarse, -1.0)));
    (j, tail, diff)
}

fn main() {
    println!("spacing,volume,alpha,J_real,J_imag,remainder_tail_bound,panel_difference,abs_volume_ratio,scaled_f_log,box_log_abs,box_log_after_v_power,scaled_per_site_after_v_power");
    let coefficient = 1.0;
    for a in [0.5_f64, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125] {
        let (unit, _, _) = reduced(a.powi(4), coefficient);
        for v in [0.75_f64, 1.0, 1.25] {
            let alpha = a.powi(4) * v;
            let (j, tail, diff) = reduced(alpha, coefficient);
            // The b integral supplies v^-1. The f integral supplies v^-1/2
            // times the ratio of J factors. All a-dependent constants cancel.
            let ratio = v.powf(-1.5) * abs(j) / abs(unit);
            assert!(tail < 6e-6 && diff < 2e-6);
            let expected = (4.0 / (2.0 * alpha / 3.0)).ln() - EULER_GAMMA;
            if a <= 0.03125 {
                assert!((j[0] - expected).abs() < 2e-5 && (j[1] - PI / 2.0).abs() < 8e-5);
            }
            let per_site = ratio.ln();
            let per_site_after = per_site + 1.5 * v.ln();
            let cells = a.powi(-4);
            let scale_log = -a.powi(4).ln() * per_site_after;
            if a <= 0.015625 {
                assert!((scale_log + v.ln()).abs() < 0.03);
            }
            println!("{a},{v},{alpha:.12e},{:.12},{:.12},{tail:.4e},{diff:.4e},{ratio:.12},{:.12},{:.10e},{:.10e},{scale_log:.12}",
                     j[0],j[1],j[0]/(-alpha.ln()),cells*per_site,cells*per_site_after);
        }
    }
}
