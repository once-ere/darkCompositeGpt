// DS-B85. The positive eigenvalue of a two-component static pairing kernel
// reaches one at the linear onset. Frequencies and masses use model units.
use sl2_normal_response::lindhard_factor;
use std::f64::consts::PI;

const M: f64 = 3.0;
const KF: f64 = 2.0;
const MU: f64 = KF * KF / (2.0 * M);
const G2: f64 = 0.16;
const MASS_SQUARED: f64 = 0.64;
const CHI0: f64 = G2 * 4.0 * M * KF / (PI * PI);

// Each node carries a momentum, the absolute energy relative to the
// Fermi surface, and the linearized gap integration weight before tanh.
struct Node {
    p: f64,
    energy: f64,
    weight: f64,
}

fn nodes(scale: usize, log_cutoff: f64, momentum_cap: Option<f64>) -> Vec<Node> {
    let mut result = Vec::new();
    for side in [-1.0, 1.0] {
        // The variable u=log(mu/|xi|) resolves the narrow pairing shell.
        // Set u=t^2 near u=0 to smooth the endpoint p=0 of the inner side.
        for (left, right, count, square) in [
            (0.0, 4.0, 14 * scale, true),
            (16.0, log_cutoff, 40 * scale, false),
        ] {
            let step = (right - left) / count as f64;
            for index in 0..count {
                let x = left + (index as f64 + 0.5) * step;
                let (u, jacobian) = if square { (x * x, 2.0 * x) } else { (x, 1.0) };
                let energy = MU * (-u).exp();
                let p = (2.0 * M * (MU + side * energy)).sqrt();
                let weight = M * p * jacobian * step / (4.0 * PI * PI);
                result.push(Node { p, energy, weight });
            }
        }
    }
    let edge = KF * 2.0_f64.sqrt();
    // Map the outer momentum interval to a finite coordinate without
    // imposing a hard ultraviolet cap in the primary calculation.
    let top = momentum_cap.map_or(1.0, |cap| (cap - edge) / (1.0 + cap - edge));
    let step = top / (36 * scale) as f64;
    for i in 0..(36 * scale) {
        let t = (i as f64 + 0.5) * step;
        let p = edge + t / (1.0 - t);
        let energy = p * p / (2.0 * M) - MU;
        let weight = step * (p / (1.0 - t)).powi(2) / (4.0 * PI * PI * energy);
        result.push(Node { p, energy, weight });
    }
    result
}

// Transfer squared s lies between (k-p)^2 and (k+p)^2. Integrate the
// screened density interaction in log(s+chi(0)). Split at q=2*k_F,
// where the static polarization is continuous but its slope diverges.
fn kernel(k: f64, p: f64, panels: usize) -> (f64, f64) {
    let s_min = (k - p).powi(2);
    let ds = 4.0 * k * p;
    let x_min = (s_min + CHI0).ln();
    let dx = (ds / (s_min + CHI0)).ln_1p();
    let middle = ((16.0 + CHI0).ln() - x_min).clamp(0.0, dx);
    let mut screened = 0.0;
    for (lo, hi) in [(0.0, middle), (middle, dx)] {
        let step = (hi - lo) / panels as f64;
        for i in 0..panels {
            let shift = lo + (i as f64 + 0.5) * step;
            let s = s_min + (s_min + CHI0) * shift.exp_m1();
            let chi = CHI0 * lindhard_factor(s.sqrt() / (2.0 * KF));
            screened += step * (s + CHI0) / (s + chi);
        }
    }
    let massive = G2 * (ds / (s_min + MASS_SQUARED)).ln_1p() / ds;
    (G2 * screened / ds, 2.0_f64.sqrt() * massive)
}

struct Gap {
    grid: Vec<Node>,
    entries: Vec<(f64, f64)>,
}

impl Gap {
    fn new(grid: Vec<Node>, panels: usize) -> Self {
        let n = grid.len();
        let mut entries = vec![(0.0, 0.0); n * n];
        for (i, row) in grid.iter().enumerate() {
            for (j, column) in grid[..=i].iter().enumerate() {
                let entry = kernel(row.p, column.p, panels);
                entries[i * n + j] = entry;
                entries[j * n + i] = entry;
            }
        }
        Self { grid, entries }
    }

