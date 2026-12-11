//! Phase-restored common-number response, at real subcontinuum frequencies.
//! All energy variables use the constant gap as their unit.
const SHELL: f64 = 0.02 / 0.000482919965;

struct Entry {
    energy: f64,
    measure: f64,
    density: f64,
    current: f64,
    phase: f64,
}

struct Shell {
    q: f64,
    entries: Vec<Entry>,
    current_contact: f64,
    phase_contact: f64,
}

impl Shell {
    fn new(q: f64, radial: usize) -> Self {
        let span = SHELL.asinh();
        let du = 2.0 * span / radial as f64;
        let angular = 120;
        let mut shell = Self {
            q,
            entries: Vec::with_capacity(radial * angular),
            current_contact: 0.0,
            phase_contact: 0.0,
        };
        for i in 0..radial {
            let u = -span + du * (i as f64 + 0.5);
            let xi = u.sinh();
            let measure = du * u.cosh() / angular as f64;
            for j in 0..angular {
                let y = (2.0 * j as f64 + 1.0) / angular as f64 - 1.0;
                let plus = xi + q * y / 2.0;
                let minus = xi - q * y / 2.0;
                let upper = 0.5 * 1.0_f64.atan2(plus);
                let lower = 0.5 * 1.0_f64.atan2(minus);
                let energy = plus.hypot(1.0) + minus.hypot(1.0);
                let density = -(upper + lower).sin();
                let current = y * (upper - lower).sin();
                let phase = -2.0 * (upper - lower).cos();
                assert!((energy * density - q * current - phase).abs() < 5e-13);
                if q > 0.0 {
                    shell.current_contact += measure * density * current / q;
                }
                shell.phase_contact += measure * density * phase;
                shell.entries.push(Entry {
                    energy,
                    measure,
                    density,
                    current,
                    phase,
                });
            }
        }
        shell
    }

    fn phase_inverse(&self, omega: f64) -> f64 {
        self.entries
            .iter()
            .map(|at| {
                // Subtract the phase contact inside the quadrature to keep the
                // acoustic root stable when frequency and momentum are small.
                let gap_numerator = omega.powi(2) * at.density - self.q * at.current * at.energy;
                at.measure * at.phase * gap_numerator / (at.energy.powi(2) - omega.powi(2))
            })
            .sum()
    }

    fn pole(&self) -> f64 {
        let (mut lo, mut hi) = (0.0, self.q);
        assert!(self.phase_inverse(lo) < 0.0 && self.phase_inverse(hi) > 0.0);
        for _ in 0..42 {
            let mid = (lo + hi) / 2.0;
            if self.phase_inverse(mid) > 0.0 {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        (lo + hi) / 2.0
    }

    fn tensor(&self, omega: f64) -> ([f64; 3], [f64; 3], f64) {
        let mut contact_subtracted = [0.0; 3];
        let mut phase_mixed = [0.0; 2];
        let mut phase_raw = 0.0;
        for entry in &self.entries {
            let Entry {
                energy,
                measure,
                density: a,
                current: b,
                phase: c,
            } = *entry;
            let scale = measure / (energy.powi(2) - omega.powi(2));
            contact_subtracted[0] += scale * a * a * energy;
            contact_subtracted[1] += scale * a * b * omega;
            contact_subtracted[2] += scale * b * b * energy;
            phase_mixed[0] += scale * a * c * omega;
            phase_mixed[1] += scale * b * c * energy;
            phase_raw += scale * c * c * energy;
        }
        contact_subtracted[2] -= self.current_contact;
        let phase = phase_raw - self.phase_contact;
        assert!((phase - self.phase_inverse(omega)).abs() < 2e-11);
        let [b0, bl] = phase_mixed;
        let conserved = [
            contact_subtracted[0] - b0 * b0 / phase,
            contact_subtracted[1] - b0 * bl / phase,
            contact_subtracted[2] - bl * bl / phase,
        ];
        let [d, mix, current] = conserved;
        let ward = (omega * d - self.q * mix)
            .abs()
            .max((omega * mix - self.q * current).abs());
        (contact_subtracted, conserved, ward)
    }
}

pub(super) fn run(curve: bool) {
    if curve {
        println!("q,omega,speed");
        for i in 1..=16 {
            let q = f64::from(i) * 0.05;
            let omega = Shell::new(q, 300).pole();
            println!("{q:.8},{omega:.12},{:.12}", omega / q);
        }
        return;
    }
    let q0 = Shell::new(0.0, 480);
    let (bare0, restored0, ward0) = q0.tensor(0.5);
    let shell = Shell::new(0.3, 480);
    let (bare, restored, ward) = shell.tensor(0.45);
    let speed = Shell::new(0.05, 480).pole() / 0.05;
    let omega = shell.pole();
    let fine = Shell::new(0.3, 960).pole();
    assert!(ward < 1e-10 && ward0 < 1e-10 && restored0[0].abs() < 1e-10);
    assert!((speed - 1.0 / 3.0_f64.sqrt()).abs() < 5e-4 && (fine - omega).abs() < 1e-8);
    println!("DS-B52 q0_raw_density={:.12} q0_restored_density={:.5e} q03_raw_density={:.12} q03_restored_density={:.12} max_ward_residual={:.4e}",
        bare0[0], restored0[0], bare[0], restored[0], ward.max(ward0));
    println!("DS-B53 small_q_speed_over_vf={speed:.12} omega_over_gap_at_q03={omega:.12} radial_grid_difference={:.4e}", (fine - omega).abs());
}
