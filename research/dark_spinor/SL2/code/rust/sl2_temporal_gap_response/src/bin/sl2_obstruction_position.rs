//! Test the position-space obstruction using the Schwinger heat kernel.

use std::f64::consts::PI;

use sl2_temporal_gap_response::quadrature::gauss;
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

/// Integrate one heat-time variable on [eps, infinity).
/// W(u-eps) is the direct Laplace transform of the spectral weights.
/// Partition in log(u/eps) because the divergent region shrinks as eps
/// tends to zero. The last rational panel extends to infinity.
fn heat_nodes(eps: f64, n: usize, spectrum: &[(f64, [f64; 3])]) -> Vec<(f64, f64)> {
    let end = (32.0 / eps).ln();
    let transform = |z: f64, w: f64| {
        if z > end + 4.0 {
            // u>32 exp(4), so the amplitude mass threshold ν≥1 makes
            // this omitted numerical contribution below floating range.
            return (0.0, 0.0);
        }
        let u = eps * z.exp();
        let laplace: f64 = spectrum
            .iter()
            .map(|(nu, v)| v[0] * (-(u - eps) * nu).exp())
            .sum();
        (u, w * u * laplace)
    };
    let mut points = [0.0, 0.0001, 0.001, 0.01, 0.1, 1.0, end]
        .windows(2)
        .flat_map(|panel| gauss(n / 2, panel[0], panel[1]))
        .map(|(z, w)| transform(z, w))
        .collect::<Vec<_>>();
    points.extend(
        gauss(n, 0.0, 1.0)
            .into_iter()
            .map(|(x, w)| transform(end + x / (1.0 - x), w / (1.0 - x).powi(2))),
    );
    points
}

fn main() {
    let components: f64 = 3.0;
    let spectrum = REFERENCE.quadrature(192);
    let total: f64 = spectrum.iter().map(|(_, w)| w[0]).sum();
    println!(
        "Position-space singularity coefficient of 1/r² = {:.12}",
        total / (4.0 * PI.powi(2) * components)
    );
    println!(
        "Coefficient of log(1/(m√epsilon)) = {:.12}",
        total.powi(2) / (4.0 * PI.powi(2) * components.powi(2))
    );
    for eps in [0.25, 1.0 / 64.0, 1e-4, 1e-6] {
        let integrate = |n| {
            let points = heat_nodes(eps, n, &spectrum);
            // For the unit norm Gaussian test, the spatial autocorrelation
            // is exp(-r²/4). The spatial integral is elementary and leaves
            // a positive double integral over the two heat times.
            points
                .iter()
                .flat_map(|&(u, wu)| {
                    points.iter().map(move |&(v, wv)| {
                        if wu == 0.0 || wv == 0.0 {
                            return 0.0;
                        }
                        wu * wv / (u * v + u + v).powi(2)
                    })
                })
                .sum::<f64>()
                / (8.0 * PI.powi(2) * components.powi(2))
        };
        let low = integrate(72);
        let high = integrate(112);
        assert!((high - low).abs() < 4e-5);
        println!("epsilon={eps:.8}: Gaussian test variance = {high:.12}");
    }
}
