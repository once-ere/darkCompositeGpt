use std::f64::consts::PI;

// DS-B75 and DS-B76. Natural units with a nonrelativistic band. MU is the
// fixed chemical potential and TRANSFER is the momentum used for the
// separate response diagnostic.
const MASS: f64 = 3.0;
const MU: f64 = 0.7356548841607255;
const TEMPERATURE: f64 = 0.006;
const TRANSFER: f64 = 0.8;
const CHARGE_SQUARED: f64 = 0.15;
const SPEED: f64 = 4.0;
const TARGET_INSTANTANEOUS_GAP: f64 = 0.025;
const TRANSVERSE_STRENGTH: f64 = 0.042;

fn xi(k: f64) -> f64 {
    k * k / (2.0 * MASS) - MU
}
// The separable gap is a frequency profile times this radial form factor.
// It equals one at the Fermi momentum and decays as k^-4.
fn form(k: f64) -> f64 {
    1.0 / (1.0 + (0.5 * (k * k - 2.0 * MASS * MU)).powi(2))
}
fn fermion(n: usize) -> f64 {
    (2 * n + 1) as f64 * PI * TEMPERATURE
}
fn boson(m: usize) -> f64 {
    (2 * m) as f64 * PI * TEMPERATURE
}
// Evaluate the Fermi distribution with exp(-|e|/T), avoiding overflow for
// positive energy far above the Fermi surface.
fn occupation(e: f64) -> f64 {
    let r = (-e.abs() / TEMPERATURE).exp();
    if e >= 0.0 {
        r / (1.0 + r)
    } else {
        1.0 / (1.0 + r)
    }
}

#[derive(Clone, Copy)]
struct Radial {
    xi: f64,
    w: f64,
    measure: f64,
}
impl Radial {
    fn new(k: f64, measure: f64) -> Self {
        Self {
            xi: xi(k),
            w: form(k),
            measure,
        }
    }
    // Sum the constant-gap reference propagator analytically over both
    // frequency signs. The radial weight already includes the spherical
    // phase-space factor.
    fn sum(self, d: f64) -> f64 {
        let e = self.xi.hypot(self.w * d);
        self.measure * self.w * self.w * d * (e / (2.0 * TEMPERATURE)).tanh() / (2.0 * e)
    }
    // Combine the zero-temperature coherence contribution with the thermal
    // occupations. Rationalization avoids subtracting two nearby values on
    // the empty side of the band.
    fn ref_density(self, d: f64) -> f64 {
        let gap = self.w * d;
        let e = self.xi.hypot(gap);
        let v = if self.xi > 0.0 {
            gap * gap / (e * (e + self.xi))
        } else {
            1.0 - self.xi / e
        };
        self.measure * (v + 2.0 * self.xi / e * occupation(e))
    }
}

struct Transfer {
    q: f64,
    angular_weight: f64,
    pair: Vec<(Radial, Radial, f64)>,
}

struct Grid {
    radial: Vec<Radial>,
    transfer: Vec<Transfer>,
    n: usize,
    samples: Vec<usize>,
    g0: f64,
}

#[derive(Clone, Copy)]
// Real coefficients of the particle-hole propagator's frequency,
// dispersion, and anomalous terms after division by their common
// denominator.
struct G {
    t: f64,
    z: f64,
    x: f64,
}
impl G {
    fn from(omega: f64, xi: f64, delta: f64) -> Self {
        let den = 1.0 / (omega * omega + xi * xi + delta * delta);
        Self {
            t: omega * den,
            z: xi * den,
            x: delta * den,
        }
    }
    // The product of the two imaginary frequency terms changes sign when
    // the original fermion frequencies have opposite signs. The other
    // coefficients are even.
    fn trace(self, other: Self, same_sign: bool) -> f64 {
        let t = if same_sign {
            -self.t * other.t
        } else {
            self.t * other.t
        };
        2.0 * (t + self.z * other.z + self.x * other.x)
    }
}

