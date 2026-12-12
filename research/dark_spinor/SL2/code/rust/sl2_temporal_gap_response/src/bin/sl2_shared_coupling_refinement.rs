// DS-B99w. Compare two distinct matching conditions on the same bare
// gravitational coefficient in the phase and torsion-gap projections.
use sl2_temporal_gap_response::quadrature::gauss;
use std::f64::consts::PI;

// The double difference of y log y has this positive integral.
// Integrating the scaled residual is stable even when y is large.
fn scaled_loop(g: f64, y: f64, nodes: &[(f64, f64)]) -> f64 {
    nodes
        .iter()
        .map(|&(a, w)| w * nodes.iter().map(|&(b, v)| v * g / (y + a + b)).sum::<f64>())
        .sum()
}

fn root(g: f64, nodes: &[(f64, f64)]) -> f64 {
    // Jensen's inequality gives the lower endpoint and u+v>=0
    // gives the upper endpoint. Work with y/g in the bisection.
    let (mut lo, mut hi) = (1.0 - 1.0 / g, 1.0);
    for _ in 0..55 {
        let mid = (lo + hi) / 2.0;
        if scaled_loop(g, g * mid, nodes) > 1.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    g * (lo + hi) / 2.0
}

fn gap_kappa(lambda: f64, m: f64) -> f64 {
    let y = (m / lambda).powi(2);
    let f = y * y.ln() - 2.0 * (1.0 + y) * y.ln_1p() + (2.0 + y) * (2.0 + y).ln();
    32.0 * PI * PI / (3.0 * lambda * lambda * f)
}

fn main() {
    // Exact two-by-two boost blocks after rescaling by epsilon.
    let mul = |a: [[i32; 2]; 2], b: [[i32; 2]; 2]| -> [[i32; 2]; 2] {
        std::array::from_fn(|i| std::array::from_fn(|j| (0..2).map(|k| a[i][k] * b[k][j]).sum()))
    };
    let plus = [[1, 1], [1, 1]];
    let minus = [[1, -1], [-1, 1]];
    let power = mul(mul(plus, plus), mul(plus, plus));
    assert_eq!(mul(plus, minus), [[0; 2]; 2]);
    assert_eq!(power[0][1] + power[1][0], 16);
    println!("opposite_boost_product=0 aligned_target_slope=16");
    let n = gauss(32, 0.0, 1.0);
    println!(
        "critical_kappa_Lambda_squared={:.12}",
        16.0 * PI * PI / (3.0 * 2.0_f64.ln())
    );
    println!("n,kappa_phase,kappa_held_gap,gap_over_Lambda,phase_bound_exponent");
    for width in [4, 8, 16, 32, 64, 128, 256] {
        let h = 1.0 / f64::from(width);
        let lambda = 1.0 / h;
        // This path sets coframe and link dampings equal to h.
        let coframe = h;
        let link = h;
        let kp = 32.0 / (coframe * link.powi(4));
        let kg = gap_kappa(lambda, 0.5);
        let g = 3.0 * kp * lambda * lambda / (32.0 * PI * PI);
        let y = root(g, &n);
        let t = h * h / (2.0 * kg * coframe * link.powi(4));
        let collapse = t.powi(2).min(1.0) / h.powi(4);
        assert!((scaled_loop(g, y, &n) - 1.0).abs() < 2e-13);
        println!(
            "{width},{kp:.12e},{kg:.12e},{:.12e},{collapse:.12e}",
            y.sqrt()
        );
    }
}
