// DS-G41 and DS-G50. Chemical abundance of a symmetric charged-vector
// population. Compare the tree cross section with the Coulomb-enhanced case
// in a prescribed thermal background.
use cvode_rs::prelude::*;
use std::{any::Any, env, f64::consts::PI};
use zeugon_coulomb::{tail_multiplier, thermal_enhancement};

const ALPHA_D: f64 = 0.1;

struct Reaction {
    lambda: f64,
    enhanced: bool,
}

const TARGET: f64 = 0.120;
const CONVERSION_PER_GEV: f64 = 2891.2 / 1.053672e-5;

// The independent variable x is mass divided by dark temperature. Divide the
// nonrelativistic equilibrium density of the two charge states by the
// visible entropy density.
fn equilibrium_yield(x: f64) -> f64 {
    let count = 106.75;
    let ratio = 0.5_f64;
    6.0 * (x / (2.0 * PI)).powf(1.5) * (-x).exp() * ratio.powi(3)
        / (2.0 * PI.powi(2) * count / 45.0)
}

fn derivative(
    x: f64,
    state: &N_Vector,
    rate: &N_Vector,
    user_data: &mut Option<Box<dyn Any>>,
) -> i32 {
    let reaction = user_data
        .as_ref()
        .unwrap()
        .downcast_ref::<Reaction>()
        .unwrap();
    // Evolve 1/(lambda Y), where Y is the total yield and lambda the rate
    // coefficient. This variable approaches a smooth limit after the
    // equilibrium population becomes negligible.
    let inverse_yield = N_VGetArrayPointer(state).unwrap()[0];
    let scaled_equilibrium = reaction.lambda * equilibrium_yield(x) * inverse_yield;
    let enhancement = if reaction.enhanced {
        thermal_enhancement(ALPHA_D, x, 256)
    } else {
        1.0
    };
    N_VGetArrayPointer(rate).unwrap()[0] =
        enhancement * (1.0 - scaled_equilibrium.powi(2)) / x.powi(2);
    0
}

fn require_success(status: i32, operation: &str) {
    assert_eq!(status, 0, "{operation} failed");
}

fn density(mass_gev: f64, start: f64, end: f64, tolerance: f64, enhanced: bool, tail: f64) -> f64 {
    let count = 106.75_f64;
    let lambda =
        (PI / 45.0).sqrt() * count.sqrt() * 1.2209e19 * 2.0 * (19.0 * PI * ALPHA_D.powi(2) / 9.0)
            / mass_gev;

    // The SUNDIALS CVODE solver uses a backward differentiation formula for
    // the stiff one-component equation. Start the population at its
    // equilibrium yield.
    let mut context = None;
    require_success(
        SUNContext_Create(SUN_COMM_NULL, &mut context),
        "CVODE context",
    );
    let context = context.expect("SUNDIALS context");
    let state = N_VNew_Serial(1, &context).expect("CVODE state");
    N_VGetArrayPointer(&state).unwrap()[0] = 1.0 / (lambda * equilibrium_yield(start));
    let solver = CVodeCreate(CV_BDF, &context).expect("CVODE BDF solver");
    require_success(CVodeInit(&solver, derivative, start, &state), "CVodeInit");
    require_success(
        CVodeSetUserData(&solver, Some(Box::new(Reaction { lambda, enhanced }))),
        "CVodeSetUserData",
    );
    require_success(
        CVodeSStolerances(&solver, tolerance, tolerance * 0.01),
        "CVodeSStolerances",
    );
    require_success(CVodeSetMaxNumSteps(&solver, 100_000), "CVodeSetMaxNumSteps");

    let matrix = SUNDenseMatrix(1, 1, &context).expect("CVODE dense matrix");
    let linear = SUNLinSol_Dense(&state, &matrix, &context).expect("CVODE dense solver");
    require_success(
        CVodeSetLinearSolver(&solver, &linear, Some(&matrix)),
        "CVodeSetLinearSolver",
    );
    let mut reached = start;
    require_success(
        CVode(&solver, end, &state, &mut reached, CV_NORMAL),
        "CVode",
    );
    assert!((reached - end).abs() < 1e-10);

    // Append the separately integrated late-time tail to the inverse yield,
    // then convert the surviving comoving yield to Omega times h squared.
    let inverse_yield_infinity = N_VGetArrayPointer(&state).unwrap()[0] + tail;
    CONVERSION_PER_GEV * mass_gev / (lambda * inverse_yield_infinity)
}

fn print_mass_grid() {
    let (start, end, tolerance) = (14.0, 100.0, 1e-9);
    let tree_tail = 1.0 / end;
    let coulomb_tail = tail_multiplier(ALPHA_D, end, 768) / end;

    println!("mass_tev,tree_omega_h2,coulomb_omega_h2");
    for mass_tev in 6..=22 {
        let mass_gev = 1000.0 * f64::from(mass_tev);
        let tree = density(mass_gev, start, end, tolerance, false, tree_tail);
        let coulomb = density(mass_gev, start, end, tolerance, true, coulomb_tail);
        println!("{mass_tev},{tree:.12},{coulomb:.12}");
    }
}

fn main() {
    let argument = env::args().nth(1);
    let enhanced = match argument.as_deref() {
        None => false,
        Some("--coulomb") => true,
        Some("--mass-grid") => {
            print_mass_grid();
            return;
        }
        Some(argument) => panic!("unknown argument {argument}; expected --coulomb or --mass-grid"),
    };
    let tail = |end| {
        if enhanced {
            tail_multiplier(ALPHA_D, end, 768) / end
        } else {
            1.0 / end
        }
    };
    let baseline_tail = tail(100.0);
    let baseline_density = |mass| density(mass, 14.0, 100.0, 1e-9, enhanced, baseline_tail);
    // Bisect in mass to reproduce the selected abundance. Repeat at earlier
    // initial and final x and tighter tolerance to test the inferred mass.
    let (mut lower, mut upper) = if enhanced {
        (12000.0, 24000.0)
    } else {
        (6000.0, 12000.0)
    };
    assert!(baseline_density(lower) < TARGET);
    assert!(baseline_density(upper) > TARGET);
    for _ in 0..34 {
        let middle = (lower + upper) / 2.0;
        if baseline_density(middle) < TARGET {
            lower = middle;
        } else {
            upper = middle;
        }
    }
    let mass = (lower + upper) / 2.0;
    let baseline = baseline_density(mass);
    let earlier_start = density(mass, 12.0, 60.0, 1e-10, enhanced, tail(60.0));
    assert!((baseline - TARGET).abs() < 1e-8);
    assert!((earlier_start - TARGET).abs() < 5e-7);
    let check_id = if enhanced { "DS-G50" } else { "DS-G41" };
    println!(
        "{check_id} CVODE M/TeV={:.9} Omega_h2={baseline:.11} alternative={earlier_start:.11}",
        mass / 1000.0
    );
}