// The positive fermion index labels the anomalous amplitude and the
// coefficient Z multiplying its frequency. Outside the solved window use
// the constant gap and Z=1.
struct Profile {
    constant: f64,
    gap: Vec<f64>,
    normal: Vec<f64>,
}
#[derive(Clone)]
struct Response {
    kt: Vec<f64>,
    density: f64,
    photon: Vec<f64>,
    vertex: Vec<f64>,
    exchange: Vec<f64>,
}
struct Result {
    profile: Profile,
    response: Response,
    residual: f64,
    steps: usize,
}

impl Grid {
    fn new(
        n: usize,
        panels: usize,
        angles: usize,
        q_panels: usize,
        radius: Option<f64>,
        stride: usize,
    ) -> Self {
        let kf = (2.0 * MASS * MU).sqrt();
        let hi = radius.map_or(1.0, |r| (r - kf) / (1.0 + r - kf));
        // Split radial quadrature at k_F. The map k=k_F+t/(1-t) covers the
        // upper half-line when its upper coordinate is one.
        let points: Vec<_> = (0..panels)
            .map(|i| {
                let x = (i as f64 + 0.5) / panels as f64;
                (kf * x, kf / panels as f64)
            })
            .chain((0..panels).map(|i| {
                let t = (i as f64 + 0.5) * hi / panels as f64;
                (kf + t / (1.0 - t), hi / (1.0 - t).powi(2) / panels as f64)
            }))
            .collect();
        let radial: Vec<_> = points
            .iter()
            .map(|&(k, dk)| Radial::new(k, dk * k * k / (2.0 * PI * PI)))
            .collect();
        // At transfer magnitude q, pair momenta are k plus or minus q/2.
        // The positive-cosine quadrature uses reflection symmetry and the
        // weight includes the azimuthal average of the squared transverse
        // current.
        let create_transfer = |q: f64, angular_weight: f64| {
            let pair = points
                .iter()
                .zip(&radial)
                .flat_map(|(&(k, _), r)| {
                    (0..angles).map(move |j| {
                        let u = (j as f64 + 0.5) / angles as f64;
                        let norm = k * k + q * q / 4.0;
                        let plus = (norm + k * q * u).sqrt();
                        let minus = (norm - k * q * u).sqrt();
                        let weight =
                            r.measure * k * k * (1.0 - u * u) / (2.0 * MASS * MASS * angles as f64);
                        (Radial::new(plus, 0.0), Radial::new(minus, 0.0), weight)
                    })
                })
                .collect();
            Transfer {
                q,
                angular_weight,
                pair,
            }
        };
        // Fermi-surface projection. For y=q²/(4 kF²), the transverse
        // current factor weights the normalized angular measure by 2(1-y).
        // Set y=x^4 to resolve small transfers.
        let mut transfer = vec![create_transfer(TRANSFER, 0.0)];
        for i in 0..q_panels {
            let x = (i as f64 + 0.5) / q_panels as f64;
            transfer.push(create_transfer(
                2.0 * kf * x * x,
                8.0 * x.powi(3) * (1.0 - x.powi(4)) / q_panels as f64,
            ));
        }
        let total_weight: f64 = transfer.iter().map(|t| t.angular_weight).sum();
        for t in &mut transfer {
            t.angular_weight /= total_weight;
        }
        let mut samples: Vec<_> = (0..=16.min(4 * n)).collect();
        samples.extend(((17)..4 * n).step_by(stride));
        samples.push(4 * n);
        let calibration: f64 = radial.iter().map(|r| r.sum(TARGET_INSTANTANEOUS_GAP)).sum();
        // Calibration depends on the infinite-domain *reference* model and
        // is supplied once on all grids below; expect convergence to it.
        Self {
            radial,
            transfer,
            n,
            samples,
            g0: TARGET_INSTANTANEOUS_GAP / calibration,
        }
    }