    fn eigenvalue(&self, z: f64) -> f64 {
        let n = self.grid.len();
        let t = MU * (-z).exp();
        let weights: Vec<_> = self
            .grid
            .iter()
            .map(|p| p.weight * (p.energy / (2.0 * t)).tanh())
            .collect();

        // Change the phase of the neutral basis vector to make all
        // attractive-kernel entries nonnegative. Iterate both components
        // together and normalize in the maximum norm after each step.
        let mut old = vec![(1.0, 1.0); n];
        let mut next = vec![(0.0, 0.0); n];
        for _ in 0..160 {
            let mut lambda: f64 = 0.0;
            for (row, value) in self.entries.chunks_exact(n).zip(&mut next) {
                let (mut charged, mut neutral) = (0.0, 0.0);
                for ((&(b, a), &(c, d)), &weight) in row.iter().zip(&old).zip(&weights) {
                    charged += weight * (b * c + a * d);
                    neutral += weight * a * c;
                }
                *value = (charged, neutral);
                lambda = lambda.max(charged).max(neutral);
            }
            let mut distance: f64 = 0.0;
            for (updated, previous) in next.iter_mut().zip(&old) {
                updated.0 /= lambda;
                updated.1 /= lambda;
                distance = distance
                    .max((updated.0 - previous.0).abs())
                    .max((updated.1 - previous.1).abs());
            }
            if distance < 2.0e-13 {
                return lambda;
            }
            std::mem::swap(&mut next, &mut old);
        }
        panic!("Power iteration did not converge");
    }

    fn onset(&self) -> f64 {
        let (mut low, mut high) = (15.0, 100.0);
        assert!(self.eigenvalue(low) < 1.0 && self.eigenvalue(high) > 1.0);
        for _ in 0..40 {
            let middle = (low + high) / 2.0;
            if self.eigenvalue(middle) < 1.0 {
                low = middle;
            } else {
                high = middle;
            }
        }
        (low + high) / 2.0
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--retarded-onset") {
        retarded_onset();
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--retarded-bound") {
        retarded_bound();
        return;
    }
    println!("DS-B85 scale,log_energy_cutoff,momentum_cap,z_at_onset,temperature_at_onset");
    for (scale, u, cap) in [
        (1, 120.0, None),
        (2, 120.0, None),
        (3, 120.0, None),
        (3, 160.0, None),
        (3, 120.0, Some(8.0)),
        (3, 120.0, Some(32.0)),
    ] {
        let gap = Gap::new(nodes(scale, u, cap), 24 * scale);
        let z = gap.onset();
        println!(
            "{scale},{u:.0},{:.0},{z:.9},{:.9e}",
            cap.unwrap_or(0.0),
            MU * (-z).exp()
        );
    }

    let gap = Gap::new(nodes(3, 120.0, None), 72);
    println!("DS-B85 z,leading_eigenvalue");
    for z in [20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0] {
        println!("{z:.0},{:.9}", gap.eigenvalue(z));
    }
}

// DS-B89. The screened density and massive exchange are bounded by
// unscreened static Coulomb exchange. The two-component charge matrix
// has largest eigenvalue 2, which supplies the multiplier below.
fn operator_bound(temperature: f64) -> (f64, f64, f64) {
    let t = 2.0 * temperature / MU;
    let cap = (1.0 + t).sqrt() / t;
    let ell = (2.0 * cap).asinh();
    let log_integral_bound = 1.0 + ell + 0.5 * ell * ell;
    let prefactor = 2.0 * G2 * KF / (8.0 * PI * PI * MU);
    (prefactor * log_integral_bound, cap, ell)
}

