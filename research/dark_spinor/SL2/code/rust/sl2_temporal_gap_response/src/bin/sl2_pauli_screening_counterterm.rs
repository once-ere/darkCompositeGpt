// DS-B99u. First-order screening test for the transfer-only Pauli
// lift of the on-shell spectral exchange form factor.
use sl2_temporal_gap_response::quadrature::gauss;
use std::f64::consts::PI;

const M2: f64 = 0.25;
const SLOPE: f64 = 0.01;

// Quadrature over the square root of logarithmic cut mass. The omitted
// log-mass tail is bounded analytically by the Pauli kernel.
fn measure(n: usize) -> Vec<(f64, f64)> {
    let mut nodes = vec![(0.0, SLOPE.recip())];
    nodes.extend(gauss(n, 0.0, 40.0_f64.sqrt()).into_iter().map(|(h, w)| {
        let ell = h * h;
        let beta = (-(-ell).exp_m1()).sqrt();
        let k = beta - beta.powi(3) / 3.0;
        let re = (-16.0 / 9.0 + 2.0 * beta * beta / 3.0 + k * (ell + 2.0 * beta.ln_1p()))
            / (8.0 * PI * PI);
        let im = k / (8.0 * PI);
        let mass = w * 2.0 * h * im / (PI * ((SLOPE - re).powi(2) + im * im));
        (4.0 * M2 * ell.exp(), mass)
    }));
    nodes
}

fn form(s: f64, mass: &[(f64, f64)], u: &[(f64, f64)]) -> f64 {
    let mut out = 0.0;
    for &(nu, weight) in mass {
        for &(p, w) in u {
            let eta = M2 + nu * (1.0 - p) / (p * p);
            let y = s / (4.0 * eta);
            let average = if s == 0.0 {
                1.0 / eta
            } else {
                y.sqrt().asinh() / (eta * (y * (1.0 + y)).sqrt())
            };
            out += weight * w * (1.0 - p) * average;
        }
    }
    M2 * out / (4.0 * PI * PI)
}

// dJ_eta/ds at zero is -1/(6 eta^2). Integrate the derivative
// directly instead of taking a finite difference close to zero.
fn slope_at_zero(mass: &[(f64, f64)], u: &[(f64, f64)]) -> f64 {
    let mut out = 0.0;
    for &(nu, weight) in mass {
        for &(p, w) in u {
            let eta = M2 + nu * (1.0 - p) / (p * p);
            out += weight * w * (1.0 - p) / eta.powi(2);
        }
    }
    -M2 * out / (24.0 * PI * PI)
}

fn twice_subtracted(
    s: f64,
    f: f64,
    f0: f64,
    df0: f64,
    cut: f64,
    sharp: bool,
    xs: &[(f64, f64)],
) -> f64 {
    let a = cut * cut;
    let radial = |d: f64| {
        let smooth = (a / d).ln_1p();
        if sharp {
            smooth - a / (a + d)
        } else {
            smooth
        }
    };
    let mut radial_derivative = 1.0 / (a + M2) - 1.0 / M2;
    if sharp {
        radial_derivative += a / (a + M2).powi(2);
    }
    let avg = xs
        .iter()
        .map(|&(x, w)| w * radial(M2 + x * (1.0 - x) * s))
        .sum::<f64>();
    -(f * avg - f0 * radial(M2) - s * (df0 * radial(M2) + f0 * radial_derivative / 6.0))
        / (4.0 * PI * PI)
}

fn main() {
    let mass = measure(128);
    let nodes = gauss(160, 0.0, 1.0);
    let f0 = form(0.0, &mass, &nodes);
    let df0 = slope_at_zero(&mass, &nodes);
    println!("form_at_zero={f0:.12} form_slope={df0:.12}");
    println!("s,limit,sharp_slope,smooth_slope");
    for j in 0..=64 {
        let s = f64::from(j) / 4.0;
        let value = form(s, &mass, &nodes);
        let limit = -(value - f0 - s * df0) / (4.0 * PI * PI);
        let slope = |sharp| {
            (twice_subtracted(s, value, f0, df0, 256.0, sharp, &nodes)
                - twice_subtracted(s, value, f0, df0, 128.0, sharp, &nodes))
                / 4.0_f64.ln()
        };
        let (hard, smooth) = (slope(true), slope(false));
        assert!((hard - limit).abs().max((smooth - limit).abs()) < 1e-5);
        println!("{s:.2},{limit:.12},{hard:.12},{smooth:.12}");
    }
}
