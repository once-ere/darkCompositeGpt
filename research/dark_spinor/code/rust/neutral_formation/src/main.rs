//! Finite-temperature neutral contact saddle and conditional formation history.
use cvode_rs::prelude::*;
use std::{any::Any, f64::consts::PI};

const MASS: f64 = 0.1;
const A: f64 = 3.0 / (4.0 * PI * PI);
const GNORM: f64 = 1.25;

fn simpson(a: f64, b: f64, n: u32, integrand: impl Fn(f64) -> f64) -> f64 {
    let step = (b - a) / f64::from(n);
    let mut sum = integrand(a) + integrand(b);
    for i in 1..n {
        let weight = if i % 2 == 0 { 2.0 } else { 4.0 };
        sum += weight * integrand(a + f64::from(i) * step);
    }
    sum * step / 3.0
}

fn j2(squared_mass: f64) -> f64 {
    // The reciprocal proper-time variable maps [1,infinity) to [0,1].
    simpson(0.0, 1.0, 2048, |u| (-squared_mass / u).exp())
}

fn bracket_root(mut a: f64, mut b: f64, f: impl Fn(f64) -> f64) -> f64 {
    assert!(f(a) < 0.0 && f(b) > 0.0);
    for _ in 0..41 {
        let middle = (a + b) / 2.0;
        if f(middle) < 0.0 {
            a = middle;
        } else {
            b = middle;
        }
    }
    (a + b) / 2.0
}

struct Thermal {
    inv_g: f64,
    critical: f64,
}

impl Thermal {
    fn new() -> Self {
        let mut model = Self {
            inv_g: A * j2(MASS * MASS) / GNORM,
            critical: 0.0,
        };
        model.critical = bracket_root(0.0, 0.8, |theta| model.force(0.0, theta));
        model
    }

    fn force(&self, source2: f64, theta: f64) -> f64 {
        let m2 = MASS * MASS + source2;
        let thermal = if theta > 0.0 {
            (6.0 / PI.powi(2))
                * theta.powi(2)
                * simpson(0.0, 44.0, 512, |y| {
                    let energy = y.hypot(m2.sqrt() / theta);
                    y * y / (energy * (1.0 + energy.exp()))
                })
        } else {
            0.0
        };
        self.inv_g - A * j2(m2) + thermal
    }

    fn equilibrium(&self, theta: f64) -> f64 {
        if self.force(0.0, theta) >= 0.0 {
            return 0.0;
        }
        bracket_root(0.0, 1.0, |source2| self.force(source2, theta)).sqrt()
    }
}

struct Cooling {
    thermal: Thermal,
    rate_over_hc: f64,
}

fn rhs(n: f64, y: &N_Vector, dy: &N_Vector, data: &mut Option<Box<dyn Any>>) -> i32 {
    let model = data.as_ref().unwrap().downcast_ref::<Cooling>().unwrap();
    let log_source = N_VGetArrayPointer(y).unwrap()[0];
    let theta = model.thermal.critical * (-n).exp();
    N_VGetArrayPointer(dy).unwrap()[0] = -model.rate_over_hc
        * (2.0 * n).exp()
        * model.thermal.force((2.0 * log_source).exp(), theta);
    0
}

fn check(flag: i32) {
    assert_eq!(flag, 0);
}

fn history(rate_over_hc: f64, initial: f64, rtol: f64) -> Vec<f64> {
    let mut ctx = None;
    check(SUNContext_Create(SUN_COMM_NULL, &mut ctx));
    let ctx = ctx.unwrap();
    let y = N_VNew_Serial(1, &ctx).unwrap();
    N_VGetArrayPointer(&y).unwrap()[0] = initial.ln();
    let solver = CVodeCreate(CV_BDF, &ctx).unwrap();
    check(CVodeInit(&solver, rhs, 0.0, &y));
    check(CVodeSetUserData(
        &solver,
        Some(Box::new(Cooling {
            thermal: Thermal::new(),
            rate_over_hc,
        })),
    ));
    check(CVodeSStolerances(&solver, rtol, rtol / 50.0));
    check(CVodeSetMaxNumSteps(&solver, 100_000));
    let matrix = SUNDenseMatrix(1, 1, &ctx).unwrap();
    let linear = SUNLinSol_Dense(&y, &matrix, &ctx).unwrap();
    check(CVodeSetLinearSolver(&solver, &linear, Some(&matrix)));
    let mut output = vec![initial];
    let mut reached = 0.0;
    for step in 1..=120 {
        check(CVode(
            &solver,
            f64::from(step) / 100.0,
            &y,
            &mut reached,
            CV_NORMAL,
        ));
        output.push(N_VGetArrayPointer(&y).unwrap()[0].exp());
    }
    output
}

fn catch_up(history: &[f64], reference: &[f64]) -> Option<f64> {
    // Find the first upward crossing, after the equilibrium branch has
    // outgrown the tiny initial seed.
    for i in 2..history.len() {
        let before = history[i - 1] - reference[i - 1] / 2.0;
        let after = history[i] - reference[i] / 2.0;
        if before < 0.0 && after >= 0.0 {
            return Some((i as f64 - 1.0 - before / (after - before)) / 100.0);
        }
    }
    None
}

fn main() {
    let model = Thermal::new();
    let derivative =
        (model.force(0.0, model.critical + 1e-5) - model.force(0.0, model.critical - 1e-5)) / 2e-5;
    let quartic = (model.force(1e-5, model.critical) - model.force(0.0, model.critical)) / 1e-5;
    let vacuum = model.equilibrium(0.0);
    let path_eq: Vec<_> = (0..=120)
        .map(|i| model.equilibrium(model.critical * (-f64::from(i) / 100.0).exp()))
        .collect();
    assert!((vacuum - 0.265716426).abs() < 2e-8 && quartic > 0.0 && derivative > 0.0);
    let slow = history(30.0, 1e-6, 2e-10);
    let fast = history(300.0, 1e-6, 2e-10);
    let small_seed = history(300.0, 1e-9, 2e-10);
    let tolerance_check = history(300.0, 1e-6, 2e-12);
    assert!((fast[100] - tolerance_check[100]).abs() < 2e-9);
    if std::env::args().nth(1).as_deref() == Some("--curve") {
        println!("n,theta,equilibrium,slow,fast,small_seed");
        for i in 0..=120 {
            let n = i as f64 / 100.0;
            println!(
                "{n:.4},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e}",
                model.critical * (-n).exp(),
                path_eq[i],
                slow[i],
                fast[i],
                small_seed[i]
            );
        }
        return;
    }
    println!("DS-G92 theta_c={:.12} sigma_vacuum={vacuum:.12} thermal_slope={derivative:.12} quartic={quartic:.12}",model.critical);
    for (rate, seed, path) in [(30, 1e-6, slow), (300, 1e-6, fast), (300, 1e-9, small_seed)] {
        let catch = catch_up(&path, &path_eq)
            .map_or_else(|| "none_in_interval".to_string(), |n| format!("{n:.7}"));
        println!("DS-G93 rate_over_hc={rate} seed={seed:.0e} source_n1={:.12e} half_equilibrium_n={catch}",path[100]);
    }
}