fn retarded_bound() {
    let prefactor = 2.0 * G2 * KF / (8.0 * PI * PI * MU);
    let ell_at_one = (2.0 / prefactor - 1.0).sqrt() - 1.0;
    let cap_at_one = ell_at_one.sinh() / 2.0;
    let t_at_one = 2.0 / ((1.0 + 4.0 * cap_at_one.powi(2)).sqrt() - 1.0);
    let temperature_at_one = MU * t_at_one / 2.0;
    assert!((operator_bound(temperature_at_one).0 - 1.0).abs() < 1e-12);
    assert!(operator_bound(0.006).0 < 0.257);

    println!("DS-B89 temperature,closed_norm_bound,integrated_envelope_bound");
    for temperature in [1e-6, 1e-5, 2e-5, 1e-4, 1e-3, 0.006, 0.02, 0.1] {
        let (bound, cap, ell) = operator_bound(temperature);
        let x0 = (-ell).exp();
        // The envelope's tail has exact integral ell^2/2. Integrate the
        // core by putting x=x0*s^2, which smooths its log endpoint.
        let panels = 32_768;
        let step = 1.0 / f64::from(panels);
        let core = 4.0
            * cap
            * step
            * (0..panels)
                .map(|index| {
                    let s = (f64::from(index) + 0.5) * step;
                    let x = x0 * s * s;
                    -2.0 * x0 * s * x.ln() / (1.0 - x * x)
                })
                .sum::<f64>();
        let integrated = prefactor * (ell * ell / 2.0 + core);
        assert!(integrated <= bound + 1e-9);
        println!("{temperature:.9e},{bound:.12},{integrated:.12}");
    }
    println!("DS-B89 closed_bound_equals_one={temperature_at_one:.12e}");
}

// DS-B90. Uniform lower bound for the angular mean on a nonzero-width
// energy shell. Replace transfer endpoints separately and use the largest
// possible denominator 4*k*p in the angular prefactor.
fn shell_exchange(p_min: f64, p_max: f64, mass_sq: f64) -> f64 {
    let lower = (p_max - p_min).powi(2) + mass_sq;
    let upper = (2.0 * p_min).powi(2) + mass_sq;
    G2 * (upper / lower).ln() / (4.0 * p_max * p_max)
}

// Trial amplitude is constant on |xi| <= shell, |omega| <= omega_cap,
// with its two components chosen along the positive charge eigenvector.
fn retarded_trial(temperature: f64, shell: f64, omega_cap: f64) -> f64 {
    let thermal_floor = 8.0;
    assert!(temperature * thermal_floor < shell && PI * temperature < omega_cap);
    let p_min = (2.0 * M * (MU - shell)).sqrt();
    let p_max = (2.0 * M * (MU + shell)).sqrt();
    let density = shell_exchange(p_min, p_max, CHI0);
    let massive = shell_exchange(p_min, p_max, MASS_SQUARED + 4.0 * omega_cap * omega_cap);
    let eigenvalue = (density + (density * density + 8.0 * massive * massive).sqrt()) / 2.0;
    // For the tail in Matsubara frequency, convexity bounds midpoint
    // samples of 1/omega^2 above Omega by the enclosing integral.
    let shell_weight =
        (0.5_f64 * thermal_floor).tanh() * (shell / (thermal_floor * temperature)).ln();
    let omitted = 2.0 * shell / (PI * (omega_cap - PI * temperature));
    eigenvalue * (M * p_min / (2.0 * PI * PI)) * (shell_weight - omitted).max(0.0)
}

fn retarded_onset() {
    // These fixed shell and probe-frequency intervals specify a trial
    // function only; they do not truncate the operator.
    let shell = 0.025_f64;
    let omega_cap = 0.12_f64;
    println!("DS-B90 z,temperature,lower_bound,upper_bound");
    for z in [10.0_f64, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0] {
        let temperature = MU * (-z).exp();
        println!(
            "{z:.0},{temperature:.12e},{:.12},{:.12}",
            retarded_trial(temperature, shell, omega_cap),
            operator_bound(temperature).0
        );
    }
    let (mut left, mut right) = (10.0_f64, 100.0_f64);
    assert!(retarded_trial(MU * (-10.0_f64).exp(), shell, omega_cap) < 1.0);
    assert!(retarded_trial(MU * (-100.0_f64).exp(), shell, omega_cap) > 1.0);
    for _ in 0..60 {
        let z = (left + right) / 2.0;
        if retarded_trial(MU * (-z).exp(), shell, omega_cap) < 1.0 {
            left = z;
        } else {
            right = z;
        }
    }
    let z = (left + right) / 2.0;
    println!(
        "DS-B90 lower_bound_equals_one z={z:.12} T={:.12e}",
        MU * (-z).exp()
    );
}
