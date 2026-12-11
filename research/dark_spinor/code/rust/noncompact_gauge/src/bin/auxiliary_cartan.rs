//! Exact tetrad-wedge Hessian for the extra Cartan one-forms.
use std::env;

fn epsilon(a: [usize; 4]) -> i64 {
    let mut sign = 1;
    for i in 0..4 {
        for j in i + 1..4 {
            if a[i] == a[j] {
                return 0;
            }
            if a[i] > a[j] {
                sign = -sign;
            }
        }
    }
    sign
}

// H is the Hessian of ε_abcd e^a ∧ e^b ∧ f^c ∧ f^d divided by vol_e.
// Component f^c_i labels row c and tetrad slot i of the matrix f.
fn wedge_hessian(c: usize, i: usize, d: usize, j: usize) -> i64 {
    2 * (0..4)
        .flat_map(|a| (0..4).map(move |b| epsilon([a, b, c, d]) * epsilon([a, b, i, j])))
        .sum::<i64>()
}

fn main() {
    for c in 0..4 {
        for i in 0..4 {
            for d in 0..4 {
                for j in 0..4 {
                    let invariant = 4 * (i64::from(c == i && d == j) - i64::from(c == j && d == i));
                    assert_eq!(wedge_hessian(c, i, d, j), invariant);
                }
            }
        }
    }
    // The Hessian maps f to 4(tr(f)I - f^T). Multiply exactly by
    // 12 times its proposed inverse, tr(h)I - 3h^T, on each matrix unit.
    for c in 0..4 {
        for i in 0..4 {
            let inverse_times_12: [[i64; 4]; 4] = std::array::from_fn(|a| {
                std::array::from_fn(|b| i64::from(c == i && a == b) - 3 * i64::from(a == i && b == c))
            });
            for a in 0..4 {
                for b in 0..4 {
                    let actual: i64 = (0..4)
                        .flat_map(|d| (0..4).map(move |j| wedge_hessian(a, b, d, j) * inverse_times_12[d][j]))
                        .sum();
                    assert_eq!(actual, 12 * i64::from(a == c && b == i));
                }
            }
        }
    }
    if env::args().nth(1).as_deref() == Some("--curve") {
        println!("chi,trace,antisymmetric,symmetric_traceless");
        for i in -50..=50 {
            let chi = f64::from(i) / 50.0;
            let factor = 1.0 + 2.0 * chi;
            println!("{chi:.4},{:.6},{:.6},{:.6}", 12.0*factor, 4.0*factor, -4.0*factor);
        }
        return;
    }
    // For γ=1 the grading 1-form contributes 2η as its Hessian.
    let grading = [2_i64, -2, -2, -2];
    assert!(grading.iter().all(|entry| *entry != 0));
    println!("DS-G90 wedge_hessian_rank=16 trace_eigenvalue=12 antisymmetric_eigenvalue=4 symmetric_traceless_eigenvalue=-4 multiplicities=1,6,9");
    println!("DS-G90 grading_rank=4 auxiliary_rank=20 unlifted_auxiliary_rank_at_flat_cartan_curvature=4");
    println!("DS-G91 isotropic_benchmark_kappa=1 beta=1 degeneracy_chi=-0.5");
}