    // Diagonalize the reference particle-hole propagators at the two
    // shifted momenta. Sum the four transitions between signed energies,
    // using the derivative of the occupation for coincident energies at
    // zero transfer frequency.
    fn reference_ring(plus: Radial, minus: Radial, d: f64, omega: f64) -> f64 {
        let (dp, dm) = (plus.w * d, minus.w * d);
        let (ep, em) = (plus.xi.hypot(dp), minus.xi.hypot(dm));
        let dot = (plus.xi * minus.xi + dp * dm) / (ep * em);
        let mut sum = 0.0;
        for s in [-1.0, 1.0] {
            for t in [-1.0, 1.0] {
                let (a, b) = (s * ep, t * em);
                let delta = b - a;
                let fa = occupation(a);
                let ratio = if omega == 0.0 && delta.abs() < 1e-10 {
                    fa * (1.0 - fa) / TEMPERATURE
                } else {
                    (fa - occupation(b)) * delta / (delta * delta + omega * omega)
                };
                sum += 0.5 * (1.0 + s * t * dot) * ratio;
            }
        }
        sum
    }

    // Keep the analytically summed instantaneous reference term on the
    // infinite frequency lattice. Inside the cutoff add only the
    // difference of the updated and reference propagators.
    fn radial_sums(&self, p: &Profile) -> (f64, Vec<f64>, Vec<f64>, f64) {
        let mut anomaly = vec![0.0; 3 * self.n];
        let mut normal = vec![0.0; 3 * self.n];
        let mut total_reference = 0.0;
        let mut density = 0.0;
        for &r in &self.radial {
            total_reference += r.sum(p.constant);
            density += r.ref_density(p.constant);
            let delta0 = r.w * p.constant;
            for (i, (sample, normal_sample)) in anomaly.iter_mut().zip(&mut normal).enumerate() {
                let w = fermion(i);
                let d = p.gap.get(i).copied().unwrap_or(p.constant);
                let delta = r.w * d;
                let dressed_w = w * p.normal.get(i).copied().unwrap_or(1.0);
                let actual = 1.0 / (dressed_w * dressed_w + r.xi * r.xi + delta * delta);
                *normal_sample += r.measure * r.w * r.w * dressed_w * actual;
                *sample += r.measure * r.w * r.w * d * actual;
                if i < self.n {
                    let reference = 1.0 / (w * w + r.xi * r.xi + delta0 * delta0);
                    total_reference += 2.0
                        * TEMPERATURE
                        * r.measure
                        * r.w
                        * r.w
                        * (d * actual - p.constant * reference);
                    density -= 4.0 * TEMPERATURE * r.measure * r.xi * (actual - reference);
                }
            }
        }
        (total_reference, anomaly, normal, density)
    }

