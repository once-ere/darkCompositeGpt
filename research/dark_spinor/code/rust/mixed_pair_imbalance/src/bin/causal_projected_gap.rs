//! Self-consistent gap and longitudinal screening in a projected two-orbital model.
const MIX: f64 = 0.15;
const LEVEL: f64 = 0.25;
const TRANSFER: f64 = 0.4;
const G_MASSIVE: f64 = 0.60;
const G_CHARGE: f64 = 0.35;
const ALPHA: f64 = 6.0;
const FREQUENCIES: [f64; 5] = [0.0, 0.25, 0.5, 1.0, 2.0];
const WEIGHTS: [f64; 5] = [0.20, 0.25, 0.25, 0.20, 0.10];

type Matrix = [[f64; 4]; 4];

fn eigenpairs(x: f64, d: f64) -> [(f64, [f64; 4]); 4] {
    let mut h = [
        [x, 0.0, MIX, 0.0],
        [0.0, -x, 0.0, -MIX],
        [MIX, 0.0, LEVEL, d],
        [0.0, -MIX, d, -LEVEL],
    ];
    let mut v: Matrix = std::array::from_fn(|i| std::array::from_fn(|j| f64::from(i == j)));
    for _ in 0..40 {
        let mut p = 0;
        let mut q = 1;
        for i in 0..4 {
            for j in i + 1..4 {
                if h[i][j].abs() > h[p][q].abs() {
                    p = i;
                    q = j;
                }
            }
        }
        let b = h[p][q];
        if b.abs() < 2e-15 {
            break;
        }
        let theta = 0.5 * (2.0 * b).atan2(h[p][p] - h[q][q]);
        let (s, c) = theta.sin_cos();
        let (a, d) = (h[p][p], h[q][q]);
        for k in 0..4 {
            if k != p && k != q {
                let (hp, hq) = (h[k][p], h[k][q]);
                h[k][p] = c * hp + s * hq;
                h[p][k] = h[k][p];
                h[k][q] = -s * hp + c * hq;
                h[q][k] = h[k][q];
            }
            let (vp, vq) = (v[k][p], v[k][q]);
            v[k][p] = c * vp + s * vq;
            v[k][q] = -s * vp + c * vq;
        }
        h[p][p] = c * c * a + 2.0 * s * c * b + s * s * d;
        h[q][q] = s * s * a - 2.0 * s * c * b + c * c * d;
        h[p][q] = 0.0;
        h[q][p] = 0.0;
    }
    let mut result = std::array::from_fn(|i| (h[i][i], std::array::from_fn(|j| v[j][i])));
    result.sort_by(|a, b| a.0.total_cmp(&b.0));
    result
}

struct Evaluation {
    pair: f64,
    polarization: [f64; 5],
    ward: f64,
    mixed: f64,
}

fn evaluate(d: f64, n: usize, angles: usize) -> Evaluation {
    let mut out = Evaluation {
        pair: 0.0,
        polarization: [0.0; 5],
        ward: 0.0,
        mixed: 0.0,
    };
    for i in 0..n {
        let x = -1.0 + (2.0 * i as f64 + 1.0) / n as f64;
        let states = eigenpairs(x, d);
        out.pair += states[2..].iter().map(|(_, v)| v[2] * v[3]).sum::<f64>() / n as f64;
        for j in 0..angles {
            let y = -1.0 + (2.0 * j as f64 + 1.0) / angles as f64;
            let xp = eigenpairs(x + TRANSFER * y / 2.0, d);
            let xm = eigenpairs(x - TRANSFER * y / 2.0, d);
            let weight = 1.0 / (n * angles) as f64;
            for (ep, p) in &xp[2..] {
                for (em, m) in &xm[..2] {
                    let e = ep - em;
                    let u = p.iter().zip(m).map(|(a, b)| a * b).sum::<f64>();
                    let jl = y * (p[0] * m[0] - p[1] * m[1]);
                    let amp = p[2] * m[3] + p[3] * m[2];
                    out.ward = out.ward.max((TRANSFER * jl - e * u).abs());
                    out.mixed += weight * u * amp / e;
                    for (k, omega) in FREQUENCIES.iter().enumerate() {
                        out.polarization[k] += weight * u * u * e / (e * e + omega * omega);
                    }
                }
            }
        }
    }
    out
}

fn ratio(p: f64) -> f64 {
    let free = TRANSFER * TRANSFER;
    free / (free + ALPHA * p)
}

