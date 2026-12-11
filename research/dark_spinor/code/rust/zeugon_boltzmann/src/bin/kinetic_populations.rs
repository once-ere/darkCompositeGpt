//! Coupled chemical and kinetic evolution with a prescribed entropy history.
use cvode_rs::prelude::*;
use std::{any::Any, f64::consts::PI};
use zeugon_coulomb::thermal_enhancement;

const A: f64 = 0.1;
const MPL: f64 = 1.2209e19;
const EARLY_COUNT: f64 = 106.75;
const EARLY_RATIO: f64 = 0.5;
const PHOTON_T_EQ: f64 = 0.8e-9;
const PHOTON_T_NOW: f64 = 2.348e-13;
const OMEGA_RATIO: f64 = 0.685 / 0.315;
const TARGET: f64 = 0.12;
const CONVERSION: f64 = 2891.2 / 1.053672e-5;

fn window(temperature: f64, center: f64, width: f64) -> f64 {
    let x = (0.5 + (temperature / center).ln() / (2.0 * width)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn counts(temperature: f64) -> (f64, f64) {
    // Smooth illustrative visible-sector entropy and energy steps, as a
    // function of the dark radiation temperature in GeV.
    let common = 20.5 * window(temperature, 40.0, 0.65)
        + 24.5 * window(temperature, 0.8, 0.65)
        + 44.5 * window(temperature, 0.055, 0.65)
        + 6.5 * window(temperature, 0.027, 0.55);
    let electron = window(temperature, 0.00015, 0.65);
    (
        3.91 + 6.84 * electron + common,
        3.36 + 7.39 * electron + common,
    )
}

fn late_ratio() -> f64 {
    EARLY_RATIO * (3.91 / EARLY_COUNT).cbrt()
}

fn equilibrium(x: f64) -> f64 {
    6.0 * (x / (2.0 * PI)).powf(1.5) * (-x).exp() * EARLY_RATIO.powi(3)
        / (2.0 * PI.powi(2) * EARLY_COUNT / 45.0)
}

struct Reaction {
    mass: f64,
    lambda: f64,
    drag: bool,
    energy_moment: bool,
    capture: bool,
}

impl Reaction {
    fn new(mass: f64, drag: bool) -> Self {
        Self {
            mass,
            drag,
            energy_moment: false,
            capture: false,
            lambda: (PI / 45.0).sqrt() * EARLY_COUNT.sqrt() * MPL * (19.0 * PI * A.powi(2) / 9.0)
                / (EARLY_RATIO * mass),
        }
    }

    fn background(&self, x: f64) -> (f64, f64) {
        let td = self.mass / x;
        let (gs, gr) = counts(td);
        let ratio = EARLY_RATIO * (gs / EARLY_COUNT).cbrt();
        let late = late_ratio();
        let xeq = self.mass / (late * PHOTON_T_EQ);
        let xnow = self.mass / (late * PHOTON_T_NOW);
        let rad_late = 3.36 + 2.0 * late.powi(4);
        let matter = rad_late * (ratio / late).powi(4) * x / xeq;
        let vacuum = matter * OMEGA_RATIO * (x / xnow).powi(3);
        let total = gr + 2.0 * ratio.powi(4) + matter + vacuum;
        let h = (4.0 * PI.powi(3) / 45.0 * total).sqrt() * (td / ratio).powi(2) / MPL;
        let photon_rho = PI.powi(2) / 15.0 * td.powi(4);
        let thomson = 8.0 * PI * A.powi(2) / (3.0 * self.mass.powi(2));
        let drag_h = 4.0 * photon_rho * thomson / (3.0 * self.mass * h);
        let annihilation_factor =
            gs / EARLY_COUNT * EARLY_RATIO / ratio * (EARLY_COUNT / total).sqrt();
        (drag_h, annihilation_factor)
    }

    fn drag_crossing(&self, target: f64) -> f64 {
        let (mut lo, mut hi) = (20.0_f64.ln(), 1e10_f64.ln());
        for _ in 0..44 {
            let mid = (lo + hi) / 2.0;
            if self.background(mid.exp()).0 > target {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        ((lo + hi) / 2.0).exp()
    }
}

// The second moment averages w^2 S(v) with v=2w/sqrt(x_Z).
// Its strong-attraction leading term equals the leading zeroth moment.
fn thermal_energy_moment(x: f64) -> f64 {
    let c = PI * A * x.sqrt();
    let n = 192;
    let correction = |w: f64| {
        if w == 0.0 {
            return 0.0;
        }
        4.0 / PI.sqrt() * w.powi(4) * (-w * w).exp() * (c / w) / (c / w).exp_m1()
    };
    let h = 10.0 / f64::from(n);
    let mut sum = correction(0.0) + correction(10.0);
    for i in 1..n {
        let weight = if i % 2 == 0 { 2.0 } else { 4.0 };
        sum += weight * correction(f64::from(i) * h);
    }
    2.0 * c / PI.sqrt() + sum * h / 3.0
}

fn capture_moments(x: f64, x_k: f64) -> (f64, f64) {
    let n = 384;
    let step = 10.0 / f64::from(n);
    let mut value = [0.0; 2];
    for i in 1..=n {
        let w = f64::from(i) * step;
        let zeta = A * x_k.sqrt() / (2.0 * w);
        let som = 2.0 * PI * zeta / (-(-2.0 * PI * zeta).exp_m1());
        let wave = 512.0 / 3.0
            * (zeta / zeta.hypot(1.0)).powi(4)
            * (-4.0 * zeta * (1.0 / zeta).atan()).exp();
        let energy_over_bath = A.powi(2) * x / 4.0 + x / x_k * w * w;
        let stimulated = 1.0 / -(-energy_over_bath).exp_m1();
        let multiplicity = if i == n {
            1.0
        } else if i % 2 == 0 {
            2.0
        } else {
            4.0
        };
        let term =
            multiplicity * 4.0 / PI.sqrt() * w.powi(2) * (-w * w).exp() * stimulated * som * wave;
        value[0] += term;
        value[1] += term * w * w;
    }
    (value[0] * step / 3.0, value[1] * step / 3.0)
}

fn capture_efficiency(mass: f64, x: f64, equilibrium_capture: f64) -> f64 {
    let bound_mass = mass * (2.0 - A.powi(2) / 4.0);
    let thermal_ratio = (mass.powi(3) / (bound_mass * 2.0 * PI * x)).powf(1.5);
    let ion = PI * A.powi(2) / mass.powi(2)
        * equilibrium_capture
        * thermal_ratio
        * (-(A * A / 4.0) * x).exp();
    let width0 = 0.75 * mass * A.powi(5);
    let width2 = 0.8 * mass * A.powi(5);
    // Retain the ground-state spin-0 and spin-2 branches that decay to A^3 A^3.
    (width0 / (width0 + ion) + 5.0 * width2 / (width2 + ion)) / 9.0
}

fn derivative(t: f64, state: &N_Vector, rate: &N_Vector, data: &mut Option<Box<dyn Any>>) -> i32 {
    let reaction = data.as_ref().unwrap().downcast_ref::<Reaction>().unwrap();
    let state = N_VGetArrayPointer(state).unwrap();
    let mut rate = N_VGetArrayPointer(rate).unwrap();
    let x = t.exp();
    let (drag_h, factor) = reaction.background(x);
    let w = state[1];
    let kinetic_x = if reaction.drag { x * (-w).exp() } else { x };
    let ann_forward = thermal_enhancement(A, kinetic_x, 192);
    let (cap_forward, cap_energy, cap_inverse) = if reaction.capture {
        let cap_eq = capture_moments(x, x);
        let cap = if reaction.drag {
            capture_moments(x, kinetic_x)
        } else {
            cap_eq
        };
        let weight = 9.0 / 38.0 * capture_efficiency(reaction.mass, x, cap_eq.0);
        (weight * cap.0, weight * cap.1, weight * cap_eq.0)
    } else {
        (0.0, 0.0, 0.0)
    };
    let forward = ann_forward + cap_forward;
    let population = reaction.lambda * equilibrium(x) * state[0];
    let inverse = if x < 100.0 {
        (thermal_enhancement(A, x, 192) + cap_inverse) * population.powi(2)
    } else {
        0.0
    };
    rate[0] = factor / x * (forward - inverse);
    let heating = if reaction.energy_moment {
        factor / (3.0 * x * state[0])
            * (1.5 * forward - thermal_energy_moment(kinetic_x) - cap_energy)
    } else {
        0.0
    };
    rate[1] = if reaction.drag {
        -1.0 + 2.0 * drag_h * (-w).exp_m1() + heating
    } else {
        0.0
    };
    0
}

fn ok(flag: i32, name: &str) {
    assert_eq!(flag, 0, "{name}");
}

fn solve(
    mass: f64,
    drag: bool,
    start: f64,
    tolerance: f64,
    curve: bool,
    switch_rate: f64,
    energy_moment: bool,
    capture: bool,
) -> (f64, f64, f64) {
    let reaction = Reaction::new(mass, drag);
    let initial_u = 1.0 / (reaction.lambda * equilibrium(start));
    let kinetic_x = reaction.drag_crossing(1.0);
    let switch_t = reaction.drag_crossing(switch_rate).ln();
    assert!(switch_t > 100.0_f64.ln());
    let mut tight = drag;
    let lambda = reaction.lambda;
    let end = mass / (late_ratio() * PHOTON_T_NOW);
    let mut ctx = None;
    ok(SUNContext_Create(SUN_COMM_NULL, &mut ctx), "context");
    let ctx = ctx.expect("context");
    let state = N_VNew_Serial(2, &ctx).expect("vector");
    N_VGetArrayPointer(&state)
        .unwrap()
        .copy_from_slice(&[initial_u, 0.0]);
    let solver = CVodeCreate(CV_BDF, &ctx).expect("solver");
    ok(
        CVodeInit(&solver, derivative, start.ln(), &state),
        "initialization",
    );
    ok(
        CVodeSetUserData(
            &solver,
            Some(Box::new(Reaction {
                capture,
                ..Reaction::new(mass, false)
            })),
        ),
        "user data",
    );
    ok(
        CVodeSStolerances(&solver, tolerance, tolerance * 0.001),
        "tolerances",
    );
    ok(CVodeSetMaxNumSteps(&solver, 100_000), "step limit");
    let matrix = SUNDenseMatrix(2, 2, &ctx).expect("matrix");
    let linear = SUNLinSol_Dense(&state, &matrix, &ctx).expect("linear solver");
    ok(
        CVodeSetLinearSolver(&solver, &linear, Some(&matrix)),
        "linear solver",
    );
    let mut reached = start.ln();
    if curve {
        println!("x,dark_temperature_gev,kinetic_ratio,yield,drag_over_h");
    }
    for i in 1..=if curve { 160 } else { 1 } {
        let fraction = if curve { f64::from(i) / 160.0 } else { 1.0 };
        let t = start.ln() + fraction * (end / start).ln();
        if tight && t > switch_t {
            ok(
                CVode(&solver, switch_t, &state, &mut reached, CV_NORMAL),
                "tight-coupling integration",
            );
            N_VGetArrayPointer(&state).unwrap()[1] = -(0.5 / switch_rate).ln_1p();
            ok(
                CVodeReInit(&solver, switch_t, &state),
                "kinetic reinitialization",
            );
            ok(
                CVodeSetUserData(
                    &solver,
                    Some(Box::new(Reaction {
                        energy_moment,
                        capture,
                        ..Reaction::new(mass, true)
                    })),
                ),
                "kinetic user data",
            );
            tight = false;
        }
        ok(
            CVode(&solver, t, &state, &mut reached, CV_NORMAL),
            "CVODE integration",
        );
        if curve {
            let x = t.exp();
            let v = N_VGetArrayPointer(&state).unwrap();
            let ratio = v[1].exp();
            let drag_h = Reaction::new(mass, drag).background(x).0;
            println!(
                "{x:.12e},{:.12e},{ratio:.12e},{:.12e},{drag_h:.12e}",
                mass / x,
                1.0 / (lambda * v[0])
            );
        }
    }
    let v = N_VGetArrayPointer(&state).unwrap();
    let yield_now = 1.0 / (lambda * v[0]);
    (CONVERSION * mass * yield_now, mass / kinetic_x, yield_now)
}

fn fit(energy_moment: bool, capture: bool) -> f64 {
    let (mut lo, mut hi) = (10000.0, 26000.0);
    assert!(solve(lo, true, 14.0, 2e-8, false, 500.0, energy_moment, capture).0 < TARGET);
    assert!(solve(hi, true, 14.0, 2e-8, false, 500.0, energy_moment, capture).0 > TARGET);
    for _ in 0..29 {
        let m = (lo + hi) / 2.0;
        if solve(m, true, 14.0, 2e-8, false, 500.0, energy_moment, capture).0 < TARGET {
            lo = m;
        } else {
            hi = m;
        }
    }
    (lo + hi) / 2.0
}

fn main() {
    let arg = std::env::args().nth(1);
    let capture = matches!(arg.as_deref(), Some("--capture" | "--capture-curve"));
    let energy_moment = capture
        || matches!(
            arg.as_deref(),
            Some("--energy-moment" | "--energy-moment-curve")
        );
    let mass = fit(energy_moment, capture);
    if matches!(
        arg.as_deref(),
        Some("--curve" | "--energy-moment-curve" | "--capture-curve")
    ) {
        solve(mass, true, 14.0, 2e-9, true, 500.0, energy_moment, capture);
        return;
    }
    let (density, decoupling, population) =
        solve(mass, true, 14.0, 2e-9, false, 500.0, energy_moment, capture);
    let (_, _, pop_alt) = solve(
        mass,
        true,
        12.0,
        2e-10,
        false,
        250.0,
        energy_moment,
        capture,
    );
    if capture {
        let (without, _, _) = solve(mass, true, 14.0, 2e-9, false, 500.0, true, false);
        let x = 30000.0;
        let cap = capture_moments(x, x);
        let net_ratio = 9.0 / 38.0 * cap.0 * capture_efficiency(mass, x, cap.0)
            / thermal_enhancement(A, x, 192);
        let coefficient = 9.0 / 38.0 * 2.0 / 3.0 * (512.0 / 3.0) * (-4.0_f64).exp();
        assert!((net_ratio - coefficient).abs() < 0.01 && without > density);
        assert!((density - TARGET).abs() < 5e-7 && (pop_alt / population - 1.0).abs() < 2e-5);
        println!("DS-G87 mass_tev={:.9} omega_h2={density:.11} without_capture_omega_h2={without:.11} total_yield={population:.12e}", mass/1000.0);
        println!("DS-G88 capture_to_annihilation_at_x_30000={net_ratio:.12} cold_limit_ratio={coefficient:.12} binding_gev={:.12}", A*A*mass/4.0);
        return;
    }
    if energy_moment {
        let baseline = solve(mass, true, 14.0, 2e-9, false, 500.0, false, false).0;
        let x = 30000.0;
        let moment_ratio = thermal_energy_moment(x) / thermal_enhancement(A, x, 192);
        assert!((moment_ratio - 1.0).abs() < 1e-7);
        assert!(baseline < density && (density - TARGET).abs() < 5e-7);
        assert!((pop_alt / population - 1.0).abs() < 5e-6);
        println!("DS-G85 mass_tev={:.9} omega_h2={density:.11} no_heating_omega_h2={baseline:.11} total_yield={population:.12e} coulomb_second_to_first={moment_ratio:.12}", mass/1000.0);
        return;
    }
    let (forced, _, _) = solve(
        mass,
        false,
        14.0,
        2e-9,
        false,
        500.0,
        energy_moment,
        capture,
    );
    assert!((density - TARGET).abs() < 5e-7 && (pop_alt / population - 1.0).abs() < 5e-6);
    assert!(density < forced && decoupling < 0.1);
    println!("DS-G78 mass_tev={:.9} dark_kinetic_crossing_gev={decoupling:.12} omega_h2={density:.11} forced_kinetic_omega_h2={forced:.11} total_yield={population:.12e}",mass/1000.0);
    let late = late_ratio();
    let delta_neff = 8.0 / 7.0 * (11.0_f64 / 4.0).powf(4.0 / 3.0) * late.powi(4);
    println!("DS-G79 late_temperature_ratio={late:.12} dark_to_visible_photon_number_ratio={:.12} delta_neff={delta_neff:.12}",late.powi(3));
}
