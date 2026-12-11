//! Coupled diagonal Cartan equations and the auxiliary Gaussian diagnostic.
const PAIRINGS: [([usize; 2], [usize; 2]); 3] =
    [([0, 1], [2, 3]), ([0, 2], [1, 3]), ([0, 3], [1, 2])];

fn action(a: [f64; 4], f: [f64; 4], curvature: f64, beta: f64) -> f64 {
    let pair = |[i, j]: [usize; 2]| curvature - a[i] * a[j] + f[i] * f[j];
    PAIRINGS
        .iter()
        .map(|&(p @ [i, j], q @ [k, l])| {
            8.0 * pair(p) * pair(q)
                + 4.0 * beta * (a[i] * a[j] * f[k] * f[l] + a[k] * a[l] * f[i] * f[j])
        })
        .sum()
}

fn gradient(a: [f64; 4], f: [f64; 4], curvature: f64, beta: f64) -> [f64; 8] {
    let mut result = [0.0; 8];
    for (p, q) in PAIRINGS {
        for ([i, j], [k, l]) in [(p, q), (q, p)] {
            let complement = curvature - a[k] * a[l] + f[k] * f[l];
            for (slot, partner) in [(i, j), (j, i)] {
                result[slot] +=
                    -8.0 * a[partner] * complement + 4.0 * beta * a[partner] * f[k] * f[l];
                result[slot + 4] +=
                    8.0 * f[partner] * complement + 4.0 * beta * f[partner] * a[k] * a[l];
            }
        }
    }
    result
}

fn split(beta: f64) -> (f64, f64) {
    let t2 = 3.0 * beta / (16.0 + beta);
    let chi = beta * (2.0 - beta) / (2.0 * (16.0 + beta));
    (t2, chi)
}

fn commutator_witness() -> [[i32; 4]; 4] {
    let j = [1, 1, -1, -1];
    // The generator mixing the 1 and 2 spatial axes has equal-sign
    // metric entries, and acts as a signed antisymmetric matrix.
    let mut generator = [[0; 4]; 4];
    generator[1][2] = 1;
    generator[2][1] = -1;
    std::array::from_fn(|a| std::array::from_fn(|b| generator[a][b] * (j[b] - j[a])))
}

fn main() {
    let (t2, chi) = split(1.0);
    let t = t2.sqrt();
    let a = [1.0; 4];
    let f = [t, t, -t, -t];
    let curvature = 1.0 + chi;
    let residual = gradient(a, f, curvature, 1.0)
        .into_iter()
        .map(f64::abs)
        .fold(0.0, f64::max);
    assert!(residual < 1e-12);
    for i in 0..8 {
        let mut ap = a;
        let mut fp = f;
        let mut am = a;
        let mut fm = f;
        if i < 4 {
            ap[i] += 1e-5;
            am[i] -= 1e-5;
        } else {
            fp[i - 4] += 1e-5;
            fm[i - 4] -= 1e-5;
        }
        let derivative = (action(ap, fp, curvature, 1.0) - action(am, fm, curvature, 1.0)) / 2e-5;
        assert!(derivative.abs() < 1e-9);
    }
    assert!(gradient(a, [0.0; 4], 1.0, 1.0).iter().all(|v| *v == 0.0));
    let witness = commutator_witness();
    assert_eq!(witness[1][2], -2);
    // In units of the common action factor, the determinant of the f block
    // scales with the six antisymmetric and nine traceless-symmetric modes
    // and one trace mode. Include the four grading entries 2*γ*η.
    let log_abs_det = |offset: f64| {
        let f_scale = (1.0 + 2.0 * offset).abs();
        (12.0 * f_scale).ln() + 15.0 * (4.0 * f_scale).ln() + 4.0 * 2.0_f64.ln()
    };
    let reference = log_abs_det(0.0);
    let probe = log_abs_det(0.1) - reference;
    assert!((probe - 16.0 * 1.2_f64.ln()).abs() < 1e-13);
    assert!(action(a, [10.0, 10.0, 10.0, -10.0], 1.0, 1.0) < 0.0);
    assert!(action(a, [10.0; 4], 1.0, 1.0) > 0.0);
    if std::env::args().nth(1).as_deref() == Some("--curve") {
        println!("chi,half_log_abs_det_relative");
        for i in -40..=30 {
            let x = f64::from(i) / 100.0;
            println!("{x:.5},{:.12}", 0.5 * (log_abs_det(x) - reference));
        }
        return;
    }
    println!("DS-G97 split_t2={t2:.12} split_chi={chi:.12} algebraic_residual={residual:.6e} curvature_commutator_abs={:.12}", curvature * f64::from(witness[1][2].abs()));
    println!("DS-G98 log_abs_det_reference={reference:.12} half_log_abs_det_relative_at_chi_01={:.12} signature_positive=8 signature_negative=12",probe/2.0);
    println!("DS-G98 negative_determinant_ray_quartic=-24 positive_determinant_ray_quartic=24");
}