fn root(n: usize, angles: usize, dynamical: bool) -> (f64, Evaluation, f64) {
    let mut lo = 0.06;
    let mut hi = 0.65;
    let residual = |d| {
        let e = evaluate(d, n, angles);
        let screening = if dynamical {
            (0..5).map(|i| WEIGHTS[i] * ratio(e.polarization[i])).sum()
        } else {
            ratio(e.polarization[0])
        };
        let coupling = G_MASSIVE + G_CHARGE * screening;
        (d - coupling * e.pair, e, coupling)
    };
    assert!(residual(lo).0 < 0.0 && residual(hi).0 > 0.0);
    for _ in 0..27 {
        let mid = (lo + hi) / 2.0;
        if residual(mid).0 < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let d = (lo + hi) / 2.0;
    let (r, e, coupling) = residual(d);
    assert!(r.abs() < 1e-8 && e.ward < 3e-14 && e.mixed.abs() < 3e-14);
    (d, e, coupling)
}

// The same band eigenvectors determine the analytic continuation of the
// polarization. Store transition weights once after finding the gap.
fn spectral_weights(d: f64, n: usize, angles: usize) -> Vec<(f64, f64)> {
    let measure = 1.0 / (n * angles) as f64;
    let mut weights = Vec::with_capacity(4 * n * angles);
    for i in 0..n {
        let x = -1.0 + (2.0 * i as f64 + 1.0) / n as f64;
        for j in 0..angles {
            let y = -1.0 + (2.0 * j as f64 + 1.0) / angles as f64;
            let plus = eigenpairs(x + TRANSFER * y / 2.0, d);
            let minus = eigenpairs(x - TRANSFER * y / 2.0, d);
            for (ep, p) in &plus[2..] {
                for (em, m) in &minus[..2] {
                    let energy = ep - em;
                    let u = p.iter().zip(m).map(|(a, b)| a * b).sum::<f64>();
                    weights.push((energy, measure * u * u * energy));
                }
            }
        }
    }
    weights
}

fn retarded(weights: &[(f64, f64)], real: f64, width: f64) -> [f64; 4] {
    let mut real_pi = 0.0;
    let mut imag_pi = 0.0;
    let imag_z2 = 2.0 * real * width;
    for &(energy, weight) in weights {
        let real_den = energy * energy - real * real + width * width;
        let norm = real_den * real_den + imag_z2 * imag_z2;
        real_pi += weight * real_den / norm;
        imag_pi += weight * imag_z2 / norm;
    }
    let free = TRANSFER * TRANSFER;
    let a = free + ALPHA * real_pi;
    let b = ALPHA * imag_pi;
    let norm = a * a + b * b;
    [real_pi, imag_pi, free * a / norm, -free * b / norm]
}

fn main() {
    let (d, e, coupling) = root(96, 32, true);
    let (static_d, _, _) = root(96, 32, false);
    let (coarse, _, _) = root(48, 20, true);
    assert!((coarse - d).abs() < 5e-4);
    let b2 = LEVEL * LEVEL + d * d;
    let physical_x = MIX * MIX * LEVEL / b2;
    let physical_pole = eigenpairs(physical_x, d)[2].0;
    let sigma = |w: f64| MIX * MIX * d / (w * w + b2);
    let weights = spectral_weights(d, 96, 32);
    let imag_axis = retarded(&weights, 0.0, 1.0);
    assert!((imag_axis[0] - e.polarization[3]).abs() < 1e-13);
    assert!((imag_axis[2] - ratio(e.polarization[3])).abs() < 1e-13);
    let fine_weights = spectral_weights(d, 384, 96);
    let probe = retarded(&fine_weights, 0.2, 0.015);
    assert!(probe[1] > 0.0 && probe[3] < 0.0);
    if std::env::args().nth(1).as_deref() == Some("--retarded-curve") {
        println!("omega,re_polarization,im_polarization,re_ratio,im_ratio");
        for i in 0..=120 {
            let omega = i as f64 / 120.0;
            let [pr, pi, dr, di] = retarded(&fine_weights, omega, 0.015);
            println!("{omega:.8},{pr:.12e},{pi:.12e},{dr:.12e},{di:.12e}");
        }
        return;
    }

    if std::env::args().nth(1).as_deref() == Some("--curve") {
        println!("frequency,anomalous,polarization,screening_ratio");
        for i in 0..5 {
            let w = FREQUENCIES[i];
            println!(
                "{w:.8},{:.12},{:.12},{:.12}",
                sigma(w),
                e.polarization[i],
                ratio(e.polarization[i])
            );
        }
        return;
    }
    println!("DS-B54 dynamical_aux_gap={d:.12} static_aux_gap={static_d:.12} coupling={coupling:.12} grid_delta={:.5e}",(d-coarse).abs());
    println!(
        "DS-B55 pi0={:.12} pi_1={:.12} ward_residual={:.5e} static_amplitude_charge={:.5e}",
        e.polarization[0], e.polarization[3], e.ward, e.mixed
    );
    println!("DS-B56 anomalous_zero={:.12} anomalous_at_one={:.12} physical_pole={physical_pole:.12} dressed_center={physical_x:.12}",sigma(0.0),sigma(1.0));
    println!("DS-B57 omega=0.2 eta=0.015 retarded_pi_re={:.12} retarded_pi_im={:.12} ratio_re={:.12} ratio_im={:.12}",probe[0],probe[1],probe[2],probe[3]);
}