    fn response_at(&self, transfer: &Transfer, p: &Profile, density: f64) -> Response {
        let mut sampled = vec![0.0; self.samples.len()];
        let n = self.n as isize;
        let index = |i: isize| if i < 0 { (-i - 1) as usize } else { i as usize };
        let size = 5 * self.n;
        let mut pos_ref = vec![G::from(1.0, 0.0, 0.0); size];
        let mut neg_ref = pos_ref.clone();
        let mut pos = pos_ref.clone();
        let mut neg = pos_ref.clone();
        for &(plus, minus, weight) in &transfer.pair {
            for i in 0..size {
                let w = fermion(i);
                let d = p.gap.get(i).copied().unwrap_or(p.constant);
                pos_ref[i] = G::from(w, plus.xi, plus.w * p.constant);
                neg_ref[i] = G::from(w, minus.xi, minus.w * p.constant);
                let dressed = w * p.normal.get(i).copied().unwrap_or(1.0);
                pos[i] = G::from(dressed, plus.xi, plus.w * d);
                neg[i] = G::from(dressed, minus.xi, minus.w * d);
            }
            for (&m, slot) in self.samples.iter().zip(&mut sampled) {
                let mut difference = 0.0;
                // Sum the two finite windows in their union; outside both,
                // the completed G equals its reference exactly.
                let m_signed = m as isize;
                let lower = -n - m_signed;
                for j in lower..n {
                    let shifted = j + m_signed;
                    if (j < -n || j >= n) && (shifted < -n || shifted >= n) {
                        continue;
                    }
                    let same_sign = (j < 0) == (shifted < 0);
                    difference += pos[index(shifted)].trace(neg[index(j)], same_sign)
                        - pos_ref[index(shifted)].trace(neg_ref[index(j)], same_sign);
                }
                *slot += weight
                    * (-Self::reference_ring(plus, minus, p.constant, boson(m))
                        + TEMPERATURE * difference);
            }
        }
        let mut k = Vec::new();
        let (mut photon, mut vertex, mut exchange) = (Vec::new(), Vec::new(), Vec::new());
        // Interpolate sampled boson indices linearly and add the
        // diamagnetic density/mass. Invert the Maxwell and auxiliary-
        // current block to obtain the propagator, induced vertex, and
        // common-current exchange.
        let mut bracket = 0;
        for m in 0..=4 * self.n {
            while m > self.samples[bracket + 1] {
                bracket += 1;
            }
            let lo = self.samples[bracket];
            let hi = self.samples[bracket + 1];
            let a = (m - lo) as f64 / (hi - lo) as f64;
            let kt = density / MASS + (1.0 - a) * sampled[bracket] + a * sampled[bracket + 1];
            let omega = boson(m);
            let maxwell =
                (transfer.q * transfer.q + (omega / SPEED).powi(2)) / (4.0 * PI * CHARGE_SQUARED);
            let compliance = 0.7 / (1.0 + (omega / 0.15).powi(2));
            let v = 1.0 / (1.0 + compliance * kt);
            let d = 1.0 / (maxwell + v * kt);
            let bare_total = 1.0 / maxwell + compliance;
            let w = 1.0 / (1.0 / bare_total + kt);
            assert!(v > 0.0 && d > 0.0 && w > 0.0);
            assert!((w - (v * v * d + compliance * v)).abs() < 3e-14 * w.max(1.0));
            k.push(kt);
            photon.push(d);
            vertex.push(v);
            exchange.push(w);
        }
        Response {
            kt: k,
            density,
            photon,
            vertex,
            exchange,
        }
    }

    // Keep the diagnostic photon and vertex at the specified transfer. The
    // exchange of the gap equation is instead averaged over Fermi-surface
    // transfers.
    fn response(&self, p: &Profile, density: f64) -> Response {
        let mut response = self.response_at(&self.transfer[0], p, density);
        response.exchange.fill(0.0);
        for t in &self.transfer[1..] {
            let at = self.response_at(t, p, density);
            for (sum, value) in response.exchange.iter_mut().zip(at.exchange) {
                *sum += t.angular_weight * value;
            }
        }
        response
    }

    fn solve(&self, g0: f64, frozen: Option<&Response>, source: f64) -> Result {
        self.solve_with_tolerance(g0, frozen, source, 2e-10)
    }

