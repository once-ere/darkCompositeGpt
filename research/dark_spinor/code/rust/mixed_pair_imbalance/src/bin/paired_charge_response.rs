//! Static density response for a neutral, fully gapped two-charge pair.
use std::f64::consts::PI;

fn simpson(n: u32, upper: f64, f: impl Fn(f64) -> f64) -> f64 {
    let step = upper / f64::from(n);
    let mut sum = f(0.0) + f(upper);
    for j in 1..n {
        let weight = if j % 2 == 0 { 2.0 } else { 4.0 };
        sum += weight * f(f64::from(j) * step);
    }
    sum * step / 3.0
}

fn susceptibility(x: f64, cutoff: f64) -> f64 {
    // x = v_F q / Delta. Use an even radial integral and half-sphere angular
    // average. The radial factor of two cancels the 2 N_0 normalization.
    simpson(96, 1.0, |y| {
        let a = x * y / 2.0;
        simpson(2048, cutoff.asinh(), |eta| {
            let xi = eta.sinh();
            let plus = xi + a;
            let minus = xi - a;
            let ep = plus.hypot(1.0);
            let em = minus.hypot(1.0);
            let dot = (plus * minus + 1.0) / (ep * em);
            let coherence = if dot >= 0.0 {
                // 1 - dot from the square of the complementary sine.
                (2.0 * a / (ep * em)).powi(2) / (1.0 + dot)
            } else {
                1.0 - dot
            };
            coherence * eta.cosh() / (ep + em)
        })
    })
}

fn main() {
    let cutoff = (3.0 * PI / 5.0_f64.ln()).sinh();
    let s = cutoff / cutoff.hypot(1.0);
    let coefficient = (s - s.powi(3) / 3.0) / 12.0;
    let x_small = 0.001;
    let numerical = susceptibility(x_small, cutoff) / x_small.powi(2);
    assert!(susceptibility(0.0, cutoff) == 0.0);
    assert!((coefficient - numerical).abs() < 2e-8);
    let values = [0.1, 1.0, 5.0, 20.0].map(|x| susceptibility(x, cutoff));
    assert!(values.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(values[3] < 1.0);
    if std::env::args().nth(1).as_deref() == Some("--curve") {
        println!("momentum_ratio,normalized_response,normal_reference");
        println!("0,0,1");
        for i in 0..=120 {
            let x = 10.0_f64.powf(-2.0 + f64::from(i) / 36.0);
            println!("{x:.9},{:.12},1", susceptibility(x, cutoff));
        }
        return;
    }
    println!("DS-B40 quadratic_coefficient={coefficient:.12} small_x_estimate={numerical:.12} response_at_zero=0");
    println!(
        "DS-B41 x_0p1={:.12} x_1={:.12} x_5={:.12} x_20={:.12}",
        values[0], values[1], values[2], values[3]
    );
}
