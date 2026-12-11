//! Quadratic auxiliary second-class measure and flat graviton source residue.
const N: usize = 20;
fn auxiliary(scale: f64) -> [[f64; N]; N] {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            if i < 16 && j < 16 {
                let (a, b, c, d) = (i / 4, i % 4, j / 4, j % 4);
                4.0 * scale * (f64::from(a == b && c == d) - f64::from(a == d && b == c))
            } else if i == j {
                if i == 16 {
                    2.0
                } else {
                    -2.0
                }
            } else {
                0.0
            }
        })
    })
}

fn log_abs_det<const D: usize>(mut a: [[f64; D]; D]) -> f64 {
    let mut result = 0.0;
    for pivot in 0..D {
        let row = (pivot..D)
            .max_by(|&i, &j| a[i][pivot].abs().total_cmp(&a[j][pivot].abs()))
            .unwrap();
        a.swap(pivot, row);
        let v = a[pivot][pivot];
        assert!(v.abs() > 1e-15);
        result += v.abs().ln();
        for j in pivot + 1..D {
            let factor = a[j][pivot] / v;
            for k in pivot + 1..D {
                a[j][k] -= factor * a[pivot][k];
            }
        }
    }
    result
}

fn constraints(scale: f64) -> (f64, f64) {
    let h = auxiliary(scale);
    let bracket: [[f64; 2 * N]; 2 * N] = std::array::from_fn(|i| {
        std::array::from_fn(|j| match (i < N, j < N) {
            (true, false) => -h[j - N][i],
            (false, true) => h[i - N][j],
            // Test the determinant identity even with a nonzero skew
            // lower-right bracket. The quadratic decoupled block uses zero.
            (false, false) => f64::from(j == i + 1) - f64::from(i == j + 1),
            _ => 0.0,
        })
    });
    (log_abs_det(h), log_abs_det(bracket) / 2.0)
}

fn residue(t: [[i32; 4]; 4]) -> f64 {
    let sign = [1, -1, -1, -1];
    let trace: i32 = (0..4).map(|i| sign[i] * t[i][i]).sum();
    let mut square = 0;
    for i in 0..4 {
        for j in 0..4 {
            square += sign[i] * sign[j] * t[i][j] * t[i][j];
        }
    }
    f64::from(square) - 0.5 * f64::from(trace * trace)
}

fn main() {
    let (h, c) = constraints(1.0);
    assert!((c - h).abs() < 1e-13);
    for scale in [0.01, 0.1, 1.3, 8.0, -0.4] {
        let (a, b) = constraints(scale);
        assert!((a - b).abs() < 2e-13);
    }
    // Conservation for k^μ=(1,0,0,1) fixes row 3 of a covariant
    // symmetric source to be the negative of row 0.
    let (p, q, r, s, t, u) = (5_i32, 7_i32, -3_i32, 4_i32, -2_i32, 9_i32);
    let source = [[p, q, r, -p], [q, s, t, -q], [r, t, u, -r], [-p, -q, -r, p]];
    for j in 0..4 {
        assert_eq!(source[0][j] + source[3][j], 0);
    }
    let tt = 0.5 * f64::from((s - u).pow(2)) + 2.0 * f64::from(t.pow(2));
    assert_eq!(residue(source), tt);
    let trace_only = [[p, q, r, -p], [q, s, 0, -q], [r, 0, s, -r], [-p, -q, -r, p]];
    assert_eq!(residue(trace_only), 0.0);
    if std::env::args().nth(1).as_deref() == Some("--curve") {
        println!("chi,constraint_factor_log,delta_jacobian_log,net_log");
        for i in -43..=40 {
            let chi = f64::from(i) / 100.0;
            let (a, b) = constraints(1.0 + 2.0 * chi);
            println!(
                "{chi:.6},{:.10},{:.10},{:.10}",
                b - c,
                h - a,
                (b - a) - (c - h)
            );
        }
        return;
    }
    println!("DS-G99g auxiliary_dimension={N} second_class_count={} log_det_h={h:.12} half_log_det_bracket={c:.12}",2*N);
    println!("DS-G99h null_source_residue={tt:.12} trace_only_residue=0 physical_helicities=2");
}