    fn solve_with_tolerance(
        &self,
        g0: f64,
        frozen: Option<&Response>,
        source: f64,
        tolerance: f64,
    ) -> Result {
        let mut p = Profile {
            constant: TARGET_INSTANTANEOUS_GAP,
            gap: vec![TARGET_INSTANTANEOUS_GAP; self.n],
            normal: vec![1.0; self.n],
        };
        for steps in 1..=280 {
            let (sum, f, normal, density) = self.radial_sums(&p);
            let response = frozen
                .cloned()
                .unwrap_or_else(|| self.response(&p, density));
            let constant = source + g0 * sum;
            // Fold positive and negative internal fermion frequencies.
            // Even anomalous terms add the two exchanges; odd frequency
            // terms subtract them in the normal update.
            let next: Vec<_> = (0..self.n)
                .map(|i| {
                    let transverse: f64 = f
                        .iter()
                        .enumerate()
                        .map(|(j, &value)| {
                            (response.exchange[i.abs_diff(j)] + response.exchange[i + j + 1])
                                * value
                        })
                        .sum();
                    constant - TRANSVERSE_STRENGTH * TEMPERATURE * transverse
                })
                .collect();
            let next_normal: Vec<_> = (0..self.n)
                .map(|i| {
                    let retarded: f64 = normal
                        .iter()
                        .enumerate()
                        .map(|(j, &value)| {
                            (response.exchange[i.abs_diff(j)] - response.exchange[i + j + 1])
                                * value
                        })
                        .sum();
                    1.0 + TRANSVERSE_STRENGTH * TEMPERATURE * retarded / fermion(i)
                })
                .collect();
            // Compare the undamped map with the iterate before mixing. A
            // small change of a mixed iterate alone would understate the
            // equation residual.
            let residual = next
                .iter()
                .chain(&next_normal)
                .zip(p.gap.iter().chain(&p.normal))
                .map(|(&a, &b)| (a - b).abs())
                .fold((p.constant - constant).abs(), f64::max);
            if residual < tolerance {
                return Result {
                    profile: p,
                    response,
                    residual,
                    steps,
                };
            }
            for (old, new) in p.gap.iter_mut().zip(next) {
                *old = 0.25 * (*old) + 0.75 * new;
            }
            for (old, new) in p.normal.iter_mut().zip(next_normal) {
                *old = 0.25 * (*old) + 0.75 * new;
            }
            p.constant = 0.25 * p.constant + 0.75 * constant;
        }
        panic!("paired feedback did not converge");
    }
}

// Solve again at opposite pair-source increments. The centered difference
// tests the derivative of each response, including the chain rule through
// the self-consistent polarization.
fn probe_response(g0: f64) {
    let grid = Grid::new(32, 48, 12, 6, None, 4);
    let point = grid.solve_with_tolerance(g0, None, 0.0, 2e-13);
    let d = point.response.photon[0];
    let v = point.response.vertex[0];
    println!("pair_source_step,dphi0_dh,dZ0_dh,dK0_dh,dD0_dh,dvertex0_dh,D_chain_residual,vertex_chain_residual");
    for h in [0.00001, 0.000005] {
        let plus = grid.solve_with_tolerance(g0, None, h, 2e-13);
        let minus = grid.solve_with_tolerance(g0, None, -h, 2e-13);
        let difference = |a: f64, b: f64| (a - b) / (2.0 * h);
        let dphi = difference(plus.profile.gap[0], minus.profile.gap[0]);
        let dz = difference(plus.profile.normal[0], minus.profile.normal[0]);
        let dk = difference(plus.response.kt[0], minus.response.kt[0]);
        let dd = difference(plus.response.photon[0], minus.response.photon[0]);
        let dv = difference(plus.response.vertex[0], minus.response.vertex[0]);
        let d_error = (dd + d * d * v * v * dk).abs();
        let v_error = (dv + 0.7 * v * v * dk).abs();
        assert!(
            dk.abs() > 1e-4 && d_error < 1e-4 && v_error < 1e-5,
            "dk={dk:.6e} d_error={d_error:.6e} v_error={v_error:.6e}"
        );
        println!("{h},{dphi:.12},{dz:.12},{dk:.12},{dd:.12},{dv:.12},{d_error:.4e},{v_error:.4e}");
    }
}

