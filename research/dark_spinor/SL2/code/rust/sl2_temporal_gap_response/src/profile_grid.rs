//! Shared frequency-profile interpolation for the gap calculations.

use crate::transfer::FrequencyGap;

#[derive(Clone)]
pub struct Tabulated {
    pub low: f64,
    pub nodes: Vec<f64>,
    pub ratios: Vec<f64>,
    pub limit: f64,
    pub refined: bool,
}

impl Tabulated {
    pub fn new(low: f64) -> Self {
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

    pub fn nodes(low: f64, refined: bool) -> Vec<f64> {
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
    pub fn densify(&mut self) {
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

    pub fn ratio(&self, u: f64) -> f64 {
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
