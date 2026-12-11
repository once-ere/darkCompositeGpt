//! DS-B99b. Continuous-transfer gap iteration with a piecewise profile
//! through a growing range of outgoing frequency scales.

use sl2_temporal_gap_response::all_transfer::{map, Mesh, SHELL};
use sl2_temporal_gap_response::transfer::FrequencyGap;

#[derive(Clone)]
struct Tabulated {
    low: f64,
    nodes: Vec<f64>,
    ratios: Vec<f64>,
    limit: f64,
    refined: bool,
}

impl Tabulated {
    fn new(low: f64) -> Self {
        let nodes = Self::nodes(low, false);
        let mut result = Self {
            low,
            ratios: vec![1.0; nodes.len()],
            nodes,
            limit: 3.2,
            refined: false,
        };
        let n = result.nodes.len();
        result.ratios[n - 1] = 3.2;
        result
    }

    fn nodes(low: f64, refined: bool) -> Vec<f64> {
        let mut values = vec![
            0.0,
            low,
            100.0 * low,
            1e4 * low,
            1e6 * low,
            1e-4,
            1e-3,
            0.004,
            0.012,
            0.03,
            0.07,
            0.15,
            0.4,
            1.0,
            3.0,
            8.0,
        ];
        if refined {
            values.extend([
                0.0003, 0.007, 0.019, 0.042, 0.1, 0.2, 0.25, 0.31, 0.52, 0.65, 0.8, 2.0,
            ]);
            values.sort_unstable_by(f64::total_cmp);
        }
        values
    }

    /// Insert points near the crossover from transverse to density exchange.
    /// Initialize the new ratios by the previous interpolant.
    fn densify(&mut self) {
        let nodes = Self::nodes(self.low, true);
        self.ratios = nodes.iter().map(|&node| self.ratio(node)).collect();
        self.nodes = nodes;
        self.refined = true;
    }

    fn segment(&self, u: f64) -> usize {
        self.nodes.partition_point(|&v| v <= u) - 1
    }

    /// Slope in log(1+|nu|/a), where a is the zero-frequency gap.
    fn slope(&self, i: usize) -> f64 {
        let lo = self.nodes[i];
        let hi = self.nodes[i + 1];
        (self.ratios[i + 1] - self.ratios[i]) / ((hi - lo) / (self.low + lo)).ln_1p()
    }

    fn ratio(&self, u: f64) -> f64 {
        let i = self.segment(u);
        if i + 1 == self.nodes.len() {
            let edge = self.nodes[i];
            self.limit + (self.ratios[i] - self.limit) * (edge / u).powi(2)
        } else {
            let lo = self.nodes[i];
            self.ratios[i] + self.slope(i) * ((u - lo) / (self.low + lo)).ln_1p()
        }
    }
}

impl FrequencyGap for Tabulated {
    fn low(&self) -> f64 {
        self.low
    }
    fn integration_scale(&self) -> f64 {
        0.006
    }
    fn gap_at(&self, nu: f64) -> f64 {
        self.low * self.ratio(nu.abs())
    }

    fn divided_gap(&self, nu: f64, eta: f64) -> f64 {
        let p = nu + eta / 2.0;
        let m = (nu - eta / 2.0).abs();
        let i = self.segment(m);
        // Use the exact derivative at zero transfer and an exact
        // log difference when the two arguments share a segment.
        if i == self.segment(p) {
            let distance = eta.min(2.0 * nu);
            let (t, factor) = if eta == 0.0 {
                (0.0, 1.0)
            } else {
                (distance / (m + self.low), distance / eta)
            };
            if i + 1 == self.nodes.len() {
                let edge = self.nodes[i];
                return -self.low
                    * (self.ratios[i] - self.limit)
                    * (edge / p)
                    * (edge / m)
                    * (1.0 / p + 1.0 / m)
                    * factor;
            }
            let log_ratio = if t == 0.0 { 1.0 } else { t.ln_1p() / t };
            self.low * self.slope(i) * factor * log_ratio / (m + self.low)
        } else {
            (self.gap_at(p) - self.gap_at(m)) / eta
        }
    }
}

/// Update the outgoing-frequency values and the amplitude together.
/// Dividing by R(0) puts the frequency ratios on a common scale.
/// The relaxed update in log(a) uses the slope of the Cooper logarithm.
fn iterate(profile: &mut Tabulated, mesh: Mesh, count: usize, tolerance: f64) {
    for step in 0..count {
        let projected: Vec<_> = profile
            .nodes
            .iter()
            .map(|&w| map(profile, Some(w), mesh))
            .collect();
        let at_zero = projected[0];
        let at_infty = map(profile, None, mesh);
        let deviation = projected
            .iter()
            .zip(&profile.ratios)
            .map(|(a, b)| (a - b).abs())
            .fold((at_infty - profile.limit).abs(), f64::max);
        println!(
            "iteration {step}, gap {:.12e}, node residual {:.7e}",
            profile.low, deviation
        );
        if deviation < tolerance {
            return;
        }
        profile.low *= ((at_zero - 1.0) / 0.045).clamp(-0.8, 0.8).exp();
        profile.nodes = Tabulated::nodes(profile.low, profile.refined);
        for (ratio, image) in profile.ratios.iter_mut().zip(projected) {
            *ratio = 0.3 * *ratio + 0.7 * image / at_zero;
        }
        profile.limit = 0.3 * profile.limit + 0.7 * at_infty / at_zero;
    }
}

fn main() {
    let mut profile = Tabulated::new(SHELL * (-28.638_f64).exp());
    let coarse = Mesh {
        radial: 24,
        frequency: 20,
        momentum: 46,
        response: 22,
    };
    let fine = Mesh {
        radial: 42,
        frequency: 32,
        momentum: 74,
        response: 38,
    };
    iterate(&mut profile, coarse, 18, 0.0004);
    iterate(&mut profile, fine, 11, 0.0004);
    profile.densify();
    let fine = Mesh {
        radial: 50,
        frequency: 39,
        momentum: 86,
        response: 44,
    };
    iterate(&mut profile, fine, 12, 0.0005);
    println!(
        "gap0 {:.13e}, gap_inf_ratio {:.12}",
        profile.low, profile.limit
    );
    println!("omega,profile,residual");
    for &omega in &profile.nodes {
        let rhs = map(&profile, Some(omega), fine);
        let ratio = profile.ratio(omega);
        println!("{omega:.13e},{ratio:.12},{:.12}", rhs - ratio);
    }
    println!(
        "infinite_frequency_residual {:.12}",
        map(&profile, None, fine) - profile.limit
    );
    println!("off_grid_omega,profile,output,residual");
    for omega in [
        10.0 * profile.low,
        1000.0 * profile.low,
        0.0006,
        0.009,
        0.024,
        0.052,
        0.125,
        0.275,
        0.73,
        1.5,
    ] {
        let rhs = map(&profile, Some(omega), fine);
        let ratio = profile.ratio(omega);
        println!("{omega:.13e},{ratio:.12},{rhs:.12},{:.12}", rhs - ratio);
    }
}