fn main() {
    // Fix the coupling on a common, unbounded calibration grid. Every
    // reported regulator keeps it constant.
    let g0 = Grid::new(5, 192, 4, 2, None, 4).g0;
    let mode = std::env::args().nth(1);
    if mode.as_deref() == Some("--probe") {
        probe_response(g0);
        return;
    }
    let specs: &[(usize, usize, usize, usize, Option<f64>, usize)] = match mode.as_deref() {
        Some("--quick") => &[(20, 36, 8, 4, None, 6)],
        Some("--fine") => &[(64, 64, 16, 8, None, 3)],
        Some("--extra-cutoffs") => &[
            (80, 36, 8, 4, None, 6),
            (112, 36, 8, 4, None, 6),
            (32, 48, 12, 6, Some(8.0), 4),
            (32, 48, 12, 6, Some(18.0), 4),
        ],
        Some("--frequencies" | "--bosons") => &[(32, 48, 12, 6, None, 4)],
        _ => &[
            (20, 36, 8, 4, None, 6),
            (32, 36, 8, 4, None, 6),
            (48, 36, 8, 4, None, 6),
            (32, 48, 12, 6, Some(12.0), 4),
            (32, 48, 12, 6, None, 4),
        ],
    };
    let frequencies = mode.as_deref() == Some("--frequencies");
    let bosons = mode.as_deref() == Some("--bosons");
    if bosons {
        println!("index,omega_boson,K_at_q,D_at_q,vertex_at_q,projected_exchange");
    } else if frequencies {
        println!("index,omega_fermion,phi,Z,phi_over_Z,phi_infinite,omega_boson,K_at_q,D_at_q,vertex_at_q,projected_exchange");
    } else {
        println!("fermion_half_window,radial_panels_per_side,angles,q_panels,radius,boson_stride,g0,steps,residual,phi_n0,phi_n5,phi_infinite,Z0,gap0,frozen_gap0,density,kt_m0,D_m0,v_m0,projected_exchange_m0,D_m8,v_m8");
    }
    for &(n, radial, angles, q_panels, radius, stride) in specs {
        let grid = Grid::new(n, radial, angles, q_panels, radius, stride);
        let reference = Profile {
            constant: TARGET_INSTANTANEOUS_GAP,
            gap: vec![TARGET_INSTANTANEOUS_GAP; n],
            normal: vec![1.0; n],
        };
        let (_, _, _, density) = grid.radial_sums(&reference);
        let frozen = grid.response(&reference, density);
        let control = grid.solve(g0, Some(&frozen), 0.0);
        let solved = grid.solve(g0, None, 0.0);
        let r = &solved.response;
        let z = solved.profile.normal[0];
        let gap = solved.profile.gap[0] / z;
        assert!(gap > 0.001 && gap < TARGET_INSTANTANEOUS_GAP && z > 1.0);
        assert!((solved.profile.gap[0] - solved.profile.gap[5]).abs() > 1e-5);
        if bosons {
            for i in 0..=4 * n {
                println!(
                    "{i},{:.12},{:.12},{:.12},{:.12},{:.12}",
                    boson(i),
                    r.kt[i],
                    r.photon[i],
                    r.vertex[i],
                    r.exchange[i]
                );
            }
        } else if frequencies {
            for i in 0..n {
                let z = solved.profile.normal[i];
                let phi = solved.profile.gap[i];
                println!(
                    "{i},{:.12},{phi:.12},{z:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12}",
                    fermion(i),
                    phi / z,
                    solved.profile.constant,
                    boson(i),
                    r.kt[i],
                    r.photon[i],
                    r.vertex[i],
                    r.exchange[i]
                );
            }
        } else {
            let rad = radius.map_or_else(|| "infinite".to_owned(), |x| x.to_string());
            println!("{n},{radial},{angles},{q_panels},{rad},{stride},{g0:.12},{},{:.5e},{:.12},{:.12},{:.12},{z:.12},{gap:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12}",
                solved.steps,solved.residual,solved.profile.gap[0],solved.profile.gap[5],solved.profile.constant,
                control.profile.gap[0]/control.profile.normal[0],r.density,r.kt[0],r.photon[0],r.vertex[0],r.exchange[0],r.photon[8],r.vertex[8]);
        }
    }
}
