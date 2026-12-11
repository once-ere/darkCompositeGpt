//! Neutral free Fermi surfaces and linearized pair gaps for a split Dirac adjoint.
const MASS: f64 = 5.0;

// Keep a sign-changing bracket around the chemical-potential or density
// constraint.
fn root(mut lo: f64, mut hi: f64, f: impl Fn(f64) -> f64) -> f64 {
    assert!(f(lo) < 0.0 && f(hi) > 0.0);
    for _ in 0..50 {
        let x = (lo + hi) / 2.0;
        if f(x) > 0.0 {
            hi = x;
        } else {
            lo = x;
        }
    }
    (lo + hi) / 2.0
}

// A charge component has Fermi radius sqrt(E^2-m^2) when occupied. The
// energy E includes the charge chemical potential.
fn radius(energy: f64, mass: f64) -> f64 {
    (energy * energy - mass * mass).max(0.0).sqrt()
}

// Equal radii of the opposite-charge components impose neutrality. Their two
// relativistic energies determine the mean and charge chemical potentials.
fn neutral(kc: f64, displacement: f64) -> (f64, f64, f64) {
    let plus = kc.hypot(MASS + displacement);
    let minus = kc.hypot(MASS - displacement);
    let mu = 0.5 * (plus + minus);
    let mu_q = 0.5 * (plus - minus);
    (mu, mu_q, radius(mu, MASS))
}

fn main() {
    let curve = std::env::args().nth(1).as_deref() == Some("--curve");
    if curve {
        println!("splitting,charged_kf,neutral_kf");
        for i in 0..=80 {
            let d = f64::from(i) / 80.0;
            let kc = root(0.0, 1.7, |p| {
                2.0 * p.powi(3) + neutral(p, d).2.powi(3) - 3.0
            });
            println!("{d:.10},{kc:.12},{:.12}", neutral(kc, d).2);
        }
        return;
    }
    for n in [1_u32, 2] {
        let d = if n == 1 {
            (23.0_f64 / 24.0).sqrt()
        } else {
            (31.0_f64 / 36.0).sqrt()
        };
        let kc = root(0.0, 1.7, |p| {
            2.0 * p.powi(3) + neutral(p, d).2.powi(3) - 3.0
        });
        let (mu, mu_q, k0) = neutral(kc, d);
        // Compare a different calculation at zero charge chemical potential,
        // with the same total population.
        let mu_unconstrained = root(MASS - d, 8.0, |chem| {
            [-1.0, 0.0, 1.0]
                .iter()
                .map(|q| radius(chem, MASS + q * d).powi(3))
                .sum::<f64>()
                - 3.0
        });
        assert!(mu_unconstrained < MASS);
        assert!((radius(mu + mu_q, MASS + d) - radius(mu - mu_q, MASS - d)).abs() < 1e-13);
        assert!((2.0 * kc.powi(3) + k0.powi(3) - 3.0).abs() < 1e-12);
        // The velocities on the equal-radius surfaces differ because the
        // masses differ. Minimize the linearized gapped dispersion to find
        // the excitation edge.
        let vp = kc / kc.hypot(MASS + d);
        let vm = kc / kc.hypot(MASS - d);
        let eta = (vp - vm) / (vp + vm);
        let edge = (1.0 - eta * eta).sqrt();
        let location = eta / edge;
        assert!((location.hypot(1.0) - eta * location - edge).abs() < 1e-13);
        println!("DS-B46 adjoints={n} mu={mu:.12} gauge_multiplier={mu_q:.12} charged_kf={kc:.12} neutral_kf={k0:.12} unconstrained_mu={mu_unconstrained:.12}");
        println!("DS-B47 adjoints={n} velocity_asymmetry={eta:.12} excitation_gap_over_input_gap={edge:.12}");
    }
}
