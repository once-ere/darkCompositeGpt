//! DS-G98h. Check the radial coframe change of variables and
//! exhibit regular curvature coordinates for the joint limit.

use sl2_shift_constraint::{joint_derivative, rank_mod};

/// Independent check of the Jacobian cancellation at several positive
/// radial and lapse values. Triangularity gives the product of the
/// three shift factors and the lapse and radial derivatives.
fn check_jacobian() {
    for (r, v) in [(0.13_f64, 0.7_f64), (1.0, 2.0), (3.5, 1.1), (12.0, 0.4)] {
        let s = v / r;
        let jacobian = r.powi(-4) / (2.0 * r);
        let transformed = s.powi(3) * r.powi(8) * jacobian;
        assert!((transformed - v.powi(3) / 2.0).abs() < 1e-13);
    }
}

/// The diagonal cofactor vectors for the fixed seed. Keep the same
/// row-major nine draws per site as the rotation rank calculation.
fn cofactor_witness(n: usize, mut state: u32) -> usize {
    let columns: Vec<[i32; 3]> = (0..n.pow(4))
        .map(|_| {
            let mut b = [0; 3];
            for i in 0..9 {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                if i % 4 == 0 {
                    b[i / 4] = 4 + (state % 3) as i32;
                }
            }
            [b[1] * b[2], b[0] * b[2], b[0] * b[1]]
        })
        .collect();
    columns
        .chunks_exact(n)
        .filter(|time_column| {
            let first = time_column[0];
            time_column
                .iter()
                .any(|v| (1..3).any(|k| first[0] * v[k] != v[0] * first[k]))
        })
        .count()
}

/// The imaginary part of the cosmological test from a one-dimensional
/// integral obtained by writing the imaginary error function as a
/// Gaussian integral. The real part after integrating the radial
/// Gaussian is analytic.
fn paired_sample(c: f64) -> (f64, f64) {
    let n = 16_384;
    let imag_integral = (0..n)
        .map(|i| {
            let t = (f64::from(i) + 0.5) / f64::from(n);
            (1.0 + c * c * (1.0 - t * t)).powf(-2.5)
        })
        .sum::<f64>()
        / f64::from(n);
    ((1.0 + c * c).powi(-2), -1.5 * c * imag_integral)
}

fn main() {
    check_jacobian();
    for n in [2_usize, 3, 4] {
        let rotations = rank_mod(joint_derivative(n, true, 27));
        let spatial_sites = cofactor_witness(n, 27);
        assert_eq!(rotations, 4 * n.pow(4));
        assert_eq!(spatial_sites, n.pow(3));
        println!("N={n}, rotation rank={rotations}, nonparallel spatial columns={spatial_sites}, total rank={}",rotations+n.pow(4));
    }
    println!("cosmological_phase,real,imaginary");
    for i in 0..=40 {
        let c = f64::from(i) / 40.0;
        let (real, imag) = paired_sample(c);
        let exact = -(3.0 * c + c.powi(3)) / (2.0 * (1.0 + c * c).powi(2));
        assert!((imag - exact).abs() < 1e-8);
        println!("{c:.8},{real:.12},{imag:.12}");
    }
}
