// DS-B99p. Compute the smallest four-derivative coefficients that
// make the matched inverse responses nonnegative on the Euclidean axis.
use sl2_temporal_gap_response::quadrature::gauss;
use std::f64::consts::PI;

const M2: f64 = 0.25;
const A: f64 = 0.05;
const B: f64 = 0.02;
const C: f64 = 0.01;

// Integrate each subtracted loop and its transfer derivative together.
// This derivative is needed to locate the maximum without grid error.
fn loops(s: f64, nodes: &[(f64, f64)]) -> [f64; 4] {
    let mut moments = [0.0; 4];
    for &(x, w) in nodes {
        let t = x * (1.0 - x);
        let log = (s * t / M2).ln_1p();
        let slope = t / (M2 + s * t);
        let scalar = w / (8.0 * PI * PI);
        let vector = 4.0 * t * scalar;
        moments[0] += scalar * log;
        moments[1] += scalar * slope;
        moments[2] += vector * log;
        moments[3] += vector * slope;
    }
    moments
}

// H = -K/(N s) before adding the higher-derivative term.
fn ratios(s: f64, nodes: &[(f64, f64)]) -> [(f64, f64); 3] {
    let [d, dd, v, dv] = loops(s, nodes);
    let factor = 1.0 + 4.0 * M2 / s;
    [
        (
            factor * d - B - A / s,
            factor * dd + (A - 4.0 * M2 * d) / (s * s),
        ),
        (d - B, dd),
        (v - C, dv),
    ]
}

// The derivative of H/s has the sign of s H'-H. The manuscript
// proves strict monotonicity of that numerator, so bracket and bisect.
fn threshold(j: usize, nodes: &[(f64, f64)]) -> (f64, f64) {
    let derivative = |s| {
        let (h, dh) = ratios(s, nodes)[j];
        s * dh - h
    };
    let (mut lo, mut hi) = (0.01, 1000.0);
    assert!(derivative(lo) > 0.0 && derivative(hi) < 0.0);
    for _ in 0..65 {
        let middle = (lo + hi) / 2.0;
        if derivative(middle) > 0.0 {
            lo = middle;
        } else {
            hi = middle;
        }
    }
    let s = (hi + lo) / 2.0;
    (s, ratios(s, nodes)[j].0 / s)
}

// At unit spatial momentum, compute the time covariance and its
// second derivative at zero. Map q0 = u/(1-u) on the positive half-line.
fn time_moments(d: f64, order: usize) -> [f64; 2] {
    let mut result = [0.0; 2];
    for (u, w) in gauss(order, 0.0, 1.0) {
        let q = u / (1.0 - u);
        let s = 1.0 + q * q;
        // The integrated scalar logarithm is well conditioned here since s >= 1.
        let loop_value =
            ((1.0 + 4.0 * M2 / s).sqrt() * (s / (4.0 * M2)).sqrt().asinh() - 1.0) / (4.0 * PI * PI);
        let k = s * (d * s + B - loop_value);
        let mass = w / (PI * (1.0 - u).powi(2) * k);
        result[0] += mass;
        result[1] -= mass * q * q;
    }
    result
}

fn main() {
    let grid = gauss(128, 0.0, 1.0);
    let coarse = gauss(64, 0.0, 1.0);
    let mut margins = [0.0; 3];
    for j in 0..3 {
        let (s, d) = threshold(j, &grid);
        let (sc, dc) = threshold(j, &coarse);
        assert!((s - sc).abs() < 1e-8 && (d - dc).abs() < 1e-12);
        margins[j] = d;
        println!("channel={j} maximizing_s={s:.12} threshold={d:.12}");
    }
    let pair = 2.0 * margins[0].max(margins[1]);
    let tc = time_moments(pair, 256);
    let tc_check = time_moments(pair, 128);
    assert!(tc.iter().zip(tc_check).all(|(a, b)| (a - b).abs() < 1e-7));
    println!(
        "d_pair={pair:.12} time_at_zero={:.12} curvature={:.12} determinant_coefficient={:.12}",
        tc[0],
        tc[1],
        tc[0] * tc[1]
    );
    println!("s,amplitude,phase,transverse");
    for i in 0..=100 {
        let s = 0.4 * 400.0_f64.powf(f64::from(i) / 100.0);
        let h = ratios(s, &grid);
        println!(
            "{s:.10},{:.12},{:.12},{:.12}",
            h[0].0 / s,
            h[1].0 / s,
            h[2].0 / s
        );
    }
}
