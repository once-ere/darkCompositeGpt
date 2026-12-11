//! One-loop gauge and scalar coupling flow in the adjoint-Higgs sector.
use std::f64::consts::PI;

struct Flow {
    b: f64,
    center: f64,
    width: f64,
    g_squared: f64,
}

impl Flow {
    // Complete the square in the one-loop beta function for the quartic-to-
    // gauge coupling ratio. Center is its minimum location and width is the
    // tangent scale.
    fn new(dirac_adjoints: u32) -> Self {
        let b = (21.0 - 8.0 * f64::from(dirac_adjoints)) / 3.0;
        let linear = 2.0 * b - 24.0;
        let minimum = 12.0 - linear * linear / 88.0;
        assert!(b > 0.0 && minimum > 0.0);
        Self {
            b,
            center: -linear / 44.0,
            width: (minimum / 22.0).sqrt(),
            g_squared: 0.4 * PI,
        }
    }

    // Convert the initial ratio one half to the tangent angle of the
    // analytic solution.
    fn initial_angle(&self) -> f64 {
        ((0.5 - self.center) / self.width).atan()
    }

    // Invert the integrated one-loop gauge running to recover the log
    // momentum scale from the reduced flow time.
    fn log_scale(&self, angle: f64) -> f64 {
        let scaled_time = (angle - self.initial_angle()) / (22.0 * self.width);
        8.0 * PI * PI / (self.b * self.g_squared) * (2.0 * self.b * scaled_time).exp_m1()
    }

    fn ratio(&self, log_scale: f64) -> f64 {
        let scaled_time =
            (self.b * self.g_squared * log_scale / (8.0 * PI * PI)).ln_1p() / (2.0 * self.b);
        self.center + self.width * (self.initial_angle() + 22.0 * self.width * scaled_time).tan()
    }

    // Evaluate the scale at ratio one and the first tangent pole. The pole
    // is the formal endpoint of this one-loop solution.
    fn report(&self, species: u32) {
        let at_unit_ratio = self.log_scale(((1.0 - self.center) / self.width).atan());
        let pole = self.log_scale(PI / 2.0);
        assert!((self.ratio(at_unit_ratio) - 1.0).abs() < 2e-14);
        assert!(at_unit_ratio > 0.0 && pole > at_unit_ratio);
        println!(
            "DS-G76 adjoints={species} b={:.12} min_reduced_beta={:.12}",
            self.b,
            22.0 * self.width * self.width
        );
        println!("DS-G77 adjoints={species} log_scale_at_ratio_one={at_unit_ratio:.12} formal_pole_log_scale={pole:.12}");
    }
}

fn main() {
    let one = Flow::new(1);
    let two = Flow::new(2);
    if std::env::args().nth(1).as_deref() == Some("--curve") {
        println!("log_scale,one_adjoint,two_adjoints");
        let end = 0.85 * one.log_scale(PI / 2.0).min(two.log_scale(PI / 2.0));
        for i in 0..=120 {
            let t = end * f64::from(i) / 120.0;
            println!("{t:.12},{:.12},{:.12}", one.ratio(t), two.ratio(t));
        }
        return;
    }
    one.report(1);
    two.report(2);
}
