// DS-B99q. Resolve the matched saddle propagators into their isolated
// Euclidean pole, possible massless pole, and positive timelike cut.
use sl2_temporal_gap_response::quadrature::gauss;
use std::f64::consts::PI;

const MASS2: f64 = 0.25;
const THRESHOLD: f64 = 4.0 * MASS2;
const AMPLITUDE: f64 = 0.05;
const PHASE: f64 = 0.02;
const VECTOR: f64 = 0.01;

// Return the inverse divided by s and its s derivative, per component.
// The order throughout is amplitude, phase, transverse vector.
fn ratios(s: f64, nodes: &[(f64, f64)]) -> [(f64, f64); 3] {
    let (mut d, mut dd, mut v, mut dv) = (0.0, 0.0, 0.0, 0.0);
    for &(x, weight) in nodes {
        let t = x * (1.0 - x);
        let log = (t * s / MASS2).ln_1p();
        let slope = t / (MASS2 + t * s);
        let w = weight / (8.0 * PI * PI);
        d += w * log;
        dd += w * slope;
        v += 4.0 * t * w * log;
        dv += 4.0 * t * w * slope;
    }
    let f = 1.0 + THRESHOLD / s;
    [
        (
            AMPLITUDE / s + PHASE - f * d,
            (THRESHOLD * d - AMPLITUDE) / (s * s) - f * dd,
        ),
        (PHASE - d, -dd),
        (VECTOR - v, -dv),
    ]
}

// The unique positive zero was proved in DS-B99o. Its covariance
// residue is the reciprocal derivative of the inverse s times the ratio.
fn pole(channel: usize, nodes: &[(f64, f64)]) -> (f64, f64) {
    let (mut low, mut high) = (0.01, 100.0);
    assert!(ratios(low, nodes)[channel].0 > 0.0 && ratios(high, nodes)[channel].0 < 0.0);
    for _ in 0..65 {
        let middle = (low + high) / 2.0;
        if ratios(middle, nodes)[channel].0 > 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    let s = (low + high) / 2.0;
    (s, 1.0 / (s * ratios(s, nodes)[channel].1))
}

// Return the three cut masses per unit ell = log(nu/threshold).
// The closed logarithms follow by integrating over the Feynman parameter.
// L = ell + 2 log(1+beta) avoids division by 1-beta near infinity.
fn log_cut(ell: f64) -> [f64; 3] {
    let e = (-ell).exp();
    let beta = (-(-ell).exp_m1()).sqrt();
    let l = ell + 2.0 * beta.ln_1p();
    let k = beta - beta.powi(3) / 3.0;
    let scalar_real = (-2.0 + beta * l) / (8.0 * PI * PI);
    let scalar_imag = beta / (8.0 * PI);
    let vector_real = (-16.0 / 9.0 + 2.0 * beta * beta / 3.0 + k * l) / (8.0 * PI * PI);
    let vector_imag = k / (8.0 * PI);
    let real = [
        PHASE - AMPLITUDE * e / THRESHOLD - beta * beta * scalar_real,
        PHASE - scalar_real,
        VECTOR - vector_real,
    ];
    let imag = [beta * beta * scalar_imag, scalar_imag, vector_imag];
    std::array::from_fn(|j| imag[j] / (PI * (real[j] * real[j] + imag[j] * imag[j])))
}

// Compactify the log transfer by ell=(u/(1-u))^2. Compute the
// total continuum mass and its transform at s from identical nodes.
fn cut(s: f64, nodes: &[(f64, f64)]) -> ([f64; 3], [f64; 3]) {
    let mut total = [0.0; 3];
    let mut transformed = [0.0; 3];
    for &(u, w) in nodes {
        let ell = (u / (1.0 - u)).powi(2);
        let jacobian = 2.0 * u / (1.0 - u).powi(3);
        let inverse_nu = (-ell).exp() / THRESHOLD;
        for (j, mass) in log_cut(ell).into_iter().enumerate() {
            let weighted = w * jacobian * mass;
            total[j] += weighted;
            transformed[j] += weighted * inverse_nu / (1.0 + s * inverse_nu);
        }
    }
    (total, transformed)
}

fn main() {
    let nodes = gauss(128, 0.0, 1.0);
    let spectral = gauss(256, 0.0, 1.0);
    let coarse = gauss(128, 0.0, 1.0);
    let z = [0.0, 1.0 / PHASE, 1.0 / VECTOR];
    let poles: [(f64, f64); 3] = std::array::from_fn(|j| pole(j, &nodes));
    let (mass, _) = cut(0.0, &spectral);
    let (mass_check, _) = cut(0.0, &coarse);
    for (j, (location, residue)) in poles.into_iter().enumerate() {
        let closure = z[j] + residue + mass[j];
        assert!((mass[j] - mass_check[j]).abs() < 2e-9 && closure.abs() < 2e-9);
        println!("channel={j} pole={location:.12} residue={residue:.12} mass={:.12} sum_rule_error={closure:.3e}", mass[j]);
    }
    for s in [1.0, 4.0, 16.0] {
        let (_, values) = cut(s, &spectral);
        let projected: [f64; 3] = std::array::from_fn(|j| {
            let positive = z[j] / s + values[j];
            let (location, residue) = poles[j];
            let direct = 1.0 / (s * ratios(s, &nodes)[j].0) - residue / (s - location);
            assert!((positive - direct).abs() < 2e-9);
            positive
        });
        println!("s={s} pole_subtracted_covariances={projected:.12?}");
    }
    println!("s,amplitude,phase,transverse");
    for j in 0..=100 {
        let s = 0.1 * 1000.0_f64.powf(f64::from(j) / 100.0);
        let (_, transform) = cut(s, &spectral);
        println!(
            "{s:.9},{:.12},{:.12},{:.12}",
            transform[0],
            transform[1] + z[1] / s,
            transform[2] + z[2] / s
        );
    }
}
